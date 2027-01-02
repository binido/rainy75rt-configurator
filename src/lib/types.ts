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

export type KeyLayer = "main" | "fn";

export type KeycodeCategory =
  "basic" | "extended" | "system" | "keyboard" | "rtOther";

export interface KeycodeInfo {
  code: number;
  label: string;
  category: KeycodeCategory;
}

export interface DynamicEffectPreset {
  optionId: number;
  rawByte: number;
  name: string;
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

export interface LightingGlobalUpdate {
  enabled?: boolean;
  effectOptionId?: number;
  hue?: number;
  saturation?: number;
  brightness?: number;
  speed?: number;
  capsIndicator?: boolean;
  fnIndicator?: boolean;
  winLockIndicator?: boolean;
  tactileLight?: boolean;
  sleepTimeoutSecs?: number;
}

export interface PerKeyLightingUpdate {
  keyIndex: number;
  mode: LedMode;
  color: RgbColor;
}

export interface PerformanceUpdate {
  keyIndices: number[];
  mode?: KeyMode;
  normalPressUm?: number;
  normalReturnUm?: number;
  allowEqualNormal?: boolean;
  rtPressUm?: number;
  rtReturnUm?: number;
  topDeadZoneUm?: number;
  bottomDeadZoneUm?: number;
  rtProInitialPressUm?: number;
}

export type SocdQuickPair = "ad" | "ws";

export type DksTriggerMode = "off" | "long" | "short";

export interface DksAction {
  keycode: number;
  label: string;
  bands: [DksTriggerMode, DksTriggerMode, DksTriggerMode, DksTriggerMode];
}

export interface DksActionInput {
  keycode: number;
  bands: [DksTriggerMode, DksTriggerMode, DksTriggerMode, DksTriggerMode];
}

export interface ComboKeyConfig {
  keycodes: [number, number, number, number];
  triggerOriginal: boolean;
}

export interface DksKeyConfig {
  actions: [DksActionInput, DksActionInput, DksActionInput, DksActionInput];
  topTravelUm: number;
  bottomTravelUm: number;
  singlePressTime: number;
  delayTime: number;
  randomDelayTime: number;
  triggerOriginal: boolean;
}

export interface AdvancedKeySlot {
  keyIndex: number;
  bindMode: BindMode;
  triggerOriginal: boolean;
  comboKeycodes: [number, number, number, number];
  comboLabels: [string, string, string, string];
  dksActions: [DksAction, DksAction, DksAction, DksAction];
  topTravelUm: number;
  bottomTravelUm: number;
  singlePressTime: number;
  delayTime: number;
  randomDelayTime: number;
}

export interface AdvancedKeyMutationResult {
  keymap: KeymapConfig;
  slot: AdvancedKeySlot;
}

export interface GamePresetInfo {
  id: string;
  name: string;
  description: string;
  supportsSocdAd: boolean;
}

export interface AdvancedSlotBackup {
  keyIndex: number;
  bytes: number[];
}

export interface PerformanceBackupRegions {
  keyProperty: number[];
  keyNormalPress: number[];
  keyNormalReturn: number[];
  keyPress: number[];
  keyReturn: number[];
  keyTopDead: number[];
  keyBottomDead: number[];
  keyPressPro: number[];
}

export interface AdvancedBackupRegions {
  keyMapCover: number[];
  keyBindMode: number[];
  bindSlots: AdvancedSlotBackup[];
}

export interface BackupRegions {
  keyMap?: number[];
  keyMapFn?: number[];
  keyRgb?: number[];
  keyRgbMode?: number[];
  keyRgbPublic?: number[];
  keyDynamic?: number[];
  tactileLight?: number[];
  performance?: PerformanceBackupRegions;
  advanced?: AdvancedBackupRegions;
}

export interface ConfigBackup {
  schemaVersion: number;
  vendorId: number;
  productId: number;
  firmwarePacked: number;
  firmwareDisplay: string;
  activeProfileIndex: number;
  activeProfileName: string;
  regions: BackupRegions;
}

export interface BackupRestoreScope {
  keymap: boolean;
  lighting: boolean;
  performance: boolean;
  advanced: boolean;
}

export interface ImportOptions {
  scope: BackupRestoreScope;
  save: boolean;
  allowFirmwareMismatch: boolean;
}

export interface ImportResult {
  snapshot: DeviceSnapshot;
  preImportBackup: ConfigBackup;
}

export interface CalibrationConfig {
  autoCalibrationEnabled: boolean;
  topAdc: number[];
  bottomAdc: number[];
}

export type CalibrationDirection = "risingOnPress" | "fallingOnPress";

export interface CalibrationKeyProgress {
  keyIndex: number;
  direction: CalibrationDirection;
  currentAdc: number;
  minAdc: number;
  maxAdc: number;
  span: number;
  calibrated: boolean;
}

export interface CalibrationSessionSnapshot {
  active: boolean;
  framesReceived: number;
  calibratedCount: number;
  canFinish: boolean;
  keys: CalibrationKeyProgress[];
}

export interface CalibrationApplyResult {
  calibration: CalibrationConfig;
  previousCalibration: CalibrationConfig;
  updatedKeys: number[];
  savedToFlash: boolean;
}

export interface SwitchPresetInfo {
  rawId: number;
  switchType: SwitchType;
  name: string;
  travelUm: number;
  color: RgbColor;
}

export interface TelemetryFrame {
  rawAdc: number[];
  heightsUm: number[];
  averaged: boolean;
}

export type FirmwareEdition = "standard" | "netBar" | "unknown";

export interface FirmwareStatusInfo {
  current: FirmwareVersion;
  edition: FirmwareEdition;
  recommendedFile: string;
  updateAvailable: boolean;
}

export interface ValidatedUf2Info {
  fileSize: number;
  blockCount: number;
  payloadBytes: number;
  familyId: number;
  startAddress: number;
  endAddress: number;
  edition: FirmwareEdition;
  productString: string;
  sha256: string;
  knownOfficial: boolean;
  knownLabel: string | null;
}

export interface Uf2ValidationReport {
  uf2: ValidatedUf2Info;
  deviceEdition: FirmwareEdition | null;
  compatible: boolean;
  compatibilityError: string | null;
}

export interface DfuBootloaderInfo {
  bootloader: string;
  model: string;
  boardId: string;
  date: string | null;
  volumeLabel: string | null;
}

export interface FirmwareFlashSupport {
  activeFlashSupported: boolean;
  platform: string;
  reason: string | null;
}

export interface FirmwareFlashResult {
  previousFirmware: FirmwareVersion;
  currentFirmware: FirmwareVersion;
  uf2: ValidatedUf2Info;
  bootloader: DfuBootloaderInfo;
  backupPath: string;
}

export interface DeviceSummary {
  device: DetectedDevice;
  firmware: FirmwareVersion;
  hardwareSerial: string | null;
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
