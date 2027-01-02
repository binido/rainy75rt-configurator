import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AdvancedKeyMutationResult,
  AdvancedKeySlot,
  BackupRestoreScope,
  CalibrationApplyResult,
  CalibrationConfig,
  CalibrationSessionSnapshot,
  ComboKeyConfig,
  ConfigBackup,
  ConnectionStatus,
  DetectedDevice,
  DeviceSnapshot,
  DeviceSummary,
  DksKeyConfig,
  DynamicEffectPreset,
  FirmwareFlashResult,
  FirmwareFlashSupport,
  FirmwareStatusInfo,
  GamePresetInfo,
  ImportOptions,
  ImportResult,
  IpcError,
  KeyLayer,
  KeycodeInfo,
  KeymapConfig,
  LightingConfig,
  LightingGlobalUpdate,
  PerKeyLightingUpdate,
  PerformanceConfig,
  PerformanceUpdate,
  ProfileState,
  SocdQuickPair,
  SwitchPresetInfo,
  SwitchType,
  TelemetryFrame,
  Uf2ValidationReport,
} from "./types.js";

export function isDesktopRuntime(): boolean {
  return isTauri();
}

export function normalizeIpcError(err: unknown): IpcError {
  if (
    typeof err === "object" &&
    err !== null &&
    "code" in err &&
    "message" in err
  ) {
    const candidate = err as {
      code: unknown;
      message: unknown;
      hint?: unknown;
    };
    return {
      code: String(candidate.code),
      message: String(candidate.message),
      hint: typeof candidate.hint === "string" ? candidate.hint : null,
    };
  }
  if (err instanceof Error) {
    return { code: "unknown_error", message: err.message, hint: null };
  }
  return { code: "unknown_error", message: String(err), hint: null };
}

function requireDesktop(): void {
  if (!isTauri()) {
    const err: IpcError = {
      code: "not_in_tauri",
      message: "Tauri desktop runtime is not active.",
      hint: "Launch the desktop application via `pnpm start` for USB HID access.",
    };
    throw err;
  }
}

export async function detectDevices(): Promise<DetectedDevice[]> {
  requireDesktop();
  return invoke<DetectedDevice[]>("detect_devices");
}

export async function getSupportedKeycodes(): Promise<KeycodeInfo[]> {
  requireDesktop();
  return invoke<KeycodeInfo[]>("get_supported_keycodes");
}

export async function getDynamicEffects(): Promise<DynamicEffectPreset[]> {
  requireDesktop();
  return invoke<DynamicEffectPreset[]>("get_dynamic_effects");
}

export async function getGamePresets(): Promise<GamePresetInfo[]> {
  requireDesktop();
  return invoke<GamePresetInfo[]>("get_game_presets");
}

export async function getSwitchPresets(): Promise<SwitchPresetInfo[]> {
  requireDesktop();
  return invoke<SwitchPresetInfo[]>("get_switch_presets");
}

export async function connectDevice(path?: string): Promise<ConnectionStatus> {
  requireDesktop();
  return invoke<ConnectionStatus>("connect_device", { path: path ?? null });
}

export async function disconnectDevice(): Promise<ConnectionStatus> {
  requireDesktop();
  return invoke<ConnectionStatus>("disconnect_device");
}

export async function getConnectionStatus(): Promise<ConnectionStatus> {
  requireDesktop();
  return invoke<ConnectionStatus>("get_connection_status");
}

export async function getDeviceInfo(): Promise<DeviceSummary> {
  requireDesktop();
  return invoke<DeviceSummary>("get_device_info");
}

export async function getFirmwareStatus(): Promise<FirmwareStatusInfo> {
  requireDesktop();
  return invoke<FirmwareStatusInfo>("get_firmware_status");
}

export async function readDeviceConfig(): Promise<DeviceSnapshot> {
  requireDesktop();
  return invoke<DeviceSnapshot>("read_device_config");
}

export async function setKeyMapping(
  layer: KeyLayer,
  keyIndex: number,
  keycode: number,
): Promise<KeymapConfig> {
  requireDesktop();
  return invoke<KeymapConfig>("set_key_mapping", { layer, keyIndex, keycode });
}

export async function clearKeyMapping(
  layer: KeyLayer,
  keyIndex: number,
): Promise<KeymapConfig> {
  requireDesktop();
  return invoke<KeymapConfig>("clear_key_mapping", { layer, keyIndex });
}

export async function updateLightingGlobal(
  update: LightingGlobalUpdate,
): Promise<LightingConfig> {
  requireDesktop();
  return invoke<LightingConfig>("update_lighting_global", { update });
}

export async function updatePerKeyLighting(
  updates: PerKeyLightingUpdate[],
): Promise<LightingConfig> {
  requireDesktop();
  return invoke<LightingConfig>("update_per_key_lighting", { updates });
}

export async function saveToFlash(): Promise<void> {
  requireDesktop();
  return invoke<void>("save_to_flash");
}

export async function rebootKeyboard(): Promise<ConnectionStatus> {
  requireDesktop();
  return invoke<ConnectionStatus>("reboot_keyboard");
}

export async function exportConfigBackup(): Promise<ConfigBackup> {
  requireDesktop();
  return invoke<ConfigBackup>("export_config_backup");
}

export async function exportConfigSections(
  scope: BackupRestoreScope,
): Promise<ConfigBackup> {
  requireDesktop();
  return invoke<ConfigBackup>("export_config_sections", { scope });
}

export async function restoreConfigBackup(
  backup: ConfigBackup,
  scope: BackupRestoreScope,
  save: boolean,
): Promise<DeviceSnapshot> {
  requireDesktop();
  return invoke<DeviceSnapshot>("restore_config_backup", {
    backup,
    scope,
    save,
  });
}

export async function importConfig(
  backup: ConfigBackup,
  options: ImportOptions,
): Promise<ImportResult> {
  requireDesktop();
  return invoke<ImportResult>("import_config", { backup, options });
}

export async function switchProfile(
  profileIndex: number,
): Promise<DeviceSnapshot> {
  requireDesktop();
  return invoke<DeviceSnapshot>("switch_profile", { profileIndex });
}

export async function setProfileName(
  profileIndex: number,
  name: string,
): Promise<ProfileState> {
  requireDesktop();
  return invoke<ProfileState>("set_profile_name", { profileIndex, name });
}

export async function setProfileEnabled(
  profileIndex: number,
  enabled: boolean,
): Promise<ProfileState> {
  requireDesktop();
  return invoke<ProfileState>("set_profile_enabled", { profileIndex, enabled });
}

export async function updatePerformance(
  update: PerformanceUpdate,
): Promise<PerformanceConfig> {
  requireDesktop();
  return invoke<PerformanceConfig>("update_performance", { update });
}

export async function setSocdOverride(
  keyIndex: number,
  keycode: number,
): Promise<KeymapConfig> {
  requireDesktop();
  return invoke<KeymapConfig>("set_socd_override", { keyIndex, keycode });
}

export async function clearSocdOverride(
  keyIndex: number,
): Promise<KeymapConfig> {
  requireDesktop();
  return invoke<KeymapConfig>("clear_socd_override", { keyIndex });
}

export async function applySocdQuickSetup(
  pair: SocdQuickPair,
): Promise<KeymapConfig> {
  requireDesktop();
  return invoke<KeymapConfig>("apply_socd_quick_setup", { pair });
}

export async function clearAllSocdOverrides(): Promise<KeymapConfig> {
  requireDesktop();
  return invoke<KeymapConfig>("clear_all_socd_overrides");
}

export async function readAdvancedKeySlot(
  keyIndex: number,
): Promise<AdvancedKeySlot> {
  requireDesktop();
  return invoke<AdvancedKeySlot>("read_advanced_key_slot", { keyIndex });
}

export async function setComboKey(
  keyIndex: number,
  config: ComboKeyConfig,
): Promise<AdvancedKeyMutationResult> {
  requireDesktop();
  return invoke<AdvancedKeyMutationResult>("set_combo_key", {
    keyIndex,
    config,
  });
}

export async function setDksKey(
  keyIndex: number,
  config: DksKeyConfig,
): Promise<AdvancedKeyMutationResult> {
  requireDesktop();
  return invoke<AdvancedKeyMutationResult>("set_dks_key", {
    keyIndex,
    config,
  });
}

export async function clearAdvancedKey(
  keyIndex: number,
): Promise<KeymapConfig> {
  requireDesktop();
  return invoke<KeymapConfig>("clear_advanced_key", { keyIndex });
}

export async function applyGamePreset(
  presetId: string,
  enableSocdAd: boolean,
): Promise<DeviceSnapshot> {
  requireDesktop();
  return invoke<DeviceSnapshot>("apply_game_preset", {
    presetId,
    enableSocdAd,
  });
}

export async function setSwitchBodies(
  keyIndices: number[],
  switchType: SwitchType,
): Promise<SwitchType[]> {
  requireDesktop();
  return invoke<SwitchType[]>("set_switch_bodies", { keyIndices, switchType });
}

export async function setAutoCalibration(
  enabled: boolean,
  save: boolean,
): Promise<CalibrationConfig> {
  requireDesktop();
  return invoke<CalibrationConfig>("set_auto_calibration", { enabled, save });
}

export async function startKeyTester(): Promise<void> {
  requireDesktop();
  return invoke<void>("start_key_tester");
}

export async function stopKeyTester(): Promise<void> {
  requireDesktop();
  return invoke<void>("stop_key_tester");
}

export async function onKeyTesterFrame(
  handler: (frame: TelemetryFrame) => void,
): Promise<UnlistenFn> {
  requireDesktop();
  return listen<TelemetryFrame>("key-tester-frame", (event) =>
    handler(event.payload),
  );
}

export async function onKeyTesterStopped(
  handler: () => void,
): Promise<UnlistenFn> {
  requireDesktop();
  return listen("key-tester-stopped", () => handler());
}

export async function startManualCalibration(): Promise<void> {
  requireDesktop();
  return invoke<void>("start_manual_calibration");
}

export async function cancelManualCalibration(): Promise<void> {
  requireDesktop();
  return invoke<void>("cancel_manual_calibration");
}

export async function finishManualCalibration(
  save: boolean,
): Promise<CalibrationApplyResult> {
  requireDesktop();
  return invoke<CalibrationApplyResult>("finish_manual_calibration", { save });
}

export async function restoreCalibrationBounds(
  topAdc: number[],
  bottomAdc: number[],
  save: boolean,
): Promise<CalibrationConfig> {
  requireDesktop();
  return invoke<CalibrationConfig>("restore_calibration_bounds", {
    topAdc,
    bottomAdc,
    save,
  });
}

export async function onCalibrationProgress(
  handler: (snapshot: CalibrationSessionSnapshot) => void,
): Promise<UnlistenFn> {
  requireDesktop();
  return listen<CalibrationSessionSnapshot>("calibration-progress", (event) =>
    handler(event.payload),
  );
}

export async function onCalibrationStopped(
  handler: () => void,
): Promise<UnlistenFn> {
  requireDesktop();
  return listen("calibration-stopped", () => handler());
}

export async function getFirmwareFlashSupport(): Promise<FirmwareFlashSupport> {
  requireDesktop();
  return invoke<FirmwareFlashSupport>("get_firmware_flash_support");
}

export async function validateUf2File(
  bytes: number[],
): Promise<Uf2ValidationReport> {
  requireDesktop();
  return invoke<Uf2ValidationReport>("validate_uf2_file", { bytes });
}

export async function exportFullBackupToDisk(): Promise<string> {
  requireDesktop();
  return invoke<string>("export_full_backup_to_disk");
}

export async function flashFirmwareUf2(
  filename: string,
  bytes: number[],
  allowUnknownHash: boolean,
): Promise<FirmwareFlashResult> {
  requireDesktop();
  return invoke<FirmwareFlashResult>("flash_firmware_uf2", {
    filename,
    bytes,
    allowUnknownHash,
  });
}
