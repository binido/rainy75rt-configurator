use std::ffi::CString;
use std::time::Duration;

use hidapi::{DeviceInfo, HidApi, HidDevice, HidError};

use crate::error::{Error, TransportError};
use crate::model::DetectedDevice;
use crate::protocol::{
    HID_WRITE_SIZE, PRODUCT_ID, REPORT_ID, REPORT_SIZE, USAGE_ID, USAGE_PAGE, VENDOR_ID,
    VENDOR_INTERFACE_NUMBER,
};

/// Narrow transport abstraction allowing deterministic unit tests with a mock backend.
pub trait HidTransport {
    /// Sends one 1024-byte logical output report to the vendor HID interface.
    fn write_report(&mut self, report: &[u8; REPORT_SIZE]) -> Result<(), TransportError>;

    /// Reads one 1024-byte input report, returning `Ok(None)` when `timeout` expires.
    fn read_report_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<[u8; REPORT_SIZE]>, TransportError>;

    /// Closes the underlying HID handle safely.
    fn close(&mut self);
}

/// Checks whether a `hidapi` interface descriptor matches the Rainy 75 RT vendor channel.
pub fn is_supported_interface(info: &DeviceInfo) -> bool {
    if info.vendor_id() != VENDOR_ID || info.product_id() != PRODUCT_ID {
        return false;
    }
    if info.usage_page() == USAGE_PAGE && info.usage() == USAGE_ID {
        return true;
    }
    // Some HID backends omit usage descriptors during enumeration, so fall back to interface 2.
    info.usage_page() == 0
        && info.usage() == 0
        && info.interface_number() == VENDOR_INTERFACE_NUMBER
}

fn to_detected_device(info: &DeviceInfo) -> DetectedDevice {
    DetectedDevice {
        path: info.path().to_string_lossy().into_owned(),
        vendor_id: info.vendor_id(),
        product_id: info.product_id(),
        interface_number: info.interface_number(),
        usage_page: info.usage_page(),
        usage: info.usage(),
        manufacturer: info.manufacturer_string().map(str::to_owned),
        product: info.product_string().map(str::to_owned),
        serial_number: info.serial_number().map(str::to_owned),
        release_number: info.release_number(),
    }
}

/// Enumerates all connected Rainy 75 RT vendor HID interfaces.
pub fn enumerate_devices() -> Result<Vec<DetectedDevice>, Error> {
    let api = HidApi::new().map_err(|err| Error::Transport(err.to_string()))?;
    let devices = api
        .device_list()
        .filter(|info| is_supported_interface(info))
        .map(to_detected_device)
        .collect();
    Ok(devices)
}

/// Real `hidapi`-backed transport for the Rainy 75 RT vendor interface.
pub struct HidapiTransport {
    device: Option<HidDevice>,
}

impl HidapiTransport {
    /// Opens the matching Rainy 75 RT vendor interface, optionally pinned to `path`.
    pub fn open(path: Option<&str>) -> Result<(DetectedDevice, Self), Error> {
        let api = HidApi::new().map_err(|err| Error::Transport(err.to_string()))?;
        let mut matches = api
            .device_list()
            .filter(|info| is_supported_interface(info))
            .map(to_detected_device)
            .collect::<Vec<_>>();

        let selected = match path {
            Some(wanted) => matches
                .into_iter()
                .find(|dev| dev.path == wanted)
                .ok_or_else(|| Error::DevicePathNotFound(wanted.to_owned()))?,
            None => {
                if matches.is_empty() {
                    return Err(Error::DeviceNotFound);
                }
                matches.remove(0)
            }
        };

        let c_path = CString::new(selected.path.as_str())
            .map_err(|_| Error::InvalidParameter("HID device path contains NUL byte".to_owned()))?;
        let device = api
            .open_path(c_path.as_c_str())
            .map_err(classify_open_error)?;

        Ok((
            selected,
            Self {
                device: Some(device),
            },
        ))
    }
}

impl HidTransport for HidapiTransport {
    fn write_report(&mut self, report: &[u8; REPORT_SIZE]) -> Result<(), TransportError> {
        let device = self.device.as_ref().ok_or(TransportError::Closed)?;
        // Prepend Report ID 0x00 so Linux hidraw and cross-platform hidapi send the exact
        // 1024-byte unnumbered output report without misinterpreting 0xBE as a report ID.
        let mut buf = [0u8; HID_WRITE_SIZE];
        buf[0] = REPORT_ID;
        buf[1..].copy_from_slice(report);

        match device.write(&buf) {
            Ok(written) if written >= REPORT_SIZE => Ok(()),
            Ok(written) => Err(TransportError::Io(format!(
                "short HID write: wrote {written} bytes, expected {HID_WRITE_SIZE}"
            ))),
            Err(err) => Err(classify_io_error(err)),
        }
    }

    fn read_report_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<[u8; REPORT_SIZE]>, TransportError> {
        let device = self.device.as_ref().ok_or(TransportError::Closed)?;
        let timeout_ms = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
        let mut buf = [0u8; REPORT_SIZE];

        match device.read_timeout(&mut buf, timeout_ms) {
            Ok(0) => Ok(None),
            Ok(n) if n <= REPORT_SIZE => Ok(Some(buf)),
            Ok(n) => Err(TransportError::Io(format!(
                "oversized HID read: {n} bytes exceeds {REPORT_SIZE}"
            ))),
            Err(err) => Err(classify_io_error(err)),
        }
    }

    fn close(&mut self) {
        self.device.take();
    }
}

impl Drop for HidapiTransport {
    fn drop(&mut self) {
        self.close();
    }
}

fn classify_open_error(err: HidError) -> Error {
    classify_open_error_message(&err.to_string())
}

pub(crate) fn classify_open_error_message(msg: &str) -> Error {
    let lower = msg.to_ascii_lowercase();
    if lower.contains("permission")
        || lower.contains("not permitted")
        || lower.contains("notpermitted")
        || lower.contains("access")
        || lower.contains("eacces")
        || lower.contains("eperm")
        || lower.contains("sharing violation")
        || lower.contains("another process")
        || lower.contains("exclusive")
    {
        Error::PermissionDenied(msg.to_owned())
    } else if lower.contains("no such")
        || lower.contains("not found")
        || lower.contains("cannot find the file")
    {
        Error::DeviceNotFound
    } else {
        Error::Transport(msg.to_owned())
    }
}

fn classify_io_error(err: HidError) -> TransportError {
    classify_io_error_message(&err.to_string())
}

pub(crate) fn classify_io_error_message(msg: &str) -> TransportError {
    let lower = msg.to_ascii_lowercase();
    if lower.contains("permission")
        || lower.contains("not permitted")
        || lower.contains("notpermitted")
        || lower.contains("access denied")
        || lower.contains("access is denied")
        || lower.contains("eperm")
    {
        TransportError::PermissionDenied(msg.to_owned())
    } else if lower.contains("no such device")
        || lower.contains("disconnected")
        || lower.contains("input/output error")
        || lower.contains("protocol error")
        || lower.contains("broken pipe")
        || lower.contains("enodev")
        || lower.contains("epipe")
        || lower.contains("removed")
        || lower.contains("not connected")
        || lower.contains("not attached")
        || lower.contains("notattached")
        || lower.contains("not functioning")
        || lower.contains("cannot find the file")
        || lower.contains("unplugged")
        || lower.contains("0x0000048f")
    {
        TransportError::Disconnected(msg.to_owned())
    } else {
        TransportError::Io(msg.to_owned())
    }
}
