use serde::{Deserialize, Serialize};

/// USB/HID identity of a discovered Rainy 75 RT vendor interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedDevice {
    pub path: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub interface_number: i32,
    pub usage_page: u16,
    pub usage: u16,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial_number: Option<String>,
    pub release_number: u16,
}

/// Decoded firmware version from `0x800701E8`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareVersion {
    pub major: u8,
    pub minor: u8,
    pub patch: u8,
    pub packed: u32,
    pub display: String,
    pub latest_known_packed: u32,
    pub update_available: bool,
}

/// Single onboard profile slot metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSlot {
    pub index: u8,
    pub name: String,
    pub enabled: bool,
    pub active: bool,
}

/// Onboard profile selection and names (`0x800701F0` + `0x80070268`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileState {
    pub active_index: u8,
    pub config3_enabled: bool,
    pub config4_enabled: bool,
    pub profiles: Vec<ProfileSlot>,
}

/// Per-key Hall-effect trigger mode (`key_property`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "raw", rename_all = "camelCase")]
pub enum KeyMode {
    Normal,
    RapidTrigger,
    RapidTriggerPro,
    Unknown(u8),
}

impl KeyMode {
    pub fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::Normal,
            1 => Self::RapidTrigger,
            2 => Self::RapidTriggerPro,
            other => Self::Unknown(other),
        }
    }

    pub fn to_raw(self) -> Option<u8> {
        match self {
            Self::Normal => Some(0),
            Self::RapidTrigger => Some(1),
            Self::RapidTriggerPro => Some(2),
            Self::Unknown(_) => None,
        }
    }
}

/// Per-key advanced bind mode (`key_bind_mode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "raw", rename_all = "camelCase")]
pub enum BindMode {
    Normal,
    Combo,
    Dks,
    Unknown(u8),
}

impl BindMode {
    pub fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::Normal,
            1 => Self::Combo,
            2 => Self::Dks,
            other => Self::Unknown(other),
        }
    }

    pub fn to_raw(self) -> Option<u8> {
        match self {
            Self::Normal => Some(0),
            Self::Combo => Some(1),
            Self::Dks => Some(2),
            Self::Unknown(_) => None,
        }
    }
}

/// One of the four fixed magnetic switch types supported by Rainy 75 RT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "raw", rename_all = "camelCase")]
pub enum SwitchType {
    RgbMagneto,
    Magneto,
    CiYuPro,
    TianWangGaming,
    Unknown(u16),
}

impl SwitchType {
    pub fn from_raw(raw: u16) -> Self {
        match raw {
            0 => Self::RgbMagneto,
            1 => Self::Magneto,
            2 => Self::CiYuPro,
            3 => Self::TianWangGaming,
            other => Self::Unknown(other),
        }
    }

    pub fn to_raw(self) -> Option<u16> {
        match self {
            Self::RgbMagneto => Some(0),
            Self::Magneto => Some(1),
            Self::CiYuPro => Some(2),
            Self::TianWangGaming => Some(3),
            Self::Unknown(_) => None,
        }
    }

    /// Returns the documented total switch travel in micrometers when known.
    pub fn travel_um(self) -> Option<u16> {
        match self {
            Self::RgbMagneto | Self::Magneto => Some(3375),
            Self::CiYuPro => Some(3355),
            Self::TianWangGaming => Some(3344),
            Self::Unknown(_) => None,
        }
    }

    /// Returns a human-readable English name for the switch profile.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::RgbMagneto => "RGB Magneto (TTC KOM RGB)",
            Self::Magneto => "Magneto (TTC KOM)",
            Self::CiYuPro => "CiYu Pro",
            Self::TianWangGaming => "TianWang Gaming",
            Self::Unknown(_) => "Unknown Switch",
        }
    }
}

/// Decoded mapping and advanced-mode metadata for a single physical key (`0..81`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyEntry {
    pub index: u8,
    pub main_code: i16,
    pub main_label: String,
    pub fn_code: i16,
    pub fn_label: String,
    pub fn_fixed: bool,
    pub socd_override_code: i16,
    pub socd_override_label: String,
    pub bind_mode: BindMode,
}

/// All keymap layers and SOCD/bind metadata for the 81 physical keys.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeymapConfig {
    pub keys: Vec<KeyEntry>,
}

/// Per-key Hall-effect performance parameters (all distances in micrometers).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceConfig {
    pub modes: Vec<KeyMode>,
    pub normal_press_um: Vec<u16>,
    pub normal_return_um: Vec<u16>,
    pub rt_press_um: Vec<u16>,
    pub rt_return_um: Vec<u16>,
    pub top_dead_zone_um: Vec<u16>,
    pub bottom_dead_zone_um: Vec<u16>,
    pub rt_pro_initial_press_um: Vec<u16>,
}

/// Per-LED lighting mode (`0` dynamic, `1` static).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "raw", rename_all = "camelCase")]
pub enum LedMode {
    Dynamic,
    Static,
    Unknown(u8),
}

impl LedMode {
    pub fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::Dynamic,
            1 => Self::Static,
            other => Self::Unknown(other),
        }
    }
}

/// 8-bit RGB color triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Per-key lighting state mapped onto logical key indices `0..81`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyRgb {
    pub key_index: u8,
    pub mode: LedMode,
    pub color: RgbColor,
}

/// Decoded dynamic lighting effect selector (`raw = 4 * option + 1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DynamicEffect {
    pub raw_byte: u8,
    pub option_id: Option<u8>,
    pub name: String,
}

impl DynamicEffect {
    pub fn from_raw_byte(raw: u8) -> Self {
        if raw >= 1 && (raw - 1) % 4 == 0 {
            let option_id = (raw - 1) / 4;
            let name = dynamic_effect_name(option_id)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("Preset #{option_id}"));
            Self {
                raw_byte: raw,
                option_id: Some(option_id),
                name,
            }
        } else {
            Self {
                raw_byte: raw,
                option_id: None,
                name: format!("Raw(0x{raw:02X})"),
            }
        }
    }
}

fn dynamic_effect_name(option_id: u8) -> Option<&'static str> {
    match option_id {
        1 => Some("Ice Blue Solid"),
        3 => Some("Rainbow Horizontal"),
        5 => Some("Ice Blue Breathing"),
        12 => Some("Tri-Color Breathing"),
        13 => Some("RGB Horizontal Wave"),
        14 => Some("RGB Vertical Wave"),
        16 => Some("RGB Center Converge"),
        18 => Some("RGB Center Rotate"),
        21 => Some("RGB Marquee"),
        23 => Some("Rainbow Breathing"),
        24 => Some("Starlight"),
        25 => Some("Starry Sky"),
        29 => Some("Sparkling Ripple"),
        30 => Some("Piano RGB"),
        32 => Some("Single Color Blossom"),
        33 => Some("RGB Blossom"),
        35 => Some("Ice Blue Reactive"),
        39 => Some("Reactive Cross"),
        43 => Some("Reactive Global RGB"),
        50 => Some("Single Color Twinkle"),
        _ => None,
    }
}

/// Global and per-key RGB backlight configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightingConfig {
    pub enabled: bool,
    pub caps_indicator: bool,
    pub unknown_public_byte_2: u8,
    pub fn_indicator: bool,
    pub sleep_timeout_secs: u32,
    pub win_lock_indicator: bool,
    pub tactile_light: bool,
    pub effect: DynamicEffect,
    pub hue: u8,
    pub saturation: u8,
    pub brightness: u8,
    pub speed: u8,
    pub per_key: Vec<KeyRgb>,
}

/// Calibration flags and per-key ADC top/bottom bounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationConfig {
    pub auto_calibration_enabled: bool,
    pub top_adc: Vec<u16>,
    pub bottom_adc: Vec<u16>,
}

/// Magnetic sensor ADC polarity detected on the first calibration frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CalibrationDirection {
    /// Resting ADC above 32768, pressing raises ADC toward `bot_value`.
    RisingOnPress,
    /// Resting ADC at or below 32768, pressing lowers ADC toward `bot_value`.
    FallingOnPress,
}

/// Per-key live tracking state during a manual `0xFE` calibration session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationKeyProgress {
    pub key_index: u8,
    pub direction: CalibrationDirection,
    pub current_adc: u16,
    pub min_adc: u16,
    pub max_adc: u16,
    pub span: u16,
    pub calibrated: bool,
}

/// Live manual calibration progress snapshot emitted to the UI and CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationSessionSnapshot {
    pub active: bool,
    pub frames_received: u64,
    pub calibrated_count: usize,
    pub can_finish: bool,
    pub keys: Vec<CalibrationKeyProgress>,
}

/// Outcome returned after finishing manual calibration and writing verified ADC bounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationApplyResult {
    pub calibration: CalibrationConfig,
    pub previous_calibration: CalibrationConfig,
    pub updated_keys: Vec<u8>,
    pub saved_to_flash: bool,
}

/// Static descriptor for one of the four fixed Rainy 75 RT magnetic switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitchPresetInfo {
    pub raw_id: u16,
    pub switch_type: SwitchType,
    pub name: &'static str,
    pub travel_um: u16,
    pub color: RgbColor,
}

/// Decoded `0xFD` live telemetry frame (1001-byte raw+height or 979-byte averaged raw).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryFrame {
    pub raw_adc: Vec<u16>,
    pub heights_um: Vec<u16>,
    #[serde(default)]
    pub averaged: bool,
}

/// Firmware edition detected by the `0x74` firmware status query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirmwareEdition {
    Standard,
    NetBar,
    Unknown,
}

/// Combined firmware version and `0x74` edition status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareStatusInfo {
    pub current: FirmwareVersion,
    pub edition: FirmwareEdition,
    pub recommended_file: String,
    pub update_available: bool,
}

/// Combined device identity and firmware version returned after connecting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSummary {
    pub device: DetectedDevice,
    pub firmware: FirmwareVersion,
    pub hardware_serial: Option<String>,
    pub active_profile_index: u8,
    pub active_profile_name: String,
}

/// Remappable keyboard layer on Rainy 75 RT (`0` main, `1` Fn).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeyLayer {
    Main,
    Fn,
}

/// Static descriptor for one of the 20 built-in dynamic RGB presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DynamicEffectPreset {
    pub option_id: u8,
    pub raw_byte: u8,
    pub name: &'static str,
}

/// Partial update applied to global RGB lighting settings in RAM.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightingGlobalUpdate {
    pub enabled: Option<bool>,
    pub effect_option_id: Option<u8>,
    pub hue: Option<u8>,
    pub saturation: Option<u8>,
    pub brightness: Option<u8>,
    pub speed: Option<u8>,
    pub caps_indicator: Option<bool>,
    pub fn_indicator: Option<bool>,
    pub win_lock_indicator: Option<bool>,
    pub tactile_light: Option<bool>,
    pub sleep_timeout_secs: Option<u32>,
}

/// Per-key lighting mutation applied to selected logical key indices (`0..81`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerKeyLightingUpdate {
    pub key_index: u8,
    pub mode: LedMode,
    pub color: RgbColor,
}

/// Partial Hall-effect performance update applied to one or more key indices.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceUpdate {
    pub key_indices: Vec<u8>,
    pub mode: Option<KeyMode>,
    pub normal_press_um: Option<u16>,
    pub normal_return_um: Option<u16>,
    #[serde(default)]
    pub allow_equal_normal: bool,
    pub rt_press_um: Option<u16>,
    pub rt_return_um: Option<u16>,
    pub top_dead_zone_um: Option<u16>,
    pub bottom_dead_zone_um: Option<u16>,
    pub rt_pro_initial_press_um: Option<u16>,
}

/// Built-in opposing-key SOCD quick-setup pair for Rainy 75 RT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SocdQuickPair {
    Ad,
    Ws,
}

/// Trigger band mode for one of the four travel zones in a DKS action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DksTriggerMode {
    Off,
    Long,
    Short,
}

impl DksTriggerMode {
    pub fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Off),
            1 => Some(Self::Long),
            2 => Some(Self::Short),
            _ => None,
        }
    }

    pub fn to_raw(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Long => 1,
            Self::Short => 2,
        }
    }
}

/// Decoded action entry read from a 48-byte DKS slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DksAction {
    pub keycode: i16,
    pub label: String,
    pub bands: [DksTriggerMode; 4],
}

/// Action entry supplied when configuring a DKS slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DksActionInput {
    pub keycode: i16,
    pub bands: [DksTriggerMode; 4],
}

/// Configuration for a Combo (group key, mode 1) binding on one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComboKeyConfig {
    pub keycodes: [i16; 4],
    pub trigger_original: bool,
}

/// Configuration for a Dynamic Keystroke (DKS, mode 2) binding on one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DksKeyConfig {
    pub actions: [DksActionInput; 4],
    pub top_travel_um: u16,
    pub bottom_travel_um: u16,
    pub single_press_time: u16,
    pub delay_time: u16,
    pub random_delay_time: u16,
    pub trigger_original: bool,
}

/// Decoded 48-byte advanced key binding slot (`0x80080D00 + 48 * key_index`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedKeySlot {
    pub key_index: u8,
    pub bind_mode: BindMode,
    pub trigger_original: bool,
    pub combo_keycodes: [i16; 4],
    pub combo_labels: [String; 4],
    pub dks_actions: [DksAction; 4],
    pub top_travel_um: u16,
    pub bottom_travel_um: u16,
    pub single_press_time: u16,
    pub delay_time: u16,
    pub random_delay_time: u16,
}

/// Clean-room starter game preset metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamePresetInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub supports_socd_ad: bool,
}

/// Full configuration snapshot read from the connected Rainy 75 RT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub firmware: FirmwareVersion,
    pub profiles: ProfileState,
    pub keymap: KeymapConfig,
    pub performance: PerformanceConfig,
    pub switches: Vec<SwitchType>,
    pub lighting: LightingConfig,
    pub calibration: CalibrationConfig,
}
