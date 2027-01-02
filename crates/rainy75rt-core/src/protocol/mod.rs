pub mod crc;
pub mod frame;
pub mod memory;

/// USB vendor ID for WOB Lab Hall-effect keyboards.
pub const VENDOR_ID: u16 = 0x36B0;
/// USB product ID for the WOBKEY Rainy 75 RT.
pub const PRODUCT_ID: u16 = 0x352F;
/// HID vendor usage page for the configuration interface.
pub const USAGE_PAGE: u16 = 0xFF60;
/// HID vendor usage ID for the configuration interface.
pub const USAGE_ID: u16 = 0x0061;
/// USB interface number carrying the vendor HID collection.
pub const VENDOR_INTERFACE_NUMBER: i32 = 2;

/// Unnumbered HID report ID used by the Rainy 75 RT vendor interface.
pub const REPORT_ID: u8 = 0x00;
/// Logical HID input and output report payload size in bytes.
pub const REPORT_SIZE: usize = 1024;
/// Output buffer size passed to `hidapi` (1-byte Report ID + 1024-byte payload).
pub const HID_WRITE_SIZE: usize = REPORT_SIZE + 1;

pub const FRAME_START: u8 = 0xBE;
pub const FRAME_END: u8 = 0xED;

pub const OPCODE_HEARTBEAT: u8 = 0x00;
pub const OPCODE_READ_ALT: u8 = 0x01;
pub const OPCODE_SAVE: u8 = 0x02;
pub const OPCODE_WRITE: u8 = 0x03;
pub const OPCODE_READ: u8 = 0x04;
pub const OPCODE_SERIAL: u8 = 0x1D;
pub const OPCODE_FW_STATUS: u8 = 0x74;
pub const OPCODE_CONFIG_CHANGE: u8 = 0xC0;
pub const OPCODE_ENTER_DFU: u8 = 0xFC;
pub const OPCODE_TELEMETRY: u8 = 0xFD;
pub const OPCODE_CALIBRATION: u8 = 0xFE;
pub const OPCODE_REBOOT: u8 = 0xFF;

pub const READ_REQUEST_LEN: usize = 11;
pub const SHORT_ACK_LEN: usize = 5;
pub const CONFIG_SWITCH_FRAME_LEN: usize = 6;
pub const CALIBRATION_CMD_LEN: usize = 6;
pub const SERIAL_FRAME_LEN: usize = 21;
pub const SERIAL_BYTES_LEN: usize = 16;
pub const TELEMETRY_979_LEN: usize = 979;
pub const TELEMETRY_1001_LEN: usize = 1001;
/// Midpoint ADC threshold separating rising-on-press (`> 32768`) and falling-on-press (`<= 32768`).
pub const CALIBRATION_DIRECTION_MIDPOINT: u16 = 32_768;
/// Raw ADC travel delta above which a key's resting endpoint locks against release rebound.
pub const CALIBRATION_LOCK_DELTA: u16 = 3_000;
/// Minimum raw ADC span required to accept a key as calibrated (`> 7000`).
pub const CALIBRATION_PASS_DELTA: u16 = 7_000;
/// Maximum number of distinct magnetic switch types supported simultaneously.
pub const MAX_DISTINCT_SWITCH_TYPES: usize = 4;
/// Largest payload that fits inside one 1024-byte read or write frame (1024 - 13).
pub const MAX_READ_PAYLOAD: usize = REPORT_SIZE - 13;
pub const MAX_WRITE_PAYLOAD: usize = REPORT_SIZE - 13;

pub const KEY_COUNT: usize = 81;
pub const LED_COUNT: usize = 85;
pub const PROFILE_COUNT: usize = 4;
/// Maximum display character count allowed for onboard profile names.
pub const PROFILE_NAME_MAX_CHARS: usize = 10;
/// Fixed UTF-8 zero-padded slot size in bytes for each profile name.
pub const PROFILE_NAME_SLOT_BYTES: usize = 64;
/// Keycode value representing an empty or cleared binding slot.
pub const KEYCODE_EMPTY: i16 = 1000;
/// Maximum RGB backlight brightness accepted by the Rainy 75 RT configurator.
pub const BRIGHTNESS_MAX: u8 = 40;
/// Brightness above this threshold may cause USB power instability on weak ports.
pub const BRIGHTNESS_WARN_THRESHOLD: u8 = 10;
/// Latest known official Rainy 75 RT firmware (`v0.0.47`).
pub const LATEST_KNOWN_FIRMWARE: u32 = 47;
/// Official standard retail UF2 filename for Rainy 75 RT (`0x352F`).
pub const LATEST_STANDARD_FIRMWARE_FILE: &str = "0.0.47.uf2";
/// Official NetBar edition UF2 filename for Rainy 75 RT (`0x352F`).
pub const LATEST_NETBAR_FIRMWARE_FILE: &str = "0.0.53-netbar.uf2";

/// Minimum Normal-mode actuation and release travel in micrometers (`0.10 mm`).
pub const NORMAL_TRAVEL_MIN_UM: u16 = 100;
/// Maximum Normal-mode actuation and release travel in micrometers (`3.30 mm`).
pub const NORMAL_TRAVEL_MAX_UM: u16 = 3300;
/// Default minimum separation between Normal press and release points (`0.10 mm`).
pub const NORMAL_MIN_GAP_UM: u16 = 100;
/// Press distance below which Normal equal-point mode is forced (`0.15 mm`).
pub const NORMAL_FORCE_EQUAL_THRESHOLD_UM: u16 = 150;
/// Minimum Rapid Trigger sensitivity in micrometers (`0.01 mm`).
pub const RT_SENSITIVITY_MIN_UM: u16 = 10;
/// Threshold at or below which Rapid Trigger sensitivity warns of instability (`0.10 mm`).
pub const RT_SENSITIVITY_WARN_UM: u16 = 100;
/// Maximum Rapid Trigger sensitivity in micrometers (`1.00 mm`).
pub const RT_SENSITIVITY_MAX_UM: u16 = 1000;
/// Maximum Rapid Trigger top or bottom dead zone in micrometers (`1.00 mm`).
pub const RT_DEAD_ZONE_MAX_UM: u16 = 1000;
/// Minimum RT-Pro initial trigger distance in micrometers (`0.10 mm`).
pub const RT_PRO_INITIAL_MIN_UM: u16 = 100;
/// Maximum RT-Pro initial trigger distance in micrometers (`3.30 mm`).
pub const RT_PRO_INITIAL_MAX_UM: u16 = 3300;

/// Number of action slots per DKS or Combo binding.
pub const ADVANCED_ACTION_COUNT: usize = 4;
/// Number of trigger bands per DKS action.
pub const DKS_BAND_COUNT: usize = 4;
/// Minimum DKS top trigger travel in micrometers (`0.10 mm`).
pub const DKS_TOP_MIN_UM: u16 = 100;
/// Maximum DKS top trigger travel in micrometers (`3.20 mm`).
pub const DKS_TOP_MAX_UM: u16 = 3200;
/// Maximum DKS bottom trigger travel in micrometers (`3.30 mm`).
pub const DKS_BOTTOM_MAX_UM: u16 = 3300;
/// Minimum DKS single-press timing unit (`1..=50`, stored multiplied by 8).
pub const DKS_SINGLE_TIME_MIN: u16 = 1;
/// Maximum DKS single-press timing unit (`1..=50`, stored multiplied by 8).
pub const DKS_SINGLE_TIME_MAX: u16 = 50;
/// Maximum DKS delay or random-delay timing unit (`0..=10`, stored multiplied by 8).
pub const DKS_DELAY_TIME_MAX: u16 = 10;
/// Wire multiplier for DKS timing fields inside a 48-byte slot.
pub const DKS_TIME_TICK_MULTIPLIER: u16 = 8;

/// Physical key indices used by Rainy 75 RT SOCD quick setup (`A`, `D`, `W`, `S`).
pub const SOCD_INDEX_A: u8 = 46;
pub const SOCD_INDEX_D: u8 = 48;
pub const SOCD_INDEX_W: u8 = 32;
pub const SOCD_INDEX_S: u8 = 47;

/// HID usage keycodes for `A`, `D`, `S`, and `W`.
pub const KEYCODE_A: i16 = 4;
pub const KEYCODE_D: i16 = 7;
pub const KEYCODE_S: i16 = 22;
pub const KEYCODE_W: i16 = 26;
