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
pub const OPCODE_CONFIG_CHANGE: u8 = 0xC0;
pub const OPCODE_TELEMETRY: u8 = 0xFD;

pub const READ_REQUEST_LEN: usize = 11;
pub const SHORT_ACK_LEN: usize = 5;
pub const TELEMETRY_1001_LEN: usize = 1001;
/// Largest payload that fits inside one 1024-byte read or write frame (1024 - 13).
pub const MAX_READ_PAYLOAD: usize = REPORT_SIZE - 13;
pub const MAX_WRITE_PAYLOAD: usize = REPORT_SIZE - 13;

pub const KEY_COUNT: usize = 81;
pub const LED_COUNT: usize = 85;
pub const PROFILE_COUNT: usize = 4;
/// Keycode value representing an empty or cleared binding slot.
pub const KEYCODE_EMPTY: i16 = 1000;
/// Maximum RGB backlight brightness accepted by the Rainy 75 RT configurator.
pub const BRIGHTNESS_MAX: u8 = 40;
/// Brightness above this threshold may cause USB power instability on weak ports.
pub const BRIGHTNESS_WARN_THRESHOLD: u8 = 10;
/// Latest known official Rainy 75 RT firmware (`v0.0.47`).
pub const LATEST_KNOWN_FIRMWARE: u32 = 47;
