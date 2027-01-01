import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  ConnectionStatus,
  DetectedDevice,
  DeviceSnapshot,
  DeviceSummary,
  IpcError,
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
