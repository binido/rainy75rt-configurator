pub mod backup;
pub mod calibration;
pub mod client;
pub mod error;
pub mod firmware;
pub mod keycodes;
pub mod model;
pub mod protocol;
pub mod transport;

#[cfg(test)]
mod tests;

pub use backup::{
    AdvancedBackupRegions, AdvancedSlotBackup, BACKUP_SCHEMA_VERSION, BackupRegions,
    BackupRestoreScope, ConfigBackup, FULL_BACKUP_SCHEMA_VERSION, FullDeviceBackup,
    FullGlobalBackup, ImportOptions, ImportResult, PerformanceBackupRegions, ProfileBackupEntry,
};
pub use calibration::{CalibrationAccumulator, MergedCalibrationBounds};
pub use client::{ClientConfig, Rainy75RtClient};
pub use error::{Error, TransportError};
pub use firmware::{
    DFU_BOARD_ID, DFU_BOOTLOADER_PID, DFU_BOOTLOADER_VID, DFU_VOLUME_LABELS, DfuBootloaderInfo,
    FirmwareFlashResult, FirmwareFlashSupport, KNOWN_OFFICIAL_UF2_IMAGES, KnownOfficialUf2,
    RAINY75RT_APP_FLASH_END, RAINY75RT_APP_FLASH_START, RAINY75RT_UF2_FAMILY_ID, UF2_BLOCK_SIZE,
    ValidatedUf2Info, firmware_flash_support, is_active_dfu_supported, parse_info_uf2_txt,
    sha256_hex, validate_uf2_image, verify_uf2_compatible_with_device, wait_and_flash_linux_dfu,
};
pub use keycodes::{KeycodeCategory, KeycodeInfo, is_supported_keycode, supported_keycodes};
pub use model::{
    AdvancedKeySlot, BindMode, CalibrationApplyResult, CalibrationConfig, CalibrationDirection,
    CalibrationKeyProgress, CalibrationSessionSnapshot, ComboKeyConfig, DetectedDevice,
    DeviceSnapshot, DeviceSummary, DksAction, DksActionInput, DksKeyConfig, DksTriggerMode,
    DynamicEffect, DynamicEffectPreset, FirmwareEdition, FirmwareStatusInfo, FirmwareVersion,
    GamePresetInfo, KeyEntry, KeyLayer, KeyMode, KeyRgb, KeymapConfig, LedMode, LightingConfig,
    LightingGlobalUpdate, PerKeyLightingUpdate, PerformanceConfig, PerformanceUpdate, ProfileSlot,
    ProfileState, RgbColor, SocdQuickPair, SwitchPresetInfo, SwitchType, TelemetryFrame,
};
pub use protocol::memory::{
    ALLOWED_SLEEP_TIMEOUTS_SECS, FN_FIXED_KEY_INDICES, compute_travel_percent,
    dynamic_effect_presets, fixed_switch_presets, game_presets,
};
pub use protocol::{
    BRIGHTNESS_MAX, BRIGHTNESS_WARN_THRESHOLD, CALIBRATION_DIRECTION_MIDPOINT,
    CALIBRATION_LOCK_DELTA, CALIBRATION_PASS_DELTA, DKS_BOTTOM_MAX_UM, DKS_DELAY_TIME_MAX,
    DKS_SINGLE_TIME_MAX, DKS_SINGLE_TIME_MIN, DKS_TOP_MAX_UM, DKS_TOP_MIN_UM, KEY_COUNT,
    KEYCODE_EMPTY, LATEST_KNOWN_FIRMWARE, LATEST_NETBAR_FIRMWARE_FILE,
    LATEST_STANDARD_FIRMWARE_FILE, LED_COUNT, NORMAL_FORCE_EQUAL_THRESHOLD_UM, NORMAL_MIN_GAP_UM,
    NORMAL_TRAVEL_MAX_UM, NORMAL_TRAVEL_MIN_UM, OPCODE_ENTER_DFU, PRODUCT_ID, PROFILE_COUNT,
    PROFILE_NAME_MAX_CHARS, PROFILE_NAME_SLOT_BYTES, REPORT_SIZE, RT_DEAD_ZONE_MAX_UM,
    RT_PRO_INITIAL_MAX_UM, RT_PRO_INITIAL_MIN_UM, RT_SENSITIVITY_MAX_UM, RT_SENSITIVITY_MIN_UM,
    RT_SENSITIVITY_WARN_UM, USAGE_ID, USAGE_PAGE, VENDOR_ID,
};
pub use transport::{HidTransport, HidapiTransport, enumerate_devices};
