import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  BackupRestoreScope,
  ConfigBackup,
  ConnectionStatus,
  DetectedDevice,
  DeviceSnapshot,
  DeviceSummary,
  DynamicEffectPreset,
  IpcError,
  KeyLayer,
  KeycodeInfo,
  KeymapConfig,
  LightingConfig,
  LightingGlobalUpdate,
  PerKeyLightingUpdate,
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

export async function exportConfigBackup(): Promise<ConfigBackup> {
  requireDesktop();
  return invoke<ConfigBackup>("export_config_backup");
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
