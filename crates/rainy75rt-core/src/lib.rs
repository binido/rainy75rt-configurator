pub mod backup;
pub mod client;
pub mod error;
pub mod keycodes;
pub mod model;
pub mod protocol;
pub mod transport;

#[cfg(test)]
mod tests;

pub use backup::{BACKUP_SCHEMA_VERSION, BackupRegions, BackupRestoreScope, ConfigBackup};
pub use client::{ClientConfig, Rainy75RtClient};
pub use error::{Error, TransportError};
pub use keycodes::{KeycodeCategory, KeycodeInfo, is_supported_keycode, supported_keycodes};
pub use model::{
    BindMode, CalibrationConfig, DetectedDevice, DeviceSnapshot, DeviceSummary, DynamicEffect,
    DynamicEffectPreset, FirmwareVersion, KeyEntry, KeyLayer, KeyMode, KeyRgb, KeymapConfig,
    LedMode, LightingConfig, LightingGlobalUpdate, PerKeyLightingUpdate, PerformanceConfig,
    ProfileSlot, ProfileState, RgbColor, SwitchType, TelemetryFrame,
};
pub use protocol::memory::{
    ALLOWED_SLEEP_TIMEOUTS_SECS, FN_FIXED_KEY_INDICES, dynamic_effect_presets,
};
pub use protocol::{
    BRIGHTNESS_MAX, BRIGHTNESS_WARN_THRESHOLD, KEY_COUNT, KEYCODE_EMPTY, LATEST_KNOWN_FIRMWARE,
    LED_COUNT, PRODUCT_ID, PROFILE_COUNT, REPORT_SIZE, USAGE_ID, USAGE_PAGE, VENDOR_ID,
};
pub use transport::{HidTransport, HidapiTransport, enumerate_devices};
