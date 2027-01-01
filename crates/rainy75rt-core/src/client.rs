use std::thread;
use std::time::{Duration, Instant};

use crate::backup::{BACKUP_SCHEMA_VERSION, BackupRegions, BackupRestoreScope, ConfigBackup};
use crate::error::{Error, TransportError};
use crate::keycodes::is_supported_keycode;
use crate::model::{
    CalibrationConfig, DetectedDevice, DeviceSnapshot, DeviceSummary, FirmwareVersion, KeyLayer,
    KeyRgb, KeymapConfig, LightingConfig, LightingGlobalUpdate, PerKeyLightingUpdate,
    PerformanceConfig, ProfileState, SwitchType, TelemetryFrame,
};
use crate::protocol::frame::{
    InboundFrame, decode_input_report, encode_heartbeat_request, encode_read_request,
    encode_save_request, encode_write_request,
};
use crate::protocol::memory::{
    ADDR_CAPS_ENABLE, ADDR_LIGHT_BRIGHTNESS, ADDR_LIGHT_HUE, ADDR_LIGHT_MODE,
    ADDR_LIGHT_SATURATION, ADDR_LIGHT_SLEEP_TIME, ADDR_LIGHT_SPEED, ADDR_RGB_ENABLE,
    ADDR_RGB_FN_ENABLE, ADDR_TACTILE_LIGHT, ADDR_WIN_LOCK_STATE, MemoryRegion,
    REGION_AUTO_CALIB_ENABLE, REGION_BOT_VALUE, REGION_CURRENT_CONFIG, REGION_FIRMWARE_VERSION,
    REGION_KEY_BIND_MODE, REGION_KEY_BODY, REGION_KEY_BOTTOM_DEAD, REGION_KEY_CONFIG_NAME,
    REGION_KEY_DYNAMIC, REGION_KEY_MAP, REGION_KEY_MAP_COVER, REGION_KEY_MAP_FN,
    REGION_KEY_NORMAL_PRESS, REGION_KEY_NORMAL_RETURN, REGION_KEY_PRESS, REGION_KEY_PRESS_PRO,
    REGION_KEY_PROPERTY, REGION_KEY_RETURN, REGION_KEY_RGB, REGION_KEY_RGB_MODE,
    REGION_KEY_RGB_PUBLIC, REGION_KEY_TOP_DEAD, REGION_TACTILE_LIGHT, REGION_TOP_VALUE,
    decode_calibration_config, decode_firmware_version, decode_keymap_config,
    decode_lighting_config, decode_performance_config, decode_profile_state, decode_switch_bodies,
    encode_dynamic_effect_option, encode_per_key_lighting, key_slot_address, validate_brightness,
    validate_sleep_timeout,
};
use crate::protocol::{KEY_COUNT, KEYCODE_EMPTY, PRODUCT_ID, VENDOR_ID};
use crate::transport::{HidTransport, HidapiTransport};

/// Timing and retry policy for serialized HID protocol transactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientConfig {
    pub read_timeout: Duration,
    pub write_timeout: Duration,
    pub save_settle_delay: Duration,
    pub telemetry_timeout: Duration,
    pub max_attempts: u8,
    pub retry_delay: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            read_timeout: Duration::from_millis(200),
            write_timeout: Duration::from_millis(200),
            save_settle_delay: Duration::from_millis(250),
            telemetry_timeout: Duration::from_millis(500),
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
        }
    }

    /// Returns whether the client considers the underlying HID handle connected.
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Closes the underlying HID handle and marks the client disconnected.
    pub fn disconnect(&mut self) {
        if self.connected {
            self.transport.close();
            self.connected = false;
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
            if let Err(err) = self.transport.write_report(&request) {
                return Err(self.handle_transport_error(err));
            }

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
            if let Err(err) = self.transport.write_report(&request) {
                return Err(self.handle_transport_error(err));
            }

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
                    Ok(InboundFrame::WriteAck) => return Ok(()),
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
        if let Err(err) = self.transport.write_report(&request) {
            return Err(self.handle_transport_error(err));
        }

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

    /// Reads a lightweight summary (firmware + active profile) for `device`.
    pub fn read_device_summary(&mut self, device: DetectedDevice) -> Result<DeviceSummary, Error> {
        let firmware = self.read_firmware_version()?;
        let profiles = self.read_profile_state()?;
        let active_profile_name = profiles
            .profiles
            .get(usize::from(profiles.active_index))
            .map(|slot| slot.name.clone())
            .unwrap_or_default();

        Ok(DeviceSummary {
            device,
            firmware,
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

    /// Reads the per-key magnetic switch types (`0x80070144`).
    pub fn read_switch_bodies(&mut self) -> Result<Vec<SwitchType>, Error> {
        let raw = self.read_region(REGION_KEY_BODY)?;
        decode_switch_bodies(&raw)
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

    /// Captures a lossless open JSON backup of keymap and lighting regions.
    pub fn export_backup(&mut self) -> Result<ConfigBackup, Error> {
        let firmware = self.read_firmware_version()?;
        let profiles = self.read_profile_state()?;
        let active_profile_name = profiles
            .profiles
            .get(usize::from(profiles.active_index))
            .map(|slot| slot.name.clone())
            .unwrap_or_default();

        let regions = BackupRegions {
            key_map: self.read_region(REGION_KEY_MAP)?,
            key_map_fn: self.read_region(REGION_KEY_MAP_FN)?,
            key_rgb: self.read_region(REGION_KEY_RGB)?,
            key_rgb_mode: self.read_region(REGION_KEY_RGB_MODE)?,
            key_rgb_public: self.read_region(REGION_KEY_RGB_PUBLIC)?,
            key_dynamic: self.read_region(REGION_KEY_DYNAMIC)?,
            tactile_light: self.read_region(REGION_TACTILE_LIGHT)?,
        };

        let backup = ConfigBackup {
            schema_version: BACKUP_SCHEMA_VERSION,
            vendor_id: VENDOR_ID,
            product_id: PRODUCT_ID,
            firmware_packed: firmware.packed,
            firmware_display: firmware.display,
            active_profile_index: profiles.active_index,
            active_profile_name,
            regions,
        };
        backup.validate()?;
        Ok(backup)
    }

    /// Restores selected regions from a validated `ConfigBackup` with readback verification.
    pub fn restore_backup(
        &mut self,
        backup: &ConfigBackup,
        scope: BackupRestoreScope,
        save: bool,
    ) -> Result<DeviceSnapshot, Error> {
        backup.validate()?;
        if !scope.keymap && !scope.lighting {
            return Err(Error::InvalidParameter(
                "select at least one backup section (keymap or lighting) to restore".to_owned(),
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
        if save {
            self.save_to_flash()?;
        }

        self.read_full_snapshot()
    }

    /// Reads auto-calibration state and per-key ADC calibration endpoints.
    pub fn read_calibration_config(&mut self) -> Result<CalibrationConfig, Error> {
        let auto = self.read_region(REGION_AUTO_CALIB_ENABLE)?;
        let top = self.read_region(REGION_TOP_VALUE)?;
        let bottom = self.read_region(REGION_BOT_VALUE)?;
        decode_calibration_config(&auto, &top, &bottom)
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

    /// Sends heartbeat (`0x00`) with retries and returns the first validated `0xFD` telemetry frame.
    pub fn sample_telemetry(&mut self) -> Result<TelemetryFrame, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let hb = encode_heartbeat_request();
        let attempts = self.config.max_attempts.max(1);
        let mut last_error: Option<Error> = None;

        for attempt in 0..attempts {
            if let Err(err) = self.transport.write_report(&hb) {
                return Err(self.handle_transport_error(err));
            }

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
            self.disconnect();
        }
        Error::from(err)
    }
}
