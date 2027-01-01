use serde::{Deserialize, Serialize};

use crate::protocol::KEYCODE_EMPTY;

/// Picker category for keycodes supported by the Rainy 75 RT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeycodeCategory {
    Basic,
    Extended,
    System,
    Keyboard,
    RtOther,
}

/// Static keycode metadata exposed to CLI and UI pickers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeycodeInfo {
    pub code: i16,
    pub label: &'static str,
    pub category: KeycodeCategory,
}

/// Complete catalog of keycodes exposed for Rainy 75 RT (excludes absent macro/board-LED codes).
const SUPPORTED_KEYCODES: &[KeycodeInfo] = &[
    // Basic modifiers
    KeycodeInfo {
        code: -8,
        label: "LCtrl",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: -7,
        label: "LShift",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: -6,
        label: "LAlt",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: -5,
        label: "LWin",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: -4,
        label: "RCtrl",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: -3,
        label: "RShift",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: -2,
        label: "RAlt",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: -1,
        label: "RWin",
        category: KeycodeCategory::Basic,
    },
    // Letters A-Z
    KeycodeInfo {
        code: 4,
        label: "A",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 5,
        label: "B",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 6,
        label: "C",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 7,
        label: "D",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 8,
        label: "E",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 9,
        label: "F",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 10,
        label: "G",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 11,
        label: "H",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 12,
        label: "I",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 13,
        label: "J",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 14,
        label: "K",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 15,
        label: "L",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 16,
        label: "M",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 17,
        label: "N",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 18,
        label: "O",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 19,
        label: "P",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 20,
        label: "Q",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 21,
        label: "R",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 22,
        label: "S",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 23,
        label: "T",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 24,
        label: "U",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 25,
        label: "V",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 26,
        label: "W",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 27,
        label: "X",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 28,
        label: "Y",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 29,
        label: "Z",
        category: KeycodeCategory::Basic,
    },
    // Digits 1-0
    KeycodeInfo {
        code: 30,
        label: "1",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 31,
        label: "2",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 32,
        label: "3",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 33,
        label: "4",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 34,
        label: "5",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 35,
        label: "6",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 36,
        label: "7",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 37,
        label: "8",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 38,
        label: "9",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 39,
        label: "0",
        category: KeycodeCategory::Basic,
    },
    // Core control and punctuation
    KeycodeInfo {
        code: 40,
        label: "Enter",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 41,
        label: "Esc",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 42,
        label: "Backspace",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 43,
        label: "Tab",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 44,
        label: "Space",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 45,
        label: "-",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 46,
        label: "=",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 47,
        label: "[",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 48,
        label: "]",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 49,
        label: "\\",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 51,
        label: ";",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 52,
        label: "'",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 53,
        label: "`",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 54,
        label: ",",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 55,
        label: ".",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 56,
        label: "/",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 57,
        label: "CapsLock",
        category: KeycodeCategory::Basic,
    },
    // Function row F1-F12
    KeycodeInfo {
        code: 58,
        label: "F1",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 59,
        label: "F2",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 60,
        label: "F3",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 61,
        label: "F4",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 62,
        label: "F5",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 63,
        label: "F6",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 64,
        label: "F7",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 65,
        label: "F8",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 66,
        label: "F9",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 67,
        label: "F10",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 68,
        label: "F11",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 69,
        label: "F12",
        category: KeycodeCategory::Basic,
    },
    // Navigation and arrows
    KeycodeInfo {
        code: 70,
        label: "PrtSc",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 71,
        label: "ScrollLock",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 72,
        label: "Pause",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 73,
        label: "Insert",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 74,
        label: "Home",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 75,
        label: "PgUp",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 76,
        label: "Del",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 77,
        label: "End",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 78,
        label: "PgDn",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 79,
        label: "Right",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 80,
        label: "Left",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 81,
        label: "Down",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 82,
        label: "Up",
        category: KeycodeCategory::Basic,
    },
    // Numpad and menu
    KeycodeInfo {
        code: 83,
        label: "NumLock",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 84,
        label: "Num/",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 85,
        label: "Num*",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 86,
        label: "Num-",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 87,
        label: "Num+",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 88,
        label: "NumEnter",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 89,
        label: "Num1",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 90,
        label: "Num2",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 91,
        label: "Num3",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 92,
        label: "Num4",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 93,
        label: "Num5",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 94,
        label: "Num6",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 95,
        label: "Num7",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 96,
        label: "Num8",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 97,
        label: "Num9",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 98,
        label: "Num0",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 99,
        label: "Num.",
        category: KeycodeCategory::Basic,
    },
    KeycodeInfo {
        code: 118,
        label: "Menu",
        category: KeycodeCategory::Basic,
    },
    // Extended F13-F24 and mouse buttons
    KeycodeInfo {
        code: 104,
        label: "F13",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 105,
        label: "F14",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 106,
        label: "F15",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 107,
        label: "F16",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 108,
        label: "F17",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 109,
        label: "F18",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 110,
        label: "F19",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 111,
        label: "F20",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 112,
        label: "F21",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 113,
        label: "F22",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 114,
        label: "F23",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 115,
        label: "F24",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 251,
        label: "MouseL",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 252,
        label: "MouseR",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 253,
        label: "MouseM",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 254,
        label: "Mouse4",
        category: KeycodeCategory::Extended,
    },
    KeycodeInfo {
        code: 255,
        label: "Mouse5",
        category: KeycodeCategory::Extended,
    },
    // System and media
    KeycodeInfo {
        code: 201,
        label: "Vol+",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 202,
        label: "Vol-",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 203,
        label: "Mute",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 204,
        label: "Play/Pause",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 205,
        label: "Stop",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 206,
        label: "Prev",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 207,
        label: "Next",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 208,
        label: "Calculator",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 209,
        label: "Mail",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 210,
        label: "Explorer",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 211,
        label: "Search",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 212,
        label: "BrowserHome",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 213,
        label: "BrowserBack",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 214,
        label: "BrowserStop",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 215,
        label: "BrowserForward",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 216,
        label: "BrowserRefresh",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 217,
        label: "Bookmarks",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 218,
        label: "ControlPanel",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 219,
        label: "MediaPlayer",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 220,
        label: "Bright+",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 221,
        label: "Bright-",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 222,
        label: "MacLaunchpad",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 223,
        label: "MacMissionCtrl",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 224,
        label: "MacAssistant",
        category: KeycodeCategory::System,
    },
    KeycodeInfo {
        code: 225,
        label: "VkPeriod",
        category: KeycodeCategory::System,
    },
    // Keyboard functions
    KeycodeInfo {
        code: 305,
        label: "InitSet",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 306,
        label: "~Esc",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 307,
        label: "Profile1",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 308,
        label: "Profile2",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 309,
        label: "Profile3",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 310,
        label: "Profile4",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 311,
        label: "Light+",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 312,
        label: "Light-",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 313,
        label: "NextLight",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 314,
        label: "PrevLight",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 315,
        label: "LightToggle",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 316,
        label: "WinLock",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 317,
        label: "LightSpeed+",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 318,
        label: "LightSpeed-",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 319,
        label: "5sReset",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 320,
        label: "SwapWasdArrows",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 321,
        label: "WebShortcut",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: 401,
        label: "Fn",
        category: KeycodeCategory::Keyboard,
    },
    KeycodeInfo {
        code: KEYCODE_EMPTY,
        label: "Empty",
        category: KeycodeCategory::Keyboard,
    },
    // RT-specific system functions
    KeycodeInfo {
        code: 301,
        label: "Bootloader",
        category: KeycodeCategory::RtOther,
    },
    KeycodeInfo {
        code: 302,
        label: "Reboot",
        category: KeycodeCategory::RtOther,
    },
    KeycodeInfo {
        code: 303,
        label: "DisableEx",
        category: KeycodeCategory::RtOther,
    },
    KeycodeInfo {
        code: 304,
        label: "EnableEx",
        category: KeycodeCategory::RtOther,
    },
];

/// Returns all Rainy 75 RT supported keycodes in UI picker order.
pub fn supported_keycodes() -> &'static [KeycodeInfo] {
    SUPPORTED_KEYCODES
}

/// Checks whether `code` is in the validated Rainy 75 RT keycode catalog.
pub fn is_supported_keycode(code: i16) -> bool {
    SUPPORTED_KEYCODES.iter().any(|entry| entry.code == code)
}

/// Clean-room display label for a Rainy 75 RT 16-bit keycode.
pub fn keycode_label(code: i16) -> String {
    if let Some(entry) = SUPPORTED_KEYCODES.iter().find(|entry| entry.code == code) {
        return entry.label.to_owned();
    }
    format!("Key({code})")
}
