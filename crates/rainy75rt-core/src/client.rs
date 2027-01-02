use std::thread;
use std::time::{Duration, Instant};

use crate::backup::{
    AdvancedBackupRegions, AdvancedSlotBackup, BACKUP_SCHEMA_VERSION, BackupRegions,
    BackupRestoreScope, ConfigBackup, FULL_BACKUP_SCHEMA_VERSION, FullDeviceBackup,
    FullGlobalBackup, ImportOptions, ImportResult, PerformanceBackupRegions, ProfileBackupEntry,
};
use crate::error::{Error, TransportError};
use crate::keycodes::is_supported_keycode;
use crate::model::{
    AdvancedKeySlot, BindMode, CalibrationConfig, ComboKeyConfig, DetectedDevice, DeviceSnapshot,
    DeviceSummary, DksKeyConfig, FirmwareEdition, FirmwareStatusInfo, FirmwareVersion, KeyLayer,
    KeyRgb, KeymapConfig, LightingConfig, LightingGlobalUpdate, PerKeyLightingUpdate,
    PerformanceConfig, PerformanceUpdate, ProfileState, SocdQuickPair, SwitchType, TelemetryFrame,
};
use crate::protocol::frame::{
    InboundFrame, decode_input_report, encode_calibration_request, encode_enter_dfu_request,
    encode_firmware_status_request, encode_heartbeat_request, encode_profile_switch_request,
    encode_read_request, encode_reboot_request, encode_save_request, encode_serial_request,
    encode_write_request,
};
use crate::protocol::memory::{
    ADDR_CAPS_ENABLE, ADDR_LIGHT_BRIGHTNESS, ADDR_LIGHT_HUE, ADDR_LIGHT_MODE,
    ADDR_LIGHT_SATURATION, ADDR_LIGHT_SLEEP_TIME, ADDR_LIGHT_SPEED, ADDR_RGB_ENABLE,
    ADDR_RGB_FN_ENABLE, ADDR_TACTILE_LIGHT, ADDR_WIN_LOCK_STATE, BIND_KEY_SETTING_SLOT_LEN,
    MemoryRegion, REGION_AUTO_CALIB_ENABLE, REGION_BOT_VALUE, REGION_CURRENT_CONFIG,
    REGION_FIRMWARE_VERSION, REGION_KEY_BIND_MODE, REGION_KEY_BODY, REGION_KEY_BOTTOM_DEAD,
    REGION_KEY_CONFIG_NAME, REGION_KEY_DYNAMIC, REGION_KEY_MAP, REGION_KEY_MAP_COVER,
    REGION_KEY_MAP_FN, REGION_KEY_NORMAL_PRESS, REGION_KEY_NORMAL_RETURN, REGION_KEY_PRESS,
    REGION_KEY_PRESS_PRO, REGION_KEY_PROPERTY, REGION_KEY_RETURN, REGION_KEY_RGB,
    REGION_KEY_RGB_MODE, REGION_KEY_RGB_PUBLIC, REGION_KEY_TOP_DEAD, REGION_TACTILE_LIGHT,
    REGION_TOP_VALUE, bind_mode_address, bind_setting_address, build_game_preset,
    decode_advanced_key_slot, decode_calibration_config, decode_firmware_version,
    decode_keymap_config, decode_lighting_config, decode_performance_config, decode_profile_state,
    decode_switch_bodies, encode_calibration_bounds, encode_combo_slot_parts, encode_dks_slot,
    encode_dynamic_effect_option, encode_per_key_lighting, encode_performance_regions,
    encode_profile_name, encode_switch_bodies, key_slot_address, profile_enable_address,
    profile_name_address, socd_slot_address, validate_brightness, validate_normal_ordering,
    validate_sleep_timeout,
};
use crate::protocol::{
    KEY_COUNT, KEYCODE_A, KEYCODE_D, KEYCODE_EMPTY, KEYCODE_S, KEYCODE_W,
    LATEST_NETBAR_FIRMWARE_FILE, LATEST_STANDARD_FIRMWARE_FILE, PRODUCT_ID, PROFILE_COUNT,
    REPORT_SIZE, SOCD_INDEX_A, SOCD_INDEX_D, SOCD_INDEX_S, SOCD_INDEX_W, VENDOR_ID,
};
use crate::transport::{HidTransport, HidapiTransport};

/// Timing and retry policy for serialized HID protocol transactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientConfig {
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub save_settle_delay: Duration,
    pub profile_switch_timeout: Duration,
    pub telemetry_timeout: Duration,
    pub close_settle_delay: Duration,
    pub telemetry_drain_idle: Duration,
    pub telemetry_drain_max: Duration,
    pub max_attempts: u8,
    pub retry_delay: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            read_timeout: Duration::from_millis(200),
            write_timeout: Duration::from_millis(200),
            save_settle_delay: Duration::from_millis(250),
            profile_switch_timeout: Duration::from_millis(1000),
            telemetry_timeout: Duration::from_millis(500),
            close_settle_delay: Duration::from_millis(80),
            telemetry_drain_idle: Duration::from_millis(120),
            telemetry_drain_max: Duration::from_millis(2500),
            max_attempts: 3,
            retry_delay: Duration::from_millis(50),
        }
    }
}

/// Serialized client for confirmed Rainy 75 RT protocol operations.
pub struct Rainy75RtClient<T: HidTransport> {
    transport: T,
    config: ClientConfig,
    connected: bool,
    calibration_active: bool,
    last_io_at: Option<Instant>,
    last_heartbeat_at: Option<Instant>,
}

impl Rainy75RtClient<HidapiTransport> {
    /// Opens a live Rainy 75 RT HID connection using default timing configuration.
    pub fn connect(path: Option<&str>) -> Result<(DetectedDevice, Self), Error> {
        let (device, transport) = HidapiTransport::open(path)?;
        Ok((device, Self::new(transport, ClientConfig::default())))
    }
}

impl<T: HidTransport> Rainy75RtClient<T> {
    /// Wraps an already-open HID transport with explicit timing configuration.
    pub fn new(transport: T, config: ClientConfig) -> Self {
        Self {
            transport,
            config,
            connected: true,
            calibration_active: false,
            last_io_at: None,
            last_heartbeat_at: None,
        }
    }

    /// Returns whether the client considers the underlying HID handle connected.
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    #[cfg(test)]
    pub(crate) fn transport(&self) -> &T {
        &self.transport
    }

    /// Drains any in-flight telemetry burst or post-command settle window, then closes the HID handle.
    pub fn disconnect(&mut self) {
        if !self.connected {
            return;
        }
        self.drain_before_close();
        self.close_immediately();
    }

    fn close_immediately(&mut self) {
        if self.connected {
            self.transport.close();
            self.connected = false;
        }
    }

    fn write_report_tracked(&mut self, report: &[u8; REPORT_SIZE]) -> Result<(), Error> {
        self.transport
            .write_report(report)
            .map_err(|err| self.handle_transport_error(err))?;
        self.last_io_at = Some(Instant::now());
        Ok(())
    }

    fn drain_before_close(&mut self) {
        if self.calibration_active {
            let stop = encode_calibration_request(false);
            let _ = self.transport.write_report(&stop);
            self.calibration_active = false;
            self.last_io_at = Some(Instant::now());
        }

        // Firmware v0.0.43 soft-resets USB on Linux if hidraw closes while a 50-frame 0xFD
        // burst is active or within ~50 ms of the last HID transaction.
        if let Some(hb_at) = self.last_heartbeat_at
            && !self.config.telemetry_drain_idle.is_zero()
            && !self.config.telemetry_drain_max.is_zero()
            && hb_at.elapsed() < self.config.telemetry_drain_max
        {
            let deadline = Instant::now() + self.config.telemetry_drain_max;
            while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                if remaining.is_zero() {
                    break;
                }
                let wait = remaining.min(self.config.telemetry_drain_idle);
                match self.transport.read_report_timeout(wait) {
                    Ok(Some(_)) => continue,
                    Ok(None) | Err(_) => break,
                }
            }
            return;
        }

        if let Some(io_at) = self.last_io_at
            && !self.config.close_settle_delay.is_zero()
        {
            let deadline = io_at + self.config.close_settle_delay;
            while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                if remaining.is_zero() {
                    break;
                }
                match self.transport.read_report_timeout(remaining) {
                    Ok(Some(_)) => continue,
                    Ok(None) | Err(_) => break,
                }
            }
        }
    }

    /// Reads one confirmed Rainy 75 RT memory region with retries and frame demultiplexing.
    pub fn read_region(&mut self, region: MemoryRegion) -> Result<Vec<u8>, Error> {
        self.read_raw(region.address, region.length)
    }

    /// Reads a verified address and byte length using opcode `0x04`.
    pub(crate) fn read_raw(&mut self, address: u32, length: u16) -> Result<Vec<u8>, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let request = encode_read_request(address, length)?;
        let attempts = self.config.max_attempts.max(1);
        let mut last_error: Option<Error> = None;

        for attempt in 0..attempts {
            self.write_report_tracked(&request)?;

            let deadline = Instant::now() + self.config.read_timeout;
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    last_error = Some(Error::Timeout {
                        attempts: attempt + 1,
                        timeout_ms: self.config.read_timeout.as_millis() as u64,
                    });
                    break;
                }

                let raw_report = match self.transport.read_report_timeout(remaining) {
                    Ok(Some(buf)) => buf,
                    Ok(None) => {
                        last_error = Some(Error::Timeout {
                            attempts: attempt + 1,
                            timeout_ms: self.config.read_timeout.as_millis() as u64,
                        });
                        break;
                    }
                    Err(err) => return Err(self.handle_transport_error(err)),
                };

                match decode_input_report(&raw_report) {
                    Ok(InboundFrame::ReadResponse {
                        address: resp_addr,
                        payload,
                        ..
                    }) => {
                        if resp_addr == address && payload.len() == usize::from(length) {
                            self.last_io_at = Some(Instant::now());
                            return Ok(payload);
                        }
                        tracing::debug!(
                            expected_addr = format_args!("0x{address:08X}"),
                            got_addr = format_args!("0x{resp_addr:08X}"),
                            expected_len = length,
                            got_len = payload.len(),
                            "Mismatched HID read response"
                        );
                        last_error = Some(Error::UnexpectedResponse(format!(
                            "expected read response for 0x{address:08X} ({length} B), got 0x{resp_addr:08X} ({} B)",
                            payload.len()
                        )));
                        break;
                    }
                    // Heartbeat telemetry and config notifications share the IN endpoint, so skip
                    // them while waiting for the requested read response.
                    Ok(InboundFrame::Telemetry(_)) | Ok(InboundFrame::ConfigChanged { .. }) => {
                        continue;
                    }
                    Err(err) => {
                        tracing::debug!(attempt = attempt + 1, error = %err, "Invalid HID read response");
                        last_error = Some(err);
                        break;
                    }
                    Ok(other) => {
                        last_error = Some(Error::UnexpectedResponse(format!(
                            "unexpected frame while reading 0x{address:08X}: {other:?}"
                        )));
                        break;
                    }
                }
            }

            if attempt + 1 < attempts && !self.config.retry_delay.is_zero() {
                thread::sleep(self.config.retry_delay);
            }
        }

        Err(last_error.unwrap_or(Error::Timeout {
            attempts,
            timeout_ms: self.config.read_timeout.as_millis() as u64,
        }))
    }

    /// Writes `payload` to a verified RAM address via opcode `0x03` and awaits `[BE 03 05 00 ED]`.
    pub(crate) fn write_raw(&mut self, address: u32, payload: &[u8]) -> Result<(), Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let request = encode_write_request(address, payload)?;
        let attempts = self.config.max_attempts.max(1);
        let mut last_error: Option<Error> = None;

        for attempt in 0..attempts {
            self.write_report_tracked(&request)?;

            let deadline = Instant::now() + self.config.write_timeout;
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    last_error = Some(Error::Timeout {
                        attempts: attempt + 1,
                        timeout_ms: self.config.write_timeout.as_millis() as u64,
                    });
                    break;
                }

                let raw_report = match self.transport.read_report_timeout(remaining) {
                    Ok(Some(buf)) => buf,
                    Ok(None) => {
                        last_error = Some(Error::Timeout {
                            attempts: attempt + 1,
                            timeout_ms: self.config.write_timeout.as_millis() as u64,
                        });
                        break;
                    }
                    Err(err) => return Err(self.handle_transport_error(err)),
                };

                match decode_input_report(&raw_report) {
                    Ok(InboundFrame::WriteAck) => {
                        self.last_io_at = Some(Instant::now());
                        return Ok(());
                    }
                    Ok(InboundFrame::Telemetry(_)) | Ok(InboundFrame::ConfigChanged { .. }) => {
                        continue;
                    }
                    Ok(other) => {
                        last_error = Some(Error::UnexpectedResponse(format!(
                            "expected write ack for 0x{address:08X}, got {other:?}"
                        )));
                        break;
                    }
                    Err(err) => {
                        tracing::debug!(attempt = attempt + 1, error = %err, "Invalid HID write ack");
                        last_error = Some(err);
                        break;
                    }
                }
            }

            if attempt + 1 < attempts && !self.config.retry_delay.is_zero() {
                thread::sleep(self.config.retry_delay);
            }
        }

        Err(last_error.unwrap_or(Error::Timeout {
            attempts,
            timeout_ms: self.config.write_timeout.as_millis() as u64,
        }))
    }

    /// Writes `payload` to `address` and verifies the exact bytes via an immediate readback.
    fn write_and_verify(&mut self, address: u32, payload: &[u8]) -> Result<(), Error> {
        let len = u16::try_from(payload.len()).map_err(|_| {
            Error::InvalidParameter(format!("payload length {} exceeds u16", payload.len()))
        })?;
        self.write_raw(address, payload)?;
        let readback = self.read_raw(address, len)?;
        if readback != payload {
            return Err(Error::UnexpectedResponse(format!(
                "readback verification mismatch at 0x{address:08X} ({len} B)"
            )));
        }
        Ok(())
    }

    /// Persists current RAM configuration to keyboard flash via opcode `0x02`.
    pub fn save_to_flash(&mut self) -> Result<(), Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        // Firmware v0.0.43 commits silently without an ack frame, so send 0x02 once to avoid
        // redundant flash writes, wait for commit settling, then confirm responsiveness.
        let request = encode_save_request();
        self.write_report_tracked(&request)?;

        if !self.config.save_settle_delay.is_zero() {
            let deadline = Instant::now() + self.config.save_settle_delay;
            while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                if remaining.is_zero() {
                    break;
                }
                match self.transport.read_report_timeout(remaining) {
                    Ok(Some(raw)) => {
                        if matches!(decode_input_report(&raw), Ok(InboundFrame::SaveAck)) {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(err) => return Err(self.handle_transport_error(err)),
                }
            }
        }

        let _ = self.read_firmware_version()?;
        Ok(())
    }

    /// Reboots the keyboard MCU via confirmed opcode `0xFF` and closes the stale HID handle.
    pub fn reboot_keyboard(&mut self) -> Result<(), Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        // Firmware v0.0.43 resets the MCU ~236 ms after 0xFF without emitting an ack frame and
        // re-enumerates USB after ~2.3 s. Send once and close immediately.
        let request = encode_reboot_request();
        self.write_report_tracked(&request)?;
        self.close_immediately();
        Ok(())
    }

    /// Switches the keyboard into TinyUF2 USB mass-storage DFU mode (`0xFC`) and closes the handle.
    pub fn enter_dfu_mode(&mut self) -> Result<(), Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }
        if self.calibration_active {
            return Err(Error::InvalidParameter(
                "stop manual calibration before entering DFU mode".to_owned(),
            ));
        }

        // Confirmed on v0.0.43: 0xFC emits no HID ack and re-enumerates as 34B7:1001 (RainyDLD).
        let request = encode_enter_dfu_request();
        self.write_report_tracked(&request)?;
        self.close_immediately();
        Ok(())
    }

    /// Reads firmware version from `0x800701E8`.
    pub fn read_firmware_version(&mut self) -> Result<FirmwareVersion, Error> {
        let payload = self.read_region(REGION_FIRMWARE_VERSION)?;
        decode_firmware_version(&payload)
    }

    /// Reads active profile state and profile names.
    pub fn read_profile_state(&mut self) -> Result<ProfileState, Error> {
        let current = self.read_region(REGION_CURRENT_CONFIG)?;
        let names = self.read_region(REGION_KEY_CONFIG_NAME)?;
        decode_profile_state(&current, &names)
    }

    /// Renames one onboard profile slot (`0..4`, max 10 chars, 64-byte UTF-8) with readback verification.
    pub fn set_profile_name(
        &mut self,
        profile_index: u8,
        name: &str,
    ) -> Result<ProfileState, Error> {
        let addr = profile_name_address(profile_index)?;
        let encoded = encode_profile_name(name)?;
        self.write_and_verify(addr, &encoded)?;
        self.read_profile_state()
    }

    /// Enables or disables profile 3 (`index 2`) or profile 4 (`index 3`) with active-profile guard.
    pub fn set_profile_enabled(
        &mut self,
        profile_index: u8,
        enabled: bool,
    ) -> Result<ProfileState, Error> {
        let addr = profile_enable_address(profile_index)?;
        if !enabled {
            let current = self.read_region(REGION_CURRENT_CONFIG)?;
            if current.first().copied() == Some(profile_index) {
                return Err(Error::InvalidParameter(format!(
                    "cannot disable active profile #{}; switch to another profile first",
                    profile_index + 1
                )));
            }
        }
        self.write_and_verify(addr, &[u8::from(enabled)])?;
        self.read_profile_state()
    }

    /// Switches active onboard profile via opcode `0xC0`, awaits confirmation, and reloads full config.
    pub fn switch_profile(&mut self, profile_index: u8) -> Result<DeviceSnapshot, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }
        if usize::from(profile_index) >= PROFILE_COUNT {
            return Err(Error::InvalidParameter(format!(
                "profile index {profile_index} out of range 0..{PROFILE_COUNT}"
            )));
        }

        let current = self.read_region(REGION_CURRENT_CONFIG)?;
        let active = current[0];
        if (profile_index == 2 && current[4] == 0) || (profile_index == 3 && current[8] == 0) {
            return Err(Error::InvalidParameter(format!(
                "profile #{} is disabled; enable it before switching",
                profile_index + 1
            )));
        }
        if active == profile_index {
            return self.read_full_snapshot();
        }

        let request = encode_profile_switch_request(profile_index)?;
        self.write_report_tracked(&request)?;

        // Hardware v0.0.43 echoes [BE C0 06 00 <profile_index> ED] ~219 ms after switching banks.
        let deadline = Instant::now() + self.config.profile_switch_timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(Error::Timeout {
                    attempts: 1,
                    timeout_ms: self.config.profile_switch_timeout.as_millis() as u64,
                });
            }

            let raw_report = match self.transport.read_report_timeout(remaining) {
                Ok(Some(buf)) => buf,
                Ok(None) => {
                    return Err(Error::Timeout {
                        attempts: 1,
                        timeout_ms: self.config.profile_switch_timeout.as_millis() as u64,
                    });
                }
                Err(err) => return Err(self.handle_transport_error(err)),
            };

            match decode_input_report(&raw_report) {
                Ok(InboundFrame::ConfigChanged {
                    profile_index: resp_idx,
                }) if resp_idx == profile_index => break,
                Ok(InboundFrame::Telemetry(_)) => continue,
                Ok(other) => {
                    return Err(Error::UnexpectedResponse(format!(
                        "unexpected frame while switching to profile #{}: {other:?}",
                        profile_index + 1
                    )));
                }
                Err(err) => return Err(err),
            }
        }

        let snapshot = self.read_full_snapshot()?;
        if snapshot.profiles.active_index != profile_index {
            return Err(Error::UnexpectedResponse(format!(
                "profile switch verification failed: expected index {profile_index}, active is {}",
                snapshot.profiles.active_index
            )));
        }
        Ok(snapshot)
    }

    /// Reads the 16-byte MCU hardware serial number via opcode `0x1D` as a 32-char hex string.
    pub fn read_hardware_serial(&mut self) -> Result<String, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let request = encode_serial_request();
        let attempts = self.config.max_attempts.max(1);
        let mut last_error: Option<Error> = None;

        for attempt in 0..attempts {
            self.write_report_tracked(&request)?;

            let deadline = Instant::now() + self.config.read_timeout;
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    last_error = Some(Error::Timeout {
                        attempts: attempt + 1,
                        timeout_ms: self.config.read_timeout.as_millis() as u64,
                    });
                    break;
                }

                let raw_report = match self.transport.read_report_timeout(remaining) {
                    Ok(Some(buf)) => buf,
                    Ok(None) => {
                        last_error = Some(Error::Timeout {
                            attempts: attempt + 1,
                            timeout_ms: self.config.read_timeout.as_millis() as u64,
                        });
                        break;
                    }
                    Err(err) => return Err(self.handle_transport_error(err)),
                };

                match decode_input_report(&raw_report) {
                    Ok(InboundFrame::SerialNumber(serial)) => {
                        self.last_io_at = Some(Instant::now());
                        return Ok(serial);
                    }
                    Ok(InboundFrame::Telemetry(_)) | Ok(InboundFrame::ConfigChanged { .. }) => {
                        continue;
                    }
                    Err(err) => {
                        last_error = Some(err);
                        break;
                    }
                    Ok(other) => {
                        last_error = Some(Error::UnexpectedResponse(format!(
                            "unexpected frame while reading hardware serial: {other:?}"
                        )));
                        break;
                    }
                }
            }

            if attempt + 1 < attempts && !self.config.retry_delay.is_zero() {
                thread::sleep(self.config.retry_delay);
            }
        }

        Err(last_error.unwrap_or(Error::Timeout {
            attempts,
            timeout_ms: self.config.read_timeout.as_millis() as u64,
        }))
    }

    /// Queries firmware edition via opcode `0x74` alongside the current firmware version.
    pub fn read_firmware_status(&mut self) -> Result<FirmwareStatusInfo, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let current = self.read_firmware_version()?;
        let request = encode_firmware_status_request();
        self.write_report_tracked(&request)?;

        // Standard retail firmware emits no reply to 0x74 within 200 ms while NetBar firmware replies.
        let mut edition = FirmwareEdition::Standard;
        let deadline = Instant::now() + self.config.read_timeout;
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            if remaining.is_zero() {
                break;
            }
            match self.transport.read_report_timeout(remaining) {
                Ok(Some(raw)) => match decode_input_report(&raw) {
                    Ok(InboundFrame::Telemetry(_)) | Ok(InboundFrame::ConfigChanged { .. }) => {
                        continue;
                    }
                    Ok(InboundFrame::FirmwareStatusAck) => {
                        self.last_io_at = Some(Instant::now());
                        edition = FirmwareEdition::NetBar;
                        break;
                    }
                    Ok(_) | Err(_) => {
                        edition = FirmwareEdition::Unknown;
                        break;
                    }
                },
                Ok(None) => break,
                Err(err) => return Err(self.handle_transport_error(err)),
            }
        }

        let recommended_file = match edition {
            FirmwareEdition::NetBar => LATEST_NETBAR_FIRMWARE_FILE.to_owned(),
            FirmwareEdition::Standard => LATEST_STANDARD_FIRMWARE_FILE.to_owned(),
            FirmwareEdition::Unknown => "unknown".to_owned(),
        };

        Ok(FirmwareStatusInfo {
            update_available: current.update_available,
            current,
            edition,
            recommended_file,
        })
    }

    /// Reads a lightweight summary (firmware, MCU serial, and active profile) for `device`.
    pub fn read_device_summary(&mut self, device: DetectedDevice) -> Result<DeviceSummary, Error> {
        let firmware = self.read_firmware_version()?;
        let profiles = self.read_profile_state()?;
        let hardware_serial = match self.read_hardware_serial() {
            Ok(serial) => Some(serial),
            Err(
                err @ (Error::DeviceDisconnected(_)
                | Error::NotConnected
                | Error::PermissionDenied(_)),
            ) => return Err(err),
            Err(_) => None,
        };
        let active_profile_name = profiles
            .profiles
            .get(usize::from(profiles.active_index))
            .map(|slot| slot.name.clone())
            .unwrap_or_default();

        Ok(DeviceSummary {
            device,
            firmware,
            hardware_serial,
            active_profile_index: profiles.active_index,
            active_profile_name,
        })
    }

    /// Reads main layer, Fn layer, SOCD override layer, and bind modes.
    pub fn read_keymap_config(&mut self) -> Result<KeymapConfig, Error> {
        let main = self.read_region(REGION_KEY_MAP)?;
        let fn_layer = self.read_region(REGION_KEY_MAP_FN)?;
        let socd = self.read_region(REGION_KEY_MAP_COVER)?;
        let bind_modes = self.read_region(REGION_KEY_BIND_MODE)?;
        decode_keymap_config(&main, &fn_layer, &socd, &bind_modes)
    }

    /// Remaps one key in RAM on `layer`, enforces `FnFixedKeys`, and verifies readback.
    pub fn set_key_mapping(
        &mut self,
        layer: KeyLayer,
        key_index: u8,
        keycode: i16,
    ) -> Result<KeymapConfig, Error> {
        if !is_supported_keycode(keycode) {
            return Err(Error::InvalidParameter(format!(
                "keycode {keycode} is not in the Rainy 75 RT supported catalog"
            )));
        }
        let addr = key_slot_address(layer, key_index)?;
        let encoded = keycode.to_le_bytes();
        self.write_and_verify(addr, &encoded)?;
        self.read_keymap_config()
    }

    /// Clears one key binding to `KEYCODE_EMPTY` (`1000`) in RAM and verifies readback.
    pub fn clear_key_mapping(
        &mut self,
        layer: KeyLayer,
        key_index: u8,
    ) -> Result<KeymapConfig, Error> {
        self.set_key_mapping(layer, key_index, KEYCODE_EMPTY)
    }

    /// Reads all 8 Hall-effect performance regions.
    pub fn read_performance_config(&mut self) -> Result<PerformanceConfig, Error> {
        let property = self.read_region(REGION_KEY_PROPERTY)?;
        let normal_press = self.read_region(REGION_KEY_NORMAL_PRESS)?;
        let normal_return = self.read_region(REGION_KEY_NORMAL_RETURN)?;
        let rt_press = self.read_region(REGION_KEY_PRESS)?;
        let rt_return = self.read_region(REGION_KEY_RETURN)?;
        let top_dead = self.read_region(REGION_KEY_TOP_DEAD)?;
        let bottom_dead = self.read_region(REGION_KEY_BOTTOM_DEAD)?;
        let rt_pro_press = self.read_region(REGION_KEY_PRESS_PRO)?;
        decode_performance_config(
            &property,
            &normal_press,
            &normal_return,
            &rt_press,
            &rt_return,
            &top_dead,
            &bottom_dead,
            &rt_pro_press,
        )
    }

    /// Writes a full 81-key performance config across all 8 regions with readback verification.
    pub fn set_performance_config(
        &mut self,
        config: &PerformanceConfig,
        allow_equal_normal: bool,
    ) -> Result<PerformanceConfig, Error> {
        for idx in 0..KEY_COUNT {
            if let (Some(&press), Some(&ret)) = (
                config.normal_press_um.get(idx),
                config.normal_return_um.get(idx),
            ) {
                validate_normal_ordering(idx, press, ret, allow_equal_normal)?;
            }
        }
        self.write_performance_regions_verified(config)?;
        self.read_performance_config()
    }

    /// Updates one or more keys' Hall-effect settings in RAM with mandatory readback verification.
    pub fn apply_performance_update(
        &mut self,
        update: &PerformanceUpdate,
    ) -> Result<PerformanceConfig, Error> {
        if update.key_indices.is_empty() {
            return Err(Error::InvalidParameter(
                "select at least one key for performance update".to_owned(),
            ));
        }
        for &key_index in &update.key_indices {
            if usize::from(key_index) >= KEY_COUNT {
                return Err(Error::InvalidParameter(format!(
                    "key index {key_index} out of range 0..{KEY_COUNT}"
                )));
            }
        }

        let has_distance_fields = update.normal_press_um.is_some()
            || update.normal_return_um.is_some()
            || update.rt_press_um.is_some()
            || update.rt_return_um.is_some()
            || update.top_dead_zone_um.is_some()
            || update.bottom_dead_zone_um.is_some()
            || update.rt_pro_initial_press_um.is_some();

        if update.mode.is_none() && !has_distance_fields {
            return Err(Error::InvalidParameter(
                "performance update must change at least one field".to_owned(),
            ));
        }

        let mut current = self.read_performance_config()?;

        // Mode-only updates write only key_property (81 B), matching firmware protocol.
        if !has_distance_fields {
            let mode = update.mode.expect("checked above");
            let raw = mode.to_raw().ok_or_else(|| {
                Error::InvalidParameter(format!("cannot write unknown key mode {mode:?}"))
            })?;
            let mut prop = [0u8; KEY_COUNT];
            for (idx, existing) in current.modes.iter().enumerate() {
                prop[idx] = existing.to_raw().ok_or_else(|| {
                    Error::InvalidParameter(format!(
                        "existing key mode {existing:?} at index {idx} cannot be written"
                    ))
                })?;
            }
            for &key_index in &update.key_indices {
                prop[usize::from(key_index)] = raw;
            }
            self.write_and_verify(REGION_KEY_PROPERTY.address, &prop)?;
            return self.read_performance_config();
        }

        for &key_index in &update.key_indices {
            let idx = usize::from(key_index);
            if let Some(mode) = update.mode {
                current.modes[idx] = mode;
            }
            if let Some(v) = update.normal_press_um {
                current.normal_press_um[idx] = v;
            }
            if let Some(v) = update.normal_return_um {
                current.normal_return_um[idx] = v;
            }
            if let Some(v) = update.rt_press_um {
                current.rt_press_um[idx] = v;
            }
            if let Some(v) = update.rt_return_um {
                current.rt_return_um[idx] = v;
            }
            if let Some(v) = update.top_dead_zone_um {
                current.top_dead_zone_um[idx] = v;
            }
            if let Some(v) = update.bottom_dead_zone_um {
                current.bottom_dead_zone_um[idx] = v;
            }
            if let Some(v) = update.rt_pro_initial_press_um {
                current.rt_pro_initial_press_um[idx] = v;
            }
            if update.normal_press_um.is_some() || update.normal_return_um.is_some() {
                validate_normal_ordering(
                    idx,
                    current.normal_press_um[idx],
                    current.normal_return_um[idx],
                    update.allow_equal_normal,
                )?;
            }
        }

        self.write_performance_regions_verified(&current)?;
        self.read_performance_config()
    }

    fn write_performance_regions_verified(
        &mut self,
        perf: &PerformanceConfig,
    ) -> Result<(), Error> {
        let encoded = encode_performance_regions(perf)?;
        self.write_and_verify(REGION_KEY_PROPERTY.address, &encoded.property)?;
        self.write_and_verify(REGION_KEY_NORMAL_PRESS.address, &encoded.normal_press)?;
        self.write_and_verify(REGION_KEY_NORMAL_RETURN.address, &encoded.normal_return)?;
        self.write_and_verify(REGION_KEY_PRESS.address, &encoded.rt_press)?;
        self.write_and_verify(REGION_KEY_RETURN.address, &encoded.rt_return)?;
        self.write_and_verify(REGION_KEY_TOP_DEAD.address, &encoded.top_dead)?;
        self.write_and_verify(REGION_KEY_BOTTOM_DEAD.address, &encoded.bottom_dead)?;
        self.write_and_verify(REGION_KEY_PRESS_PRO.address, &encoded.rt_pro_press)?;
        Ok(())
    }

    /// Writes one SOCD override keycode (`key_map_cover`) in RAM and verifies readback.
    pub fn set_socd_override(
        &mut self,
        key_index: u8,
        keycode: i16,
    ) -> Result<KeymapConfig, Error> {
        if keycode != KEYCODE_EMPTY && !is_supported_keycode(keycode) {
            return Err(Error::InvalidParameter(format!(
                "SOCD keycode {keycode} is not in the Rainy 75 RT supported catalog"
            )));
        }
        let addr = socd_slot_address(key_index)?;
        self.write_and_verify(addr, &keycode.to_le_bytes())?;
        self.read_keymap_config()
    }

    /// Clears one key's SOCD override (`KEYCODE_EMPTY`) in RAM and verifies readback.
    pub fn clear_socd_override(&mut self, key_index: u8) -> Result<KeymapConfig, Error> {
        self.set_socd_override(key_index, KEYCODE_EMPTY)
    }

    /// Applies Rainy 75 RT opposing-key SOCD quick setup (`A-D` or `W-S`) in RAM.
    pub fn apply_socd_quick_setup(&mut self, pair: SocdQuickPair) -> Result<KeymapConfig, Error> {
        let (first_idx, first_code, second_idx, second_code) = match pair {
            SocdQuickPair::Ad => (SOCD_INDEX_A, KEYCODE_D, SOCD_INDEX_D, KEYCODE_A),
            SocdQuickPair::Ws => (SOCD_INDEX_W, KEYCODE_S, SOCD_INDEX_S, KEYCODE_W),
        };
        let addr1 = socd_slot_address(first_idx)?;
        let addr2 = socd_slot_address(second_idx)?;
        self.write_and_verify(addr1, &first_code.to_le_bytes())?;
        self.write_and_verify(addr2, &second_code.to_le_bytes())?;
        self.read_keymap_config()
    }

    /// Clears all 81 SOCD overrides (`key_map_cover`) in RAM and verifies readback.
    pub fn clear_all_socd_overrides(&mut self) -> Result<KeymapConfig, Error> {
        let mut buf = [0u8; KEY_COUNT * 2];
        let empty = KEYCODE_EMPTY.to_le_bytes();
        for chunk in buf.as_chunks_mut::<2>().0 {
            *chunk = empty;
        }
        self.write_and_verify(REGION_KEY_MAP_COVER.address, &buf)?;
        self.read_keymap_config()
    }

    /// Reads one key's `key_bind_mode` and 48-byte `bind_key_setting` slot.
    pub fn read_advanced_key_slot(&mut self, key_index: u8) -> Result<AdvancedKeySlot, Error> {
        let mode_addr = bind_mode_address(key_index)?;
        let slot_addr = bind_setting_address(key_index)?;
        let mode_bytes = self.read_raw(mode_addr, 1)?;
        let slot_bytes = self.read_raw(slot_addr, BIND_KEY_SETTING_SLOT_LEN)?;
        decode_advanced_key_slot(key_index, BindMode::from_raw(mode_bytes[0]), &slot_bytes)
    }

    /// Configures a Combo (mode 1) binding on `key_index` in RAM with readback verification.
    pub fn set_combo_key(
        &mut self,
        key_index: u8,
        config: &ComboKeyConfig,
    ) -> Result<(KeymapConfig, AdvancedKeySlot), Error> {
        let mode_addr = bind_mode_address(key_index)?;
        let slot_base = bind_setting_address(key_index)?;
        let (keycode_bytes, cover) = encode_combo_slot_parts(config)?;

        self.write_and_verify(mode_addr, &[1])?;
        self.write_and_verify(slot_base + 16, &keycode_bytes)?;
        self.write_and_verify(slot_base + 47, &[cover])?;

        let keymap = self.read_keymap_config()?;
        let slot = self.read_advanced_key_slot(key_index)?;
        Ok((keymap, slot))
    }

    /// Configures a DKS (mode 2) 48-byte binding on `key_index` in RAM with readback verification.
    pub fn set_dks_key(
        &mut self,
        key_index: u8,
        config: &DksKeyConfig,
    ) -> Result<(KeymapConfig, AdvancedKeySlot), Error> {
        let mode_addr = bind_mode_address(key_index)?;
        let slot_base = bind_setting_address(key_index)?;
        let slot_bytes = encode_dks_slot(config)?;

        self.write_and_verify(mode_addr, &[2])?;
        self.write_and_verify(slot_base, &slot_bytes)?;

        let keymap = self.read_keymap_config()?;
        let slot = self.read_advanced_key_slot(key_index)?;
        Ok((keymap, slot))
    }

    /// Resets one key's advanced bind mode (`key_bind_mode`) back to Normal (`0`) in RAM.
    pub fn clear_advanced_key(&mut self, key_index: u8) -> Result<KeymapConfig, Error> {
        let mode_addr = bind_mode_address(key_index)?;
        self.write_and_verify(mode_addr, &[0])?;
        self.read_keymap_config()
    }

    /// Applies one clean-room starter game preset across performance and SOCD regions in RAM.
    pub fn apply_game_preset(
        &mut self,
        preset_id: &str,
        enable_socd_ad: bool,
    ) -> Result<DeviceSnapshot, Error> {
        let (perf, socd_codes) = build_game_preset(preset_id, enable_socd_ad)?;
        self.write_performance_regions_verified(&perf)?;

        let mut socd_bytes = [0u8; KEY_COUNT * 2];
        for (idx, code) in socd_codes.iter().enumerate() {
            socd_bytes[idx * 2..idx * 2 + 2].copy_from_slice(&code.to_le_bytes());
        }
        self.write_and_verify(REGION_KEY_MAP_COVER.address, &socd_bytes)?;
        self.read_full_snapshot()
    }

    /// Reads the per-key magnetic switch types (`0x80070144`).
    pub fn read_switch_bodies(&mut self) -> Result<Vec<SwitchType>, Error> {
        let raw = self.read_region(REGION_KEY_BODY)?;
        decode_switch_bodies(&raw)
    }

    /// Assigns one of the four fixed magnetic switch types to selected keys with 162-byte readback verify.
    pub fn set_switch_bodies(
        &mut self,
        key_indices: &[u8],
        switch_type: SwitchType,
    ) -> Result<Vec<SwitchType>, Error> {
        if key_indices.is_empty() {
            return Err(Error::InvalidParameter(
                "select at least one key to update switch type".to_owned(),
            ));
        }
        if switch_type.to_raw().is_none() {
            return Err(Error::InvalidParameter(format!(
                "unsupported switch type {switch_type:?}"
            )));
        }
        for &idx in key_indices {
            if usize::from(idx) >= KEY_COUNT {
                return Err(Error::InvalidParameter(format!(
                    "key index {idx} out of range 0..{KEY_COUNT}"
                )));
            }
        }

        let mut switches = self.read_switch_bodies()?;
        for &idx in key_indices {
            switches[usize::from(idx)] = switch_type;
        }
        let encoded = encode_switch_bodies(&switches)?;
        self.write_and_verify(REGION_KEY_BODY.address, &encoded)?;
        self.read_switch_bodies()
    }

    /// Reads global backlight, dynamic effect, tactile light, and per-key LED config.
    pub fn read_lighting_config(&mut self) -> Result<LightingConfig, Error> {
        let rgb = self.read_region(REGION_KEY_RGB)?;
        let rgb_mode = self.read_region(REGION_KEY_RGB_MODE)?;
        let public = self.read_region(REGION_KEY_RGB_PUBLIC)?;
        let dynamic = self.read_region(REGION_KEY_DYNAMIC)?;
        let tactile = self.read_region(REGION_TACTILE_LIGHT)?;
        decode_lighting_config(&rgb, &rgb_mode, &public, &dynamic, &tactile)
    }

    /// Applies validated global RGB lighting updates in RAM and verifies each written field.
    pub fn apply_lighting_global_update(
        &mut self,
        update: &LightingGlobalUpdate,
    ) -> Result<LightingConfig, Error> {
        // Validate every requested field before transmitting any HID write.
        let effect_raw = match update.effect_option_id {
            Some(option_id) => Some(encode_dynamic_effect_option(option_id)?),
            None => None,
        };
        let brightness = match update.brightness {
            Some(val) => Some(validate_brightness(val)?),
            None => None,
        };
        let sleep_secs = match update.sleep_timeout_secs {
            Some(secs) => Some(validate_sleep_timeout(secs)?),
            None => None,
        };

        if let Some(enabled) = update.enabled {
            self.write_and_verify(ADDR_RGB_ENABLE, &[u8::from(enabled)])?;
        }
        if let Some(raw) = effect_raw {
            self.write_and_verify(ADDR_LIGHT_MODE, &[raw])?;
        }
        if let Some(hue) = update.hue {
            self.write_and_verify(ADDR_LIGHT_HUE, &[hue])?;
        }
        if let Some(sat) = update.saturation {
            self.write_and_verify(ADDR_LIGHT_SATURATION, &[sat])?;
        }
        if let Some(val) = brightness {
            self.write_and_verify(ADDR_LIGHT_BRIGHTNESS, &[val])?;
        }
        if let Some(speed) = update.speed {
            self.write_and_verify(ADDR_LIGHT_SPEED, &[speed])?;
        }
        if let Some(caps) = update.caps_indicator {
            self.write_and_verify(ADDR_CAPS_ENABLE, &[u8::from(caps)])?;
        }
        if let Some(fn_ind) = update.fn_indicator {
            self.write_and_verify(ADDR_RGB_FN_ENABLE, &[u8::from(fn_ind)])?;
        }
        if let Some(win_lock) = update.win_lock_indicator {
            self.write_and_verify(ADDR_WIN_LOCK_STATE, &[u8::from(win_lock)])?;
        }
        if let Some(tactile) = update.tactile_light {
            self.write_and_verify(ADDR_TACTILE_LIGHT, &[u8::from(tactile)])?;
        }
        if let Some(secs) = sleep_secs {
            self.write_and_verify(ADDR_LIGHT_SLEEP_TIME, &secs.to_le_bytes())?;
        }

        self.read_lighting_config()
    }

    /// Writes full per-key RGB colors and modes (mapped onto 85 LEDs) with readback verification.
    pub fn set_per_key_lighting(&mut self, per_key: &[KeyRgb]) -> Result<LightingConfig, Error> {
        let (rgb_buf, mode_buf) = encode_per_key_lighting(per_key)?;
        self.write_and_verify(REGION_KEY_RGB.address, &rgb_buf)?;
        self.write_and_verify(REGION_KEY_RGB_MODE.address, &mode_buf)?;
        self.read_lighting_config()
    }

    /// Updates a subset of logical keys' RGB color and mode in RAM with readback verification.
    pub fn update_per_key_lighting(
        &mut self,
        updates: &[PerKeyLightingUpdate],
    ) -> Result<LightingConfig, Error> {
        if updates.is_empty() {
            return Err(Error::InvalidParameter(
                "at least one key must be selected for per-key lighting update".to_owned(),
            ));
        }
        for item in updates {
            if usize::from(item.key_index) >= KEY_COUNT {
                return Err(Error::InvalidParameter(format!(
                    "key index {} out of range 0..{KEY_COUNT}",
                    item.key_index
                )));
            }
        }

        let mut current = self.read_lighting_config()?;
        for item in updates {
            let slot = &mut current.per_key[usize::from(item.key_index)];
            slot.mode = item.mode;
            slot.color = item.color;
        }
        self.set_per_key_lighting(&current.per_key)
    }

    /// Captures a lossless open JSON backup of all writable configuration sections.
    pub fn export_backup(&mut self) -> Result<ConfigBackup, Error> {
        self.export_backup_sections(BackupRestoreScope::default())
    }

    /// Captures selected configuration sections into an open schema v2 JSON export file.
    pub fn export_backup_sections(
        &mut self,
        scope: BackupRestoreScope,
    ) -> Result<ConfigBackup, Error> {
        if scope.is_empty() {
            return Err(Error::InvalidParameter(
                "select at least one configuration section to export".to_owned(),
            ));
        }

        let firmware = self.read_firmware_version()?;
        let profiles = self.read_profile_state()?;
        let active_profile_name = profiles
            .profiles
            .get(usize::from(profiles.active_index))
            .map(|slot| slot.name.clone())
            .unwrap_or_default();

        let (key_map, key_map_fn) = if scope.keymap {
            (
                self.read_region(REGION_KEY_MAP)?,
                self.read_region(REGION_KEY_MAP_FN)?,
            )
        } else {
            (Vec::new(), Vec::new())
        };

        let (key_rgb, key_rgb_mode, key_rgb_public, key_dynamic, tactile_light) = if scope.lighting
        {
            (
                self.read_region(REGION_KEY_RGB)?,
                self.read_region(REGION_KEY_RGB_MODE)?,
                self.read_region(REGION_KEY_RGB_PUBLIC)?,
                self.read_region(REGION_KEY_DYNAMIC)?,
                self.read_region(REGION_TACTILE_LIGHT)?,
            )
        } else {
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
        };

        let performance = if scope.performance {
            Some(PerformanceBackupRegions {
                key_property: self.read_region(REGION_KEY_PROPERTY)?,
                key_normal_press: self.read_region(REGION_KEY_NORMAL_PRESS)?,
                key_normal_return: self.read_region(REGION_KEY_NORMAL_RETURN)?,
                key_press: self.read_region(REGION_KEY_PRESS)?,
                key_return: self.read_region(REGION_KEY_RETURN)?,
                key_top_dead: self.read_region(REGION_KEY_TOP_DEAD)?,
                key_bottom_dead: self.read_region(REGION_KEY_BOTTOM_DEAD)?,
                key_press_pro: self.read_region(REGION_KEY_PRESS_PRO)?,
            })
        } else {
            None
        };

        let advanced = if scope.advanced {
            let key_map_cover = self.read_region(REGION_KEY_MAP_COVER)?;
            let key_bind_mode = self.read_region(REGION_KEY_BIND_MODE)?;
            let mut bind_slots = Vec::new();
            for (idx, &mode_raw) in key_bind_mode.iter().enumerate() {
                if mode_raw == 1 || mode_raw == 2 {
                    let key_index = idx as u8;
                    let slot_addr = bind_setting_address(key_index)?;
                    let bytes = self.read_raw(slot_addr, BIND_KEY_SETTING_SLOT_LEN)?;
                    bind_slots.push(AdvancedSlotBackup { key_index, bytes });
                }
            }
            Some(AdvancedBackupRegions {
                key_map_cover,
                key_bind_mode,
                bind_slots,
            })
        } else {
            None
        };

        let backup = ConfigBackup {
            schema_version: BACKUP_SCHEMA_VERSION,
            vendor_id: VENDOR_ID,
            product_id: PRODUCT_ID,
            firmware_packed: firmware.packed,
            firmware_display: firmware.display,
            active_profile_index: profiles.active_index,
            active_profile_name,
            regions: BackupRegions {
                key_map,
                key_map_fn,
                key_rgb,
                key_rgb_mode,
                key_rgb_public,
                key_dynamic,
                tactile_light,
                performance,
                advanced,
            },
        };
        backup.validate()?;
        Ok(backup)
    }

    /// Captures a complete schema v3 backup covering `0x8007xxxx` globals and all enabled profiles.
    pub fn export_full_device_backup(&mut self) -> Result<FullDeviceBackup, Error> {
        let firmware = self.read_firmware_version()?;
        let hardware_serial = match self.read_hardware_serial() {
            Ok(serial) => Some(serial),
            Err(
                err @ (Error::DeviceDisconnected(_)
                | Error::NotConnected
                | Error::PermissionDenied(_)),
            ) => return Err(err),
            Err(_) => None,
        };

        let current_config = self.read_region(REGION_CURRENT_CONFIG)?;
        let key_config_name = self.read_region(REGION_KEY_CONFIG_NAME)?;
        let key_body = self.read_region(REGION_KEY_BODY)?;
        let top_value = self.read_region(REGION_TOP_VALUE)?;
        let bot_value = self.read_region(REGION_BOT_VALUE)?;
        let profile_state = decode_profile_state(&current_config, &key_config_name)?;
        let orig_active = profile_state.active_index;

        let mut profile_entries = Vec::new();
        let active_backup = self.export_backup()?;
        let active_auto = self.read_region(REGION_AUTO_CALIB_ENABLE)?[0];
        profile_entries.push(ProfileBackupEntry {
            profile_index: orig_active,
            profile_name: active_backup.active_profile_name,
            auto_calib_enable: active_auto,
            regions: active_backup.regions,
        });

        let other_enabled: Vec<u8> = profile_state
            .profiles
            .iter()
            .filter(|slot| slot.enabled && slot.index != orig_active)
            .map(|slot| slot.index)
            .collect();

        let mut switched = false;
        let loop_res: Result<(), Error> = (|| {
            for target_idx in other_enabled {
                self.switch_profile_raw(target_idx)?;
                switched = true;
                let profile_backup = self.export_backup()?;
                let auto = self.read_region(REGION_AUTO_CALIB_ENABLE)?[0];
                profile_entries.push(ProfileBackupEntry {
                    profile_index: target_idx,
                    profile_name: profile_backup.active_profile_name,
                    auto_calib_enable: auto,
                    regions: profile_backup.regions,
                });
            }
            Ok(())
        })();

        if switched && self.connected {
            let restore_res = self.switch_profile_raw(orig_active);
            if loop_res.is_ok() {
                restore_res?;
            }
        }
        loop_res?;

        profile_entries.sort_by_key(|entry| entry.profile_index);
        let full = FullDeviceBackup {
            schema_version: FULL_BACKUP_SCHEMA_VERSION,
            vendor_id: VENDOR_ID,
            product_id: PRODUCT_ID,
            firmware_packed: firmware.packed,
            firmware_display: firmware.display,
            hardware_serial,
            active_profile_index: orig_active,
            global_regions: FullGlobalBackup {
                current_config,
                key_config_name,
                key_body,
                top_value,
                bot_value,
            },
            profiles: profile_entries,
        };
        full.validate()?;
        Ok(full)
    }

    fn switch_profile_raw(&mut self, profile_index: u8) -> Result<(), Error> {
        let request = encode_profile_switch_request(profile_index)?;
        self.write_report_tracked(&request)?;

        let deadline = Instant::now() + self.config.profile_switch_timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(Error::Timeout {
                    attempts: 1,
                    timeout_ms: self.config.profile_switch_timeout.as_millis() as u64,
                });
            }
            let raw_report = match self.transport.read_report_timeout(remaining) {
                Ok(Some(buf)) => buf,
                Ok(None) => {
                    return Err(Error::Timeout {
                        attempts: 1,
                        timeout_ms: self.config.profile_switch_timeout.as_millis() as u64,
                    });
                }
                Err(err) => return Err(self.handle_transport_error(err)),
            };
            match decode_input_report(&raw_report) {
                Ok(InboundFrame::ConfigChanged {
                    profile_index: resp_idx,
                }) if resp_idx == profile_index => return Ok(()),
                Ok(InboundFrame::Telemetry(_)) => continue,
                Ok(other) => {
                    return Err(Error::UnexpectedResponse(format!(
                        "unexpected frame while switching to profile #{}: {other:?}",
                        profile_index + 1
                    )));
                }
                Err(err) => return Err(err),
            }
        }
    }

    /// Restores selected regions from a validated `ConfigBackup` with readback verification.
    pub fn restore_backup(
        &mut self,
        backup: &ConfigBackup,
        scope: BackupRestoreScope,
        save: bool,
    ) -> Result<DeviceSnapshot, Error> {
        backup.validate()?;
        if scope.is_empty() {
            return Err(Error::InvalidParameter(
                "select at least one backup section to restore".to_owned(),
            ));
        }

        let available = backup.available_sections();
        if scope.keymap && !available.keymap {
            return Err(Error::InvalidParameter(
                "backup file does not contain keymap regions".to_owned(),
            ));
        }
        if scope.lighting && !available.lighting {
            return Err(Error::InvalidParameter(
                "backup file does not contain lighting regions".to_owned(),
            ));
        }
        if scope.performance && !available.performance {
            return Err(Error::InvalidParameter(
                "backup file does not contain performance regions".to_owned(),
            ));
        }
        if scope.advanced && !available.advanced {
            return Err(Error::InvalidParameter(
                "backup file does not contain advanced key regions".to_owned(),
            ));
        }

        if scope.keymap {
            self.write_and_verify(REGION_KEY_MAP.address, &backup.regions.key_map)?;
            self.write_and_verify(REGION_KEY_MAP_FN.address, &backup.regions.key_map_fn)?;
        }
        if scope.lighting {
            self.write_and_verify(REGION_KEY_RGB.address, &backup.regions.key_rgb)?;
            self.write_and_verify(REGION_KEY_RGB_MODE.address, &backup.regions.key_rgb_mode)?;
            self.write_and_verify(
                REGION_KEY_RGB_PUBLIC.address,
                &backup.regions.key_rgb_public,
            )?;
            self.write_and_verify(REGION_KEY_DYNAMIC.address, &backup.regions.key_dynamic)?;
            self.write_and_verify(REGION_TACTILE_LIGHT.address, &backup.regions.tactile_light)?;
        }
        if scope.performance
            && let Some(perf) = &backup.regions.performance
        {
            self.write_and_verify(REGION_KEY_PROPERTY.address, &perf.key_property)?;
            self.write_and_verify(REGION_KEY_NORMAL_PRESS.address, &perf.key_normal_press)?;
            self.write_and_verify(REGION_KEY_NORMAL_RETURN.address, &perf.key_normal_return)?;
            self.write_and_verify(REGION_KEY_PRESS.address, &perf.key_press)?;
            self.write_and_verify(REGION_KEY_RETURN.address, &perf.key_return)?;
            self.write_and_verify(REGION_KEY_TOP_DEAD.address, &perf.key_top_dead)?;
            self.write_and_verify(REGION_KEY_BOTTOM_DEAD.address, &perf.key_bottom_dead)?;
            self.write_and_verify(REGION_KEY_PRESS_PRO.address, &perf.key_press_pro)?;
        }
        if scope.advanced
            && let Some(adv) = &backup.regions.advanced
        {
            self.write_and_verify(REGION_KEY_MAP_COVER.address, &adv.key_map_cover)?;
            self.write_and_verify(REGION_KEY_BIND_MODE.address, &adv.key_bind_mode)?;
            for slot in &adv.bind_slots {
                let addr = bind_setting_address(slot.key_index)?;
                self.write_and_verify(addr, &slot.bytes)?;
            }
        }
        if save {
            self.save_to_flash()?;
        }

        self.read_full_snapshot()
    }

    /// Validates firmware compatibility, captures an automatic pre-import backup, and imports selected sections.
    pub fn import_config(
        &mut self,
        backup: &ConfigBackup,
        options: ImportOptions,
    ) -> Result<ImportResult, Error> {
        backup.validate()?;
        if options.scope.is_empty() {
            return Err(Error::InvalidParameter(
                "select at least one configuration section to import".to_owned(),
            ));
        }

        let current_fw = self.read_firmware_version()?;
        if !options.allow_firmware_mismatch && current_fw.packed != backup.firmware_packed {
            return Err(Error::InvalidParameter(format!(
                "configuration firmware {} does not match connected keyboard firmware {}",
                backup.firmware_display, current_fw.display
            )));
        }

        let pre_import_backup = self.export_backup()?;
        let snapshot = self.restore_backup(backup, options.scope, options.save)?;
        Ok(ImportResult {
            snapshot,
            pre_import_backup,
        })
    }

    /// Reads auto-calibration state and per-key ADC calibration endpoints.
    pub fn read_calibration_config(&mut self) -> Result<CalibrationConfig, Error> {
        let auto = self.read_region(REGION_AUTO_CALIB_ENABLE)?;
        let top = self.read_region(REGION_TOP_VALUE)?;
        let bottom = self.read_region(REGION_BOT_VALUE)?;
        decode_calibration_config(&auto, &top, &bottom)
    }

    /// Toggles firmware auto-calibration (`0x80080B89`) with readback verification and optional flash save.
    pub fn set_auto_calibration(
        &mut self,
        enabled: bool,
        save: bool,
    ) -> Result<CalibrationConfig, Error> {
        self.write_and_verify(REGION_AUTO_CALIB_ENABLE.address, &[u8::from(enabled)])?;
        if save {
            self.save_to_flash()?;
        }
        self.read_calibration_config()
    }

    /// Starts the autonomous ~83 Hz 979-byte `0xFD` calibration stream via opcode `0xFE 01`.
    pub fn start_calibration_stream(&mut self) -> Result<(), Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }
        // Do not send 0x00 heartbeats while 0xFE 01 is active because firmware v0.0.43 cancels
        // the 979-byte calibration stream when 0x00 arrives.
        let req = encode_calibration_request(true);
        self.write_report_tracked(&req)?;
        self.calibration_active = true;
        Ok(())
    }

    /// Stops the `0xFE` calibration stream (`0xFE 00`) and drains any trailing `0xFD` frames.
    pub fn stop_calibration_stream(&mut self) -> Result<(), Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }
        let req = encode_calibration_request(false);
        self.write_report_tracked(&req)?;
        self.calibration_active = false;

        if !self.config.telemetry_drain_idle.is_zero() {
            let deadline = Instant::now() + self.config.telemetry_drain_idle * 4;
            while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                if remaining.is_zero() {
                    break;
                }
                let wait = remaining.min(self.config.telemetry_drain_idle);
                match self.transport.read_report_timeout(wait) {
                    Ok(Some(_)) => continue,
                    Ok(None) => break,
                    Err(err) => return Err(self.handle_transport_error(err)),
                }
            }
        }
        Ok(())
    }

    /// Writes validated 81-key `top_value` and `bot_value` ADC tables with readback verify and optional save.
    pub fn write_calibration_bounds(
        &mut self,
        top_adc: &[u16],
        bottom_adc: &[u16],
        save: bool,
    ) -> Result<CalibrationConfig, Error> {
        let (top_buf, bot_buf) = encode_calibration_bounds(top_adc, bottom_adc)?;
        self.write_and_verify(REGION_TOP_VALUE.address, &top_buf)?;
        self.write_and_verify(REGION_BOT_VALUE.address, &bot_buf)?;
        if save {
            if !self.config.retry_delay.is_zero() {
                thread::sleep(self.config.retry_delay * 2);
            }
            self.save_to_flash()?;
        }
        self.read_calibration_config()
    }

    /// Reads the complete confirmed configuration snapshot in sequence.
    pub fn read_full_snapshot(&mut self) -> Result<DeviceSnapshot, Error> {
        let firmware = self.read_firmware_version()?;
        let profiles = self.read_profile_state()?;
        let keymap = self.read_keymap_config()?;
        let performance = self.read_performance_config()?;
        let switches = self.read_switch_bodies()?;
        let lighting = self.read_lighting_config()?;
        let calibration = self.read_calibration_config()?;

        Ok(DeviceSnapshot {
            firmware,
            profiles,
            keymap,
            performance,
            switches,
            lighting,
            calibration,
        })
    }

    /// Sends one heartbeat (`0x00`) to trigger or extend a 50-frame `0xFD` telemetry burst.
    pub fn send_heartbeat(&mut self) -> Result<(), Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }
        let hb = encode_heartbeat_request();
        self.write_report_tracked(&hb)?;
        self.last_heartbeat_at = Some(Instant::now());
        Ok(())
    }

    /// Waits up to `timeout` for the next validated `0xFD` telemetry frame without blocking long.
    pub fn poll_telemetry_frame(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<TelemetryFrame>, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(None);
            }

            let raw_report = match self.transport.read_report_timeout(remaining) {
                Ok(Some(buf)) => buf,
                Ok(None) => return Ok(None),
                Err(err) => return Err(self.handle_transport_error(err)),
            };

            match decode_input_report(&raw_report) {
                Ok(InboundFrame::Telemetry(frame)) => return Ok(Some(frame)),
                Ok(_) => continue,
                Err(err) => {
                    tracing::debug!(error = %err, "Ignoring invalid frame while polling telemetry");
                    continue;
                }
            }
        }
    }

    /// Sends heartbeat (`0x00`) with retries and returns the first validated `0xFD` telemetry frame.
    pub fn sample_telemetry(&mut self) -> Result<TelemetryFrame, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let hb = encode_heartbeat_request();
        let attempts = self.config.max_attempts.max(1);
        let mut last_error: Option<Error> = None;

        for attempt in 0..attempts {
            self.write_report_tracked(&hb)?;
            self.last_heartbeat_at = Some(Instant::now());

            let deadline = Instant::now() + self.config.telemetry_timeout;
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    last_error = Some(Error::Timeout {
                        attempts: attempt + 1,
                        timeout_ms: self.config.telemetry_timeout.as_millis() as u64,
                    });
                    break;
                }

                let raw_report = match self.transport.read_report_timeout(remaining) {
                    Ok(Some(buf)) => buf,
                    Ok(None) => {
                        last_error = Some(Error::Timeout {
                            attempts: attempt + 1,
                            timeout_ms: self.config.telemetry_timeout.as_millis() as u64,
                        });
                        break;
                    }
                    Err(err) => return Err(self.handle_transport_error(err)),
                };

                match decode_input_report(&raw_report) {
                    Ok(InboundFrame::Telemetry(frame)) => return Ok(frame),
                    Ok(_) => continue,
                    Err(err) => {
                        last_error = Some(err);
                        break;
                    }
                }
            }

            if attempt + 1 < attempts && !self.config.retry_delay.is_zero() {
                thread::sleep(self.config.retry_delay);
            }
        }

        Err(last_error.unwrap_or(Error::Timeout {
            attempts,
            timeout_ms: self.config.telemetry_timeout.as_millis() as u64,
        }))
    }

    fn handle_transport_error(&mut self, err: TransportError) -> Error {
        if matches!(
            err,
            TransportError::Disconnected(_) | TransportError::Closed
        ) {
            self.close_immediately();
        }
        Error::from(err)
    }
}

impl<T: HidTransport> Drop for Rainy75RtClient<T> {
    fn drop(&mut self) {
        self.disconnect();
    }
}
