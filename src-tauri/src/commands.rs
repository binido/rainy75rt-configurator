use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rainy75rt_core::{
    AdvancedKeySlot, BackupRestoreScope, CalibrationAccumulator, CalibrationApplyResult,
    CalibrationConfig, ComboKeyConfig, ConfigBackup, DetectedDevice, DeviceSnapshot, DeviceSummary,
    DksKeyConfig, DynamicEffectPreset, Error, FirmwareEdition, FirmwareFlashResult,
    FirmwareFlashSupport, FirmwareStatusInfo, GamePresetInfo, ImportOptions, ImportResult,
    KeyLayer, KeycodeInfo, KeymapConfig, LightingConfig, LightingGlobalUpdate,
    PerKeyLightingUpdate, PerformanceConfig, PerformanceUpdate, ProfileState, Rainy75RtClient,
    SocdQuickPair, SwitchPresetInfo, SwitchType, ValidatedUf2Info, dynamic_effect_presets,
    enumerate_devices, firmware_flash_support, fixed_switch_presets, game_presets,
    is_active_dfu_supported, supported_keycodes, validate_uf2_image,
    verify_uf2_compatible_with_device, wait_and_flash_linux_dfu,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::{AppState, ConnectedSession, ConnectionStatus, IpcError};

/// Combined result returned after updating a Combo or DKS advanced key slot.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedKeyMutationResult {
    pub keymap: KeymapConfig,
    pub slot: AdvancedKeySlot,
}

async fn run_blocking<T, F>(f: F) -> Result<T, IpcError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, IpcError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|err| IpcError::internal(format!("background HID task failed: {err}")))?
}

fn with_connected_session<T, F>(
    session_lock: &Arc<std::sync::Mutex<Option<ConnectedSession>>>,
    op: F,
) -> Result<T, IpcError>
where
    F: FnOnce(&mut ConnectedSession) -> Result<T, Error>,
{
    let mut guard = session_lock
        .lock()
        .map_err(|_| IpcError::internal("session lock poisoned"))?;
    let active = guard.as_mut().ok_or(Error::NotConnected)?;
    match op(active) {
        Ok(value) => Ok(value),
        Err(err) => {
            if !active.client.is_connected() {
                *guard = None;
            }
            Err(IpcError::from(err))
        }
    }
}

/// Enumerates connected Rainy 75 RT vendor HID interfaces.
#[tauri::command]
pub async fn detect_devices() -> Result<Vec<DetectedDevice>, IpcError> {
    run_blocking(|| enumerate_devices().map_err(IpcError::from)).await
}

/// Returns the static Rainy 75 RT keycode catalog for the key picker.
#[tauri::command]
pub fn get_supported_keycodes() -> Vec<KeycodeInfo> {
    supported_keycodes().to_vec()
}

/// Returns the 20 supported dynamic RGB effect presets for Rainy 75 RT.
#[tauri::command]
pub fn get_dynamic_effects() -> Vec<DynamicEffectPreset> {
    dynamic_effect_presets().to_vec()
}

/// Returns built-in clean-room game key presets.
#[tauri::command]
pub fn get_game_presets() -> Vec<GamePresetInfo> {
    game_presets().to_vec()
}

/// Returns the four fixed magnetic switch profiles supported by Rainy 75 RT.
#[tauri::command]
pub fn get_switch_presets() -> Vec<SwitchPresetInfo> {
    fixed_switch_presets().to_vec()
}

/// Connects to a Rainy 75 RT interface (optionally by explicit path) and reads basic device info.
#[tauri::command]
pub async fn connect_device(
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<ConnectionStatus, IpcError> {
    state.stop_tester();
    state.cancel_calibration();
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
    state.stop_tester();
    state.cancel_calibration();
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
        with_connected_session(&session_lock, |active| {
            let device = active.device.clone();
            let summary = active.client.read_device_summary(device)?;
            active.summary = Some(summary.clone());
            Ok(summary)
        })
    })
    .await
}

/// Queries firmware edition (`0x74`) and update status from the connected keyboard.
#[tauri::command]
pub async fn get_firmware_status(
    state: State<'_, AppState>,
) -> Result<FirmwareStatusInfo, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| active.client.read_firmware_status())
    })
    .await
}

/// Reads the full confirmed configuration snapshot from the connected keyboard.
#[tauri::command]
pub async fn read_device_config(state: State<'_, AppState>) -> Result<DeviceSnapshot, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            let snapshot = active.client.read_full_snapshot()?;
            let active_profile_name = snapshot
                .profiles
                .profiles
                .get(usize::from(snapshot.profiles.active_index))
                .map(|p| p.name.clone())
                .unwrap_or_default();
            let hardware_serial = active
                .summary
                .as_ref()
                .and_then(|s| s.hardware_serial.clone());
            active.summary = Some(DeviceSummary {
                device: active.device.clone(),
                firmware: snapshot.firmware.clone(),
                hardware_serial,
                active_profile_index: snapshot.profiles.active_index,
                active_profile_name,
            });
            Ok(snapshot)
        })
    })
    .await
}

/// Remaps one key in RAM on `layer` with fixed-key enforcement and readback verification.
#[tauri::command]
pub async fn set_key_mapping(
    state: State<'_, AppState>,
    layer: KeyLayer,
    key_index: u8,
    keycode: i16,
) -> Result<KeymapConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.set_key_mapping(layer, key_index, keycode)
        })
    })
    .await
}

/// Clears one key binding to empty (`1000`) in RAM with readback verification.
#[tauri::command]
pub async fn clear_key_mapping(
    state: State<'_, AppState>,
    layer: KeyLayer,
    key_index: u8,
) -> Result<KeymapConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.clear_key_mapping(layer, key_index)
        })
    })
    .await
}

/// Applies validated global RGB lighting updates in RAM with readback verification.
#[tauri::command]
pub async fn update_lighting_global(
    state: State<'_, AppState>,
    update: LightingGlobalUpdate,
) -> Result<LightingConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.apply_lighting_global_update(&update)
        })
    })
    .await
}

/// Updates per-key RGB color and static/dynamic mode for selected keys with readback verification.
#[tauri::command]
pub async fn update_per_key_lighting(
    state: State<'_, AppState>,
    updates: Vec<PerKeyLightingUpdate>,
) -> Result<LightingConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.update_per_key_lighting(&updates)
        })
    })
    .await
}

/// Persists current RAM changes to keyboard flash via opcode `0x02`.
#[tauri::command]
pub async fn save_to_flash(state: State<'_, AppState>) -> Result<(), IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| active.client.save_to_flash())
    })
    .await
}

/// Reboots the keyboard MCU via opcode `0xFF`, stops telemetry, and clears the stale session.
#[tauri::command]
pub async fn reboot_keyboard(state: State<'_, AppState>) -> Result<ConnectionStatus, IpcError> {
    state.stop_tester();
    state.cancel_calibration();
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;
        let active = guard.as_mut().ok_or(Error::NotConnected)?;
        let res = active.client.reboot_keyboard();
        *guard = None;
        res?;
        Ok(ConnectionStatus::disconnected())
    })
    .await
}

/// Exports a lossless JSON backup of all writable configuration sections.
#[tauri::command]
pub async fn export_config_backup(state: State<'_, AppState>) -> Result<ConfigBackup, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| active.client.export_backup())
    })
    .await
}

/// Exports selected sections into an open schema v2 JSON configuration file.
#[tauri::command]
pub async fn export_config_sections(
    state: State<'_, AppState>,
    scope: BackupRestoreScope,
) -> Result<ConfigBackup, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.export_backup_sections(scope)
        })
    })
    .await
}

/// Restores validated backup regions with readback verification and optional flash save.
#[tauri::command]
pub async fn restore_config_backup(
    state: State<'_, AppState>,
    backup: ConfigBackup,
    scope: BackupRestoreScope,
    save: bool,
) -> Result<DeviceSnapshot, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.restore_backup(&backup, scope, save)
        })
    })
    .await
}

/// Validates firmware compatibility, captures an automatic pre-import backup, and imports selected sections.
#[tauri::command]
pub async fn import_config(
    state: State<'_, AppState>,
    backup: ConfigBackup,
    options: ImportOptions,
) -> Result<ImportResult, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            let result = active.client.import_config(&backup, options)?;
            let active_profile_name = result
                .snapshot
                .profiles
                .profiles
                .get(usize::from(result.snapshot.profiles.active_index))
                .map(|p| p.name.clone())
                .unwrap_or_default();
            let hardware_serial = active
                .summary
                .as_ref()
                .and_then(|s| s.hardware_serial.clone());
            active.summary = Some(DeviceSummary {
                device: active.device.clone(),
                firmware: result.snapshot.firmware.clone(),
                hardware_serial,
                active_profile_index: result.snapshot.profiles.active_index,
                active_profile_name,
            });
            Ok(result)
        })
    })
    .await
}

/// Switches active onboard profile (`0..4`) via opcode `0xC0` and reloads the full config snapshot.
#[tauri::command]
pub async fn switch_profile(
    state: State<'_, AppState>,
    profile_index: u8,
) -> Result<DeviceSnapshot, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            let snapshot = active.client.switch_profile(profile_index)?;
            let active_profile_name = snapshot
                .profiles
                .profiles
                .get(usize::from(snapshot.profiles.active_index))
                .map(|p| p.name.clone())
                .unwrap_or_default();
            let hardware_serial = active
                .summary
                .as_ref()
                .and_then(|s| s.hardware_serial.clone());
            active.summary = Some(DeviceSummary {
                device: active.device.clone(),
                firmware: snapshot.firmware.clone(),
                hardware_serial,
                active_profile_index: snapshot.profiles.active_index,
                active_profile_name,
            });
            Ok(snapshot)
        })
    })
    .await
}

/// Renames one onboard profile slot (`0..4`, max 10 chars) in RAM with readback verification.
#[tauri::command]
pub async fn set_profile_name(
    state: State<'_, AppState>,
    profile_index: u8,
    name: String,
) -> Result<ProfileState, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            let profiles = active.client.set_profile_name(profile_index, &name)?;
            if let Some(summary) = active.summary.as_mut()
                && summary.active_profile_index == profiles.active_index
                && let Some(slot) = profiles.profiles.get(usize::from(profiles.active_index))
            {
                summary.active_profile_name = slot.name.clone();
            }
            Ok(profiles)
        })
    })
    .await
}

/// Enables or disables onboard profile 3 (`index 2`) or profile 4 (`index 3`) in RAM.
#[tauri::command]
pub async fn set_profile_enabled(
    state: State<'_, AppState>,
    profile_index: u8,
    enabled: bool,
) -> Result<ProfileState, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.set_profile_enabled(profile_index, enabled)
        })
    })
    .await
}

/// Applies Hall-effect performance updates in RAM with readback verification.
#[tauri::command]
pub async fn update_performance(
    state: State<'_, AppState>,
    update: PerformanceUpdate,
) -> Result<PerformanceConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.apply_performance_update(&update)
        })
    })
    .await
}

/// Sets a single key's SOCD override keycode in RAM with readback verification.
#[tauri::command]
pub async fn set_socd_override(
    state: State<'_, AppState>,
    key_index: u8,
    keycode: i16,
) -> Result<KeymapConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.set_socd_override(key_index, keycode)
        })
    })
    .await
}

/// Clears one key's SOCD override in RAM with readback verification.
#[tauri::command]
pub async fn clear_socd_override(
    state: State<'_, AppState>,
    key_index: u8,
) -> Result<KeymapConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.clear_socd_override(key_index)
        })
    })
    .await
}

/// Applies Rainy 75 RT opposing-key SOCD quick setup (`A-D` or `W-S`) in RAM.
#[tauri::command]
pub async fn apply_socd_quick_setup(
    state: State<'_, AppState>,
    pair: SocdQuickPair,
) -> Result<KeymapConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.apply_socd_quick_setup(pair)
        })
    })
    .await
}

/// Clears all 81 SOCD overrides in RAM with readback verification.
#[tauri::command]
pub async fn clear_all_socd_overrides(
    state: State<'_, AppState>,
) -> Result<KeymapConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.clear_all_socd_overrides()
        })
    })
    .await
}

/// Reads one key's bind mode and 48-byte Combo/DKS slot from the keyboard.
#[tauri::command]
pub async fn read_advanced_key_slot(
    state: State<'_, AppState>,
    key_index: u8,
) -> Result<AdvancedKeySlot, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.read_advanced_key_slot(key_index)
        })
    })
    .await
}

/// Configures a Combo (mode 1) binding on one key in RAM with readback verification.
#[tauri::command]
pub async fn set_combo_key(
    state: State<'_, AppState>,
    key_index: u8,
    config: ComboKeyConfig,
) -> Result<AdvancedKeyMutationResult, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            let (keymap, slot) = active.client.set_combo_key(key_index, &config)?;
            Ok(AdvancedKeyMutationResult { keymap, slot })
        })
    })
    .await
}

/// Configures a DKS (mode 2) 48-byte slot on one key in RAM with readback verification.
#[tauri::command]
pub async fn set_dks_key(
    state: State<'_, AppState>,
    key_index: u8,
    config: DksKeyConfig,
) -> Result<AdvancedKeyMutationResult, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            let (keymap, slot) = active.client.set_dks_key(key_index, &config)?;
            Ok(AdvancedKeyMutationResult { keymap, slot })
        })
    })
    .await
}

/// Resets one key's Combo/DKS bind mode back to Normal (`0`) in RAM.
#[tauri::command]
pub async fn clear_advanced_key(
    state: State<'_, AppState>,
    key_index: u8,
) -> Result<KeymapConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.clear_advanced_key(key_index)
        })
    })
    .await
}

/// Applies one clean-room starter game preset across performance and SOCD regions in RAM.
#[tauri::command]
pub async fn apply_game_preset(
    state: State<'_, AppState>,
    preset_id: String,
    enable_socd_ad: bool,
) -> Result<DeviceSnapshot, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.apply_game_preset(&preset_id, enable_socd_ad)
        })
    })
    .await
}

/// Assigns one of the four fixed magnetic switch types to selected keys in RAM with readback verify.
#[tauri::command]
pub async fn set_switch_bodies(
    state: State<'_, AppState>,
    key_indices: Vec<u8>,
    switch_type: SwitchType,
) -> Result<Vec<SwitchType>, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.set_switch_bodies(&key_indices, switch_type)
        })
    })
    .await
}

/// Toggles firmware auto-calibration (`0x80080B89`) with readback verification and optional flash save.
#[tauri::command]
pub async fn set_auto_calibration(
    state: State<'_, AppState>,
    enabled: bool,
    save: bool,
) -> Result<CalibrationConfig, IpcError> {
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.set_auto_calibration(enabled, save)
        })
    })
    .await
}

/// Starts continuous ~25 Hz read-only Key Tester telemetry streaming via `key-tester-frame` events.
#[tauri::command]
pub async fn start_key_tester(app: AppHandle, state: State<'_, AppState>) -> Result<(), IpcError> {
    state.stop_tester();
    state.cancel_calibration();

    {
        let guard = state
            .session
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;
        match guard.as_ref() {
            Some(active) if active.client.is_connected() => {}
            _ => return Err(IpcError::from(Error::NotConnected)),
        }
    }

    let running = Arc::clone(&state.tester_running);
    let session_lock = Arc::clone(&state.session);
    running.store(true, Ordering::SeqCst);

    let handle = thread::spawn(move || {
        let mut last_hb = Instant::now() - Duration::from_secs(2);
        while running.load(Ordering::SeqCst) {
            let step_result = {
                let Ok(mut guard) = session_lock.lock() else {
                    break;
                };
                let Some(active) = guard.as_mut() else {
                    break;
                };
                if !active.client.is_connected() {
                    *guard = None;
                    break;
                }

                if last_hb.elapsed() >= Duration::from_millis(900) {
                    if let Err(err) = active.client.send_heartbeat() {
                        if !active.client.is_connected() {
                            *guard = None;
                        }
                        Err(err)
                    } else {
                        last_hb = Instant::now();
                        active
                            .client
                            .poll_telemetry_frame(Duration::from_millis(45))
                    }
                } else {
                    active
                        .client
                        .poll_telemetry_frame(Duration::from_millis(45))
                }
            };

            match step_result {
                Ok(Some(frame)) => {
                    let _ = app.emit("key-tester-frame", frame);
                }
                Ok(None) => {
                    thread::sleep(Duration::from_millis(2));
                }
                Err(Error::DeviceDisconnected(_) | Error::NotConnected) => {
                    break;
                }
                Err(err) => {
                    tracing::debug!(error = %err, "Transient error during Key Tester polling");
                    thread::sleep(Duration::from_millis(20));
                }
            }
        }
        running.store(false, Ordering::SeqCst);
        let _ = app.emit("key-tester-stopped", ());
    });

    let mut guard = state
        .tester_handle
        .lock()
        .map_err(|_| IpcError::internal("tester handle lock poisoned"))?;
    *guard = Some(handle);
    Ok(())
}

/// Stops any active Key Tester telemetry stream cleanly.
#[tauri::command]
pub async fn stop_key_tester(state: State<'_, AppState>) -> Result<(), IpcError> {
    state.stop_tester();
    Ok(())
}

/// Starts manual per-key calibration (`0xFE 01`) and emits live `calibration-progress` events.
#[tauri::command]
pub async fn start_manual_calibration(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), IpcError> {
    state.stop_tester();
    state.cancel_calibration();

    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.start_calibration_stream()
        })
    })
    .await?;

    {
        let mut acc_guard = state
            .calibration_accumulator
            .lock()
            .map_err(|_| IpcError::internal("calibration lock poisoned"))?;
        *acc_guard = Some(CalibrationAccumulator::new());
    }

    let running = Arc::clone(&state.calibration_running);
    let session_lock = Arc::clone(&state.session);
    let acc_lock = Arc::clone(&state.calibration_accumulator);
    running.store(true, Ordering::SeqCst);

    let handle = thread::spawn(move || {
        let started_at = Instant::now();
        let mut retried_start = false;
        let mut last_emit = Instant::now() - Duration::from_secs(1);
        let mut last_calibrated_count = 0usize;

        while running.load(Ordering::SeqCst) {
            let poll_result = {
                let Ok(mut guard) = session_lock.lock() else {
                    break;
                };
                let Some(active) = guard.as_mut() else {
                    break;
                };
                if !active.client.is_connected() {
                    *guard = None;
                    break;
                }
                let res = active
                    .client
                    .poll_telemetry_frame(Duration::from_millis(30));
                if matches!(res, Ok(None))
                    && !retried_start
                    && last_calibrated_count == 0
                    && started_at.elapsed() >= Duration::from_millis(250)
                {
                    let has_frames = acc_lock
                        .lock()
                        .ok()
                        .and_then(|g| g.as_ref().map(|a| a.snapshot(true).frames_received > 0))
                        .unwrap_or(false);
                    if !has_frames {
                        retried_start = true;
                        let _ = active.client.start_calibration_stream();
                    }
                }
                res
            };

            match poll_result {
                Ok(Some(frame)) => {
                    let snapshot = {
                        let Ok(mut guard) = acc_lock.lock() else {
                            break;
                        };
                        let Some(acc) = guard.as_mut() else {
                            break;
                        };
                        acc.ingest_raw(&frame.raw_adc).ok()
                    };
                    if let Some(snap) = snapshot {
                        let progressed = snap.calibrated_count != last_calibrated_count;
                        if progressed || last_emit.elapsed() >= Duration::from_millis(40) {
                            last_calibrated_count = snap.calibrated_count;
                            last_emit = Instant::now();
                            let _ = app.emit("calibration-progress", snap);
                        }
                    }
                }
                Ok(None) => {
                    thread::sleep(Duration::from_millis(2));
                }
                Err(Error::DeviceDisconnected(_) | Error::NotConnected) => {
                    break;
                }
                Err(err) => {
                    tracing::debug!(error = %err, "Transient error during calibration polling");
                    thread::sleep(Duration::from_millis(20));
                }
            }
        }

        running.store(false, Ordering::SeqCst);
        let _ = app.emit("calibration-stopped", ());
    });

    let mut guard = state
        .calibration_handle
        .lock()
        .map_err(|_| IpcError::internal("calibration handle lock poisoned"))?;
    *guard = Some(handle);
    Ok(())
}

/// Cancels an active manual calibration session (`0xFE 00`) without writing any bounds.
#[tauri::command]
pub async fn cancel_manual_calibration(state: State<'_, AppState>) -> Result<(), IpcError> {
    state.stop_calibration_thread();
    if let Ok(mut guard) = state.calibration_accumulator.lock() {
        *guard = None;
    }
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;
        if let Some(active) = guard.as_mut()
            && active.client.is_connected()
        {
            let _ = active.client.stop_calibration_stream();
        }
        Ok(())
    })
    .await
}

/// Finishes manual calibration, merges calibrated keys with existing ADC tables, and writes verified bounds.
#[tauri::command]
pub async fn finish_manual_calibration(
    state: State<'_, AppState>,
    save: bool,
) -> Result<CalibrationApplyResult, IpcError> {
    state.stop_calibration_thread();
    let acc = state
        .calibration_accumulator
        .lock()
        .map_err(|_| IpcError::internal("calibration lock poisoned"))?
        .take()
        .ok_or_else(|| {
            IpcError::from(Error::InvalidParameter(
                "no active calibration session".to_owned(),
            ))
        })?;

    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active.client.stop_calibration_stream()?;
            thread::sleep(Duration::from_millis(100));
            let previous_calibration = active.client.read_calibration_config()?;
            let merged = acc.merge_into(&previous_calibration)?;
            let calibration = active.client.write_calibration_bounds(
                &merged.top_adc,
                &merged.bottom_adc,
                save,
            )?;
            Ok(CalibrationApplyResult {
                calibration,
                previous_calibration,
                updated_keys: merged.updated_keys,
                saved_to_flash: save,
            })
        })
    })
    .await
}

/// Writes explicit 81-key `top_value` and `bot_value` ADC tables (for one-click calibration undo).
#[tauri::command]
pub async fn restore_calibration_bounds(
    state: State<'_, AppState>,
    top_adc: Vec<u16>,
    bottom_adc: Vec<u16>,
    save: bool,
) -> Result<CalibrationConfig, IpcError> {
    state.stop_tester();
    state.cancel_calibration();
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            active
                .client
                .write_calibration_bounds(&top_adc, &bottom_adc, save)
        })
    })
    .await
}

/// Combined UF2 validation result paired with connected-device compatibility checks.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Uf2ValidationReport {
    pub uf2: ValidatedUf2Info,
    pub device_edition: Option<FirmwareEdition>,
    pub compatible: bool,
    pub compatibility_error: Option<String>,
}

/// Reports whether active `0xFC` DFU flashing is enabled on the current OS build.
#[tauri::command]
pub fn get_firmware_flash_support() -> FirmwareFlashSupport {
    firmware_flash_support()
}

/// Strictly validates a user-selected local `.uf2` file and checks connected keyboard compatibility.
#[tauri::command]
pub async fn validate_uf2_file(
    state: State<'_, AppState>,
    bytes: Vec<u8>,
) -> Result<Uf2ValidationReport, IpcError> {
    state.stop_tester();
    state.cancel_calibration();
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let uf2 = validate_uf2_image(&bytes).map_err(IpcError::from)?;
        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;
        if let Some(active) = guard.as_mut() {
            let status = active
                .client
                .read_firmware_status()
                .map_err(IpcError::from)?;
            let compat = verify_uf2_compatible_with_device(
                &uf2,
                status.edition,
                active.device.product.as_deref(),
                true,
            );
            Ok(Uf2ValidationReport {
                uf2,
                device_edition: Some(status.edition),
                compatible: compat.is_ok(),
                compatibility_error: compat.err().map(|e| e.to_string()),
            })
        } else {
            Ok(Uf2ValidationReport {
                uf2,
                device_edition: None,
                compatible: false,
                compatibility_error: Some(
                    "Connect the Rainy 75 RT first to check edition match.".to_owned(),
                ),
            })
        }
    })
    .await
}

/// Exports a complete schema v3 device backup (globals + all enabled profiles) directly to disk.
#[tauri::command]
pub async fn export_full_backup_to_disk(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, IpcError> {
    state.stop_tester();
    state.cancel_calibration();
    let backup_dir = resolve_backup_dir(&app)?;
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        with_connected_session(&session_lock, |active| {
            let full = active.client.export_full_device_backup()?;
            write_full_backup_file(&backup_dir, "rainy75rt-full-backup", &full)
        })
    })
    .await
}

/// Executes the guarded Linux-only DFU firmware update (`0xFC` + `RainyDLD` sequential UF2 write).
#[tauri::command]
pub async fn flash_firmware_uf2(
    app: AppHandle,
    state: State<'_, AppState>,
    filename: String,
    bytes: Vec<u8>,
    allow_unknown_hash: bool,
) -> Result<FirmwareFlashResult, IpcError> {
    if !is_active_dfu_supported() {
        return Err(IpcError::from(Error::InvalidParameter(
            firmware_flash_support()
                .reason
                .unwrap_or_else(|| "active DFU flashing is disabled on this OS".to_owned()),
        )));
    }
    state.stop_tester();
    state.cancel_calibration();
    let backup_dir = resolve_backup_dir(&app)?;
    let session_lock = Arc::clone(&state.session);
    run_blocking(move || {
        let uf2 = validate_uf2_image(&bytes).map_err(IpcError::from)?;

        let (previous_firmware, backup_path) = {
            let mut guard = session_lock
                .lock()
                .map_err(|_| IpcError::internal("session lock poisoned"))?;
            let active = guard.as_mut().ok_or(Error::NotConnected)?;
            let status = active.client.read_firmware_status()?;
            verify_uf2_compatible_with_device(
                &uf2,
                status.edition,
                active.device.product.as_deref(),
                allow_unknown_hash,
            )?;

            let full = active.client.export_full_device_backup()?;
            let prefix = format!("rainy75rt-pre-flash-{}", status.current.display);
            let saved_path = write_full_backup_file(&backup_dir, &prefix, &full)?;

            active.client.enter_dfu_mode()?;
            *guard = None;
            (status.current, saved_path)
        };

        let bootloader = wait_and_flash_linux_dfu(&bytes, &filename, Duration::from_secs(15))
            .map_err(IpcError::from)?;

        let (device, mut client) = Rainy75RtClient::connect(None).map_err(IpcError::from)?;
        let summary = match client.read_device_summary(device.clone()) {
            Ok(summary) => summary,
            Err(err) => {
                client.disconnect();
                return Err(IpcError::from(err));
            }
        };
        let current_firmware = summary.firmware.clone();

        let mut guard = session_lock
            .lock()
            .map_err(|_| IpcError::internal("session lock poisoned"))?;
        *guard = Some(ConnectedSession {
            device,
            client,
            summary: Some(summary),
        });

        Ok(FirmwareFlashResult {
            previous_firmware,
            current_firmware,
            uf2,
            bootloader,
            backup_path,
        })
    })
    .await
}

fn resolve_backup_dir(app: &AppHandle) -> Result<PathBuf, IpcError> {
    let base = app
        .path()
        .app_data_dir()
        .map_err(|err| IpcError::internal(format!("could not resolve app data dir: {err}")))?;
    let dir = base.join("backups");
    fs::create_dir_all(&dir)
        .map_err(|err| IpcError::internal(format!("could not create backup dir: {err}")))?;
    Ok(dir)
}

fn write_full_backup_file(
    dir: &std::path::Path,
    prefix: &str,
    backup: &rainy75rt_core::FullDeviceBackup,
) -> Result<String, Error> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let path = dir.join(format!("{prefix}-{ts}.json"));
    let text = serde_json::to_string_pretty(backup)
        .map_err(|err| Error::InvalidParameter(format!("failed serializing full backup: {err}")))?;
    fs::write(&path, &text)
        .map_err(|err| Error::Transport(format!("failed writing backup file: {err}")))?;
    if fs::metadata(&path).map(|m| m.len() == 0).unwrap_or(true) {
        return Err(Error::Transport(format!(
            "pre-flash backup verification failed for {}",
            path.to_string_lossy()
        )));
    }
    Ok(path.to_string_lossy().into_owned())
}
