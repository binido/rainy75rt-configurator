export interface DetectedDevice {
  path: string;
  vendorId: number;
  productId: number;
  interfaceNumber: number;
  usagePage: number;
  usage: number;
  manufacturer: string | null;
  product: string | null;
  serialNumber: string | null;
  releaseNumber: number;
}

export interface FirmwareVersion {
  major: number;
  minor: number;
  patch: number;
  packed: number;
  display: string;
  latestKnownPacked: number;
  updateAvailable: boolean;
}

export interface ProfileSlot {
  index: number;
  name: string;
  enabled: boolean;
  active: boolean;
}

export interface ProfileState {
  activeIndex: number;
  config3Enabled: boolean;
  config4Enabled: boolean;
  profiles: ProfileSlot[];
}

export type KeyMode =
  | { kind: "normal" }
  | { kind: "rapidTrigger" }
  | { kind: "rapidTriggerPro" }
  | { kind: "unknown"; raw: number };

export type BindMode =
  | { kind: "normal" }
  | { kind: "combo" }
  | { kind: "dks" }
  | { kind: "unknown"; raw: number };

export type SwitchType =
  | { kind: "rgbMagneto" }
  | { kind: "magneto" }
  | { kind: "ciYuPro" }
  | { kind: "tianWangGaming" }
  | { kind: "unknown"; raw: number };

export interface KeyEntry {
  index: number;
  mainCode: number;
  mainLabel: string;
  fnCode: number;
  fnLabel: string;
  fnFixed: boolean;
  socdOverrideCode: number;
  socdOverrideLabel: string;
  bindMode: BindMode;
}

export interface KeymapConfig {
  keys: KeyEntry[];
}

export interface PerformanceConfig {
  modes: KeyMode[];
  normalPressUm: number[];
  normalReturnUm: number[];
  rtPressUm: number[];
  rtReturnUm: number[];
  topDeadZoneUm: number[];
  bottomDeadZoneUm: number[];
  rtProInitialPressUm: number[];
}

export type LedMode =
  { kind: "dynamic" } | { kind: "static" } | { kind: "unknown"; raw: number };

export interface RgbColor {
  r: number;
  g: number;
  b: number;
}

export interface KeyRgb {
  keyIndex: number;
  mode: LedMode;
  color: RgbColor;
}

export interface DynamicEffect {
  rawByte: number;
  optionId: number | null;
  name: string;
}

export interface LightingConfig {
  enabled: boolean;
  capsIndicator: boolean;
  unknownPublicByte2: number;
  fnIndicator: boolean;
  sleepTimeoutSecs: number;
  winLockIndicator: boolean;
  tactileLight: boolean;
  effect: DynamicEffect;
  hue: number;
  saturation: number;
  brightness: number;
  speed: number;
  perKey: KeyRgb[];
}

export interface CalibrationConfig {
  autoCalibrationEnabled: boolean;
  topAdc: number[];
  bottomAdc: number[];
}

export interface DeviceSummary {
  device: DetectedDevice;
  firmware: FirmwareVersion;
  activeProfileIndex: number;
  activeProfileName: string;
}

export interface ConnectionStatus {
  connected: boolean;
  device: DetectedDevice | null;
  summary: DeviceSummary | null;
}

export interface DeviceSnapshot {
  firmware: FirmwareVersion;
  profiles: ProfileState;
  keymap: KeymapConfig;
  performance: PerformanceConfig;
  switches: SwitchType[];
  lighting: LightingConfig;
  calibration: CalibrationConfig;
}

export interface IpcError {
  code: string;
  message: string;
  hint: string | null;
}
