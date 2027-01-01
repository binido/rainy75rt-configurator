use std::sync::Arc;

use rainy75rt_core::{
    DetectedDevice, DeviceSnapshot, DeviceSummary, Error, Rainy75RtClient, enumerate_devices,
};
use tauri::State;

use crate::state::{AppState, ConnectedSession, ConnectionStatus, IpcError};

async fn run_blocking<T, F>(f: F) -> Result<T, IpcError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, IpcError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|err| IpcError::internal(format!("background HID task failed: {err}")))?
}

/// Enumerates connected Rainy 75 RT vendor HID interfaces.
#[tauri::command]
pub async fn detect_devices() -> Result<Vec<DetectedDevice>, IpcError> {
    run_blocking(|| enumerate_devices().map_err(IpcError::from)).await
}

/// Connects to a Rainy 75 RT interface (optionally by explicit path) and reads basic device info.
#[tauri::command]
pub async fn connect_device(
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<ConnectionStatus, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;

        if let Some(mut existing) = guard.take() {
            existing.client.disconnect();
        }

        let (device, mut client) = Rainy75RtClient::connect(path.as_deref())?;
        let summary = match client.read_device_summary(device.clone()) {
            Ok(summary) => summary,
            Err(err) => {
                client.disconnect();
                return Err(IpcError::from(err));
            }
        };

        let connected = ConnectedSession {
            device,
            client,
            summary: Some(summary),
        };
        let status = ConnectionStatus::from_session(&connected);
        *guard = Some(connected);
        Ok(status)
    })
    .await
}

/// Closes any active keyboard connection cleanly.
#[tauri::command]
pub async fn disconnect_device(state: State<'_, AppState>) -> Result<ConnectionStatus, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;

        if let Some(mut existing) = guard.take() {
            existing.client.disconnect();
        }
        Ok(ConnectionStatus::disconnected())
    })
    .await
}

/// Returns the current connection state without sending HID traffic.
#[tauri::command]
pub async fn get_connection_status(
    state: State<'_, AppState>,
) -> Result<ConnectionStatus, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;

        let status = match guard.as_ref() {
            Some(active) if active.client.is_connected() => ConnectionStatus::from_session(active),
            Some(_) => {
                *guard = None;
                ConnectionStatus::disconnected()
            }
            None => ConnectionStatus::disconnected(),
        };
        Ok(status)
    })
    .await
}

/// Reads fresh device identity, firmware version, and active profile from the connected keyboard.
#[tauri::command]
pub async fn get_device_info(state: State<'_, AppState>) -> Result<DeviceSummary, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;

        let active = guard.as_mut().ok_or(Error::NotConnected)?;
        let device = active.device.clone();
        match active.client.read_device_summary(device) {
            Ok(summary) => {
                active.summary = Some(summary.clone());
                Ok(summary)
            }
            Err(err) => {
                if !active.client.is_connected() {
                    *guard = None;
                }
                Err(IpcError::from(err))
            }
        }
    })
    .await
}

/// Reads the full confirmed read-only configuration snapshot from the connected keyboard.
#[tauri::command]
pub async fn read_device_config(state: State<'_, AppState>) -> Result<DeviceSnapshot, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;

        let active = guard.as_mut().ok_or(Error::NotConnected)?;
        match active.client.read_full_snapshot() {
            Ok(snapshot) => {
                let active_profile_name = snapshot
                    .profiles
                    .profiles
                    .get(usize::from(snapshot.profiles.active_index))
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                active.summary = Some(DeviceSummary {
                    device: active.device.clone(),
                    firmware: snapshot.firmware.clone(),
                    active_profile_index: snapshot.profiles.active_index,
                    active_profile_name,
                });
                Ok(snapshot)
            }
            Err(err) => {
                if !active.client.is_connected() {
                    *guard = None;
                }
                Err(IpcError::from(err))
            }
        }
    })
    .await
}
