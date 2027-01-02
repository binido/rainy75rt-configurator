use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use rainy75rt_core::{
    CalibrationAccumulator, DetectedDevice, DeviceSummary, Error, HidapiTransport, Rainy75RtClient,
};
use serde::Serialize;

/// Active exclusive HID session held by the Tauri backend.
pub struct ConnectedSession {
    pub device: DetectedDevice,
    pub client: Rainy75RtClient<HidapiTransport>,
    pub summary: Option<DeviceSummary>,
}

/// Thread-safe serialized session state managed by Tauri.
#[derive(Default)]
pub struct AppState {
    pub session: Arc<Mutex<Option<ConnectedSession>>>,
    pub tester_running: Arc<AtomicBool>,
    pub tester_handle: Mutex<Option<JoinHandle<()>>>,
    pub calibration_running: Arc<AtomicBool>,
    pub calibration_handle: Mutex<Option<JoinHandle<()>>>,
    pub calibration_accumulator: Arc<Mutex<Option<CalibrationAccumulator>>>,
}

impl AppState {
    /// Signals any active Key Tester stream thread to stop and waits for it to exit cleanly.
    pub fn stop_tester(&self) {
        self.tester_running.store(false, Ordering::SeqCst);
        if let Ok(mut guard) = self.tester_handle.lock()
            && let Some(handle) = guard.take()
        {
            let _ = handle.join();
        }
    }

    /// Stops the calibration polling thread without clearing the accumulated samples.
    pub fn stop_calibration_thread(&self) {
        self.calibration_running.store(false, Ordering::SeqCst);
        if let Ok(mut guard) = self.calibration_handle.lock()
            && let Some(handle) = guard.take()
        {
            let _ = handle.join();
        }
    }

    /// Cancels any active manual calibration stream, clears samples, and sends `0xFE 00` if connected.
    pub fn cancel_calibration(&self) {
        self.stop_calibration_thread();
        let had_session = self
            .calibration_accumulator
            .lock()
            .ok()
            .and_then(|mut g| g.take())
            .is_some();
        if had_session
            && let Ok(mut guard) = self.session.lock()
            && let Some(active) = guard.as_mut()
            && active.client.is_connected()
        {
            let _ = active.client.stop_calibration_stream();
        }
    }
}

/// Serializable connection state returned to the frontend.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionStatus {
    pub connected: bool,
    pub device: Option<DetectedDevice>,
    pub summary: Option<DeviceSummary>,
}

impl ConnectionStatus {
    pub fn disconnected() -> Self {
        Self {
            connected: false,
            device: None,
            summary: None,
        }
    }

    pub fn from_session(session: &ConnectedSession) -> Self {
        Self {
            connected: session.client.is_connected(),
            device: Some(session.device.clone()),
            summary: session.summary.clone(),
        }
    }
}

/// Typed IPC error surfaced cleanly to the Svelte frontend.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub code: &'static str,
    pub message: String,
    pub hint: Option<&'static str>,
}

impl From<Error> for IpcError {
    fn from(err: Error) -> Self {
        let (code, hint) = match &err {
            Error::DeviceNotFound | Error::DevicePathNotFound(_) => (
                "device_not_found",
                Some(
                    "Connect the Rainy 75 RT over USB and close any browser tab holding WebHID access.",
                ),
            ),
            Error::PermissionDenied(_) => ("permission_denied", Some(permission_denied_hint())),
            Error::NotConnected => (
                "not_connected",
                Some("Connect to a detected keyboard first."),
            ),
            Error::DeviceDisconnected(_) => (
                "device_disconnected",
                Some("The keyboard disconnected. Reconnect USB and refresh devices."),
            ),
            Error::Timeout { .. } => (
                "timeout",
                Some("Ensure no other configurator or browser tab is accessing the keyboard."),
            ),
            Error::InvalidParameter(_)
            | Error::InvalidFrame(_)
            | Error::ChecksumMismatch { .. }
            | Error::UnexpectedResponse(_) => ("protocol_error", None),
            Error::Transport(_) => ("transport_error", None),
        };
        Self {
            code,
            message: err.to_string(),
            hint,
        }
    }
}

impl IpcError {
    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            code: "internal_error",
            message: message.into(),
            hint: None,
        }
    }
}

fn permission_denied_hint() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Grant Input Monitoring permission to Rainy 75 RT Configurator in System Settings > Privacy & Security, then restart the app."
    }
    #[cfg(target_os = "windows")]
    {
        "Close any browser tab or vendor driver holding exclusive HID access to the Rainy 75 RT, then try again."
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "Install the Linux udev rule (99-rainy75rt.rules with TAG+=\"uaccess\" or GROUP=\"plugdev\") for 36b0:352f, reload udev, and replug USB."
    }
}
