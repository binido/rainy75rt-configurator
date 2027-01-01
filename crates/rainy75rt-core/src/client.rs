use std::thread;
use std::time::{Duration, Instant};

use crate::error::{Error, TransportError};
use crate::model::{
    CalibrationConfig, DetectedDevice, DeviceSnapshot, DeviceSummary, FirmwareVersion,
    KeymapConfig, LightingConfig, PerformanceConfig, ProfileState, SwitchType, TelemetryFrame,
};
use crate::protocol::frame::{
    InboundFrame, decode_input_report, encode_heartbeat_request, encode_read_request,
};
use crate::protocol::memory::{
    MemoryRegion, REGION_AUTO_CALIB_ENABLE, REGION_BOT_VALUE, REGION_CURRENT_CONFIG,
    REGION_FIRMWARE_VERSION, REGION_KEY_BIND_MODE, REGION_KEY_BODY, REGION_KEY_BOTTOM_DEAD,
    REGION_KEY_CONFIG_NAME, REGION_KEY_DYNAMIC, REGION_KEY_MAP, REGION_KEY_MAP_COVER,
    REGION_KEY_MAP_FN, REGION_KEY_NORMAL_PRESS, REGION_KEY_NORMAL_RETURN, REGION_KEY_PRESS,
    REGION_KEY_PRESS_PRO, REGION_KEY_PROPERTY, REGION_KEY_RETURN, REGION_KEY_RGB,
    REGION_KEY_RGB_MODE, REGION_KEY_RGB_PUBLIC, REGION_KEY_TOP_DEAD, REGION_TACTILE_LIGHT,
    REGION_TOP_VALUE, decode_calibration_config, decode_firmware_version, decode_keymap_config,
    decode_lighting_config, decode_performance_config, decode_profile_state, decode_switch_bodies,
};
use crate::transport::{HidTransport, HidapiTransport};

/// Timing and retry policy for serialized HID protocol transactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientConfig {
    pub read_timeout: Duration,
    pub telemetry_timeout: Duration,
    pub max_attempts: u8,
    pub retry_delay: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            read_timeout: Duration::from_millis(200),
            telemetry_timeout: Duration::from_millis(500),
            max_attempts: 3,
            retry_delay: Duration::from_millis(50),
        }
    }
}

/// Serialized client for confirmed read-only Rainy 75 RT protocol operations.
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

    /// Reads auto-calibration state and per-key ADC calibration endpoints.
    pub fn read_calibration_config(&mut self) -> Result<CalibrationConfig, Error> {
        let auto = self.read_region(REGION_AUTO_CALIB_ENABLE)?;
        let top = self.read_region(REGION_TOP_VALUE)?;
        let bottom = self.read_region(REGION_BOT_VALUE)?;
        decode_calibration_config(&auto, &top, &bottom)
    }

    /// Reads the complete confirmed read-only configuration snapshot in sequence.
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

    /// Sends one heartbeat (`0x00`) and returns the first validated `0xFD` telemetry frame.
    pub fn sample_telemetry(&mut self) -> Result<TelemetryFrame, Error> {
        if !self.connected {
            return Err(Error::NotConnected);
        }

        let hb = encode_heartbeat_request();
        if let Err(err) = self.transport.write_report(&hb) {
            return Err(self.handle_transport_error(err));
        }

        let deadline = Instant::now() + self.config.telemetry_timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(Error::Timeout {
                    attempts: 1,
                    timeout_ms: self.config.telemetry_timeout.as_millis() as u64,
                });
            }

            let raw_report = match self.transport.read_report_timeout(remaining) {
                Ok(Some(buf)) => buf,
                Ok(None) => {
                    return Err(Error::Timeout {
                        attempts: 1,
                        timeout_ms: self.config.telemetry_timeout.as_millis() as u64,
                    });
                }
                Err(err) => return Err(self.handle_transport_error(err)),
            };

            match decode_input_report(&raw_report) {
                Ok(InboundFrame::Telemetry(frame)) => return Ok(frame),
                Ok(_) => continue,
                Err(err) => return Err(err),
            }
        }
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
