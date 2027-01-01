use std::sync::{Arc, Mutex};

use rainy75rt_core::{DetectedDevice, DeviceSummary, Error, HidapiTransport, Rainy75RtClient};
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
            Error::PermissionDenied(_) => (
                "permission_denied",
                Some(
                    "On Linux, ensure your user has hidraw permissions (for example via the plugdev group or a udev rule for 36b0:352f).",
                ),
            ),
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
