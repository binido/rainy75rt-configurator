pub mod client;
pub mod error;
pub mod keycodes;
pub mod model;
pub mod protocol;
pub mod transport;

#[cfg(test)]
mod tests;

pub use client::{ClientConfig, Rainy75RtClient};
pub use error::{Error, TransportError};
pub use model::{
    BindMode, CalibrationConfig, DetectedDevice, DeviceSnapshot, DeviceSummary, DynamicEffect,
    FirmwareVersion, KeyEntry, KeyMode, KeyRgb, KeymapConfig, LedMode, LightingConfig,
    PerformanceConfig, ProfileSlot, ProfileState, RgbColor, SwitchType, TelemetryFrame,
};
pub use protocol::{
    KEY_COUNT, LATEST_KNOWN_FIRMWARE, LED_COUNT, PRODUCT_ID, PROFILE_COUNT, REPORT_SIZE, USAGE_ID,
    USAGE_PAGE, VENDOR_ID,
};
pub use transport::{HidTransport, HidapiTransport, enumerate_devices};
