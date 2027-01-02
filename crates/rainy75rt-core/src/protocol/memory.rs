use std::collections::BTreeSet;

use crate::error::Error;
use crate::keycodes::{is_supported_keycode, keycode_label};
use crate::model::{
    AdvancedKeySlot, BindMode, CalibrationConfig, ComboKeyConfig, DksAction, DksKeyConfig,
    DksTriggerMode, DynamicEffect, DynamicEffectPreset, FirmwareVersion, GamePresetInfo, KeyEntry,
    KeyLayer, KeyMode, KeyRgb, KeymapConfig, LedMode, LightingConfig, PerformanceConfig,
    ProfileSlot, ProfileState, RgbColor, SwitchPresetInfo, SwitchType,
};
use crate::protocol::{
    ADVANCED_ACTION_COUNT, BRIGHTNESS_MAX, DKS_BAND_COUNT, DKS_BOTTOM_MAX_UM, DKS_DELAY_TIME_MAX,
    DKS_SINGLE_TIME_MAX, DKS_SINGLE_TIME_MIN, DKS_TIME_TICK_MULTIPLIER, DKS_TOP_MAX_UM,
    DKS_TOP_MIN_UM, KEY_COUNT, KEYCODE_A, KEYCODE_D, KEYCODE_EMPTY, LATEST_KNOWN_FIRMWARE,
    LED_COUNT, MAX_DISTINCT_SWITCH_TYPES, NORMAL_FORCE_EQUAL_THRESHOLD_UM, NORMAL_MIN_GAP_UM,
    NORMAL_TRAVEL_MAX_UM, NORMAL_TRAVEL_MIN_UM, PROFILE_COUNT, PROFILE_NAME_MAX_CHARS,
    PROFILE_NAME_SLOT_BYTES, RT_DEAD_ZONE_MAX_UM, RT_PRO_INITIAL_MAX_UM, RT_PRO_INITIAL_MIN_UM,
    RT_SENSITIVITY_MAX_UM, RT_SENSITIVITY_MIN_UM, SOCD_INDEX_A, SOCD_INDEX_D,
};

/// Descriptor for a confirmed memory region on Rainy 75 RT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryRegion {
    pub name: &'static str,
    pub address: u32,
    pub length: u16,
}

pub const REGION_TOP_VALUE: MemoryRegion = MemoryRegion {
    name: "top_value",
    address: 0x8007_0000,
    length: 162,
};
pub const REGION_BOT_VALUE: MemoryRegion = MemoryRegion {
    name: "bot_value",
    address: 0x8007_00A2,
    length: 162,
};
pub const REGION_KEY_BODY: MemoryRegion = MemoryRegion {
    name: "key_body",
    address: 0x8007_0144,
    length: 162,
};
pub const REGION_FIRMWARE_VERSION: MemoryRegion = MemoryRegion {
    name: "firmwareVersion",
    address: 0x8007_01E8,
    length: 4,
};
pub const REGION_CURRENT_CONFIG: MemoryRegion = MemoryRegion {
    name: "currentConfig",
    address: 0x8007_01F0,
    length: 12,
};
pub const REGION_KEY_CONFIG_NAME: MemoryRegion = MemoryRegion {
    name: "key_configName",
    address: 0x8007_0268,
    length: 256,
};
pub const REGION_KEY_MAP: MemoryRegion = MemoryRegion {
    name: "key_map",
    address: 0x8008_0144,
    length: 162,
};
pub const REGION_KEY_MAP_FN: MemoryRegion = MemoryRegion {
    name: "key_map_fn",
    address: 0x8008_01E6,
    length: 162,
};
pub const REGION_KEY_PRESS: MemoryRegion = MemoryRegion {
    name: "key_press",
    address: 0x8008_0288,
    length: 162,
};
pub const REGION_KEY_RETURN: MemoryRegion = MemoryRegion {
    name: "key_return",
    address: 0x8008_032A,
    length: 162,
};
pub const REGION_KEY_TOP_DEAD: MemoryRegion = MemoryRegion {
    name: "key_topDead",
    address: 0x8008_03CC,
    length: 162,
};
pub const REGION_KEY_BOTTOM_DEAD: MemoryRegion = MemoryRegion {
    name: "key_bottomDead",
    address: 0x8008_046E,
    length: 162,
};
pub const REGION_KEY_NORMAL_PRESS: MemoryRegion = MemoryRegion {
    name: "key_normalPress",
    address: 0x8008_0510,
    length: 162,
};
pub const REGION_KEY_NORMAL_RETURN: MemoryRegion = MemoryRegion {
    name: "key_normalReturn",
    address: 0x8008_05B2,
    length: 162,
};
pub const REGION_KEY_PROPERTY: MemoryRegion = MemoryRegion {
    name: "key_property",
    address: 0x8008_0654,
    length: 81,
};
pub const REGION_KEY_PRESS_PRO: MemoryRegion = MemoryRegion {
    name: "key_press_pro",
    address: 0x8008_0798,
    length: 162,
};
pub const REGION_KEY_MAP_COVER: MemoryRegion = MemoryRegion {
    name: "key_map_cover",
    address: 0x8008_097E,
    length: 162,
};
pub const REGION_KEY_RGB: MemoryRegion = MemoryRegion {
    name: "key_Rgb",
    address: 0x8008_0A20,
    length: 255,
};
pub const REGION_KEY_RGB_MODE: MemoryRegion = MemoryRegion {
    name: "key_RgbMode",
    address: 0x8008_0B1F,
    length: 85,
};
pub const REGION_KEY_DYNAMIC: MemoryRegion = MemoryRegion {
    name: "key_dynamic",
    address: 0x8008_0B78,
    length: 5,
};
pub const REGION_KEY_RGB_PUBLIC: MemoryRegion = MemoryRegion {
    name: "key_Rgb_public",
    address: 0x8008_0B80,
    length: 9,
};
pub const REGION_AUTO_CALIB_ENABLE: MemoryRegion = MemoryRegion {
    name: "auto_calib_enable",
    address: 0x8008_0B89,
    length: 1,
};
pub const REGION_TACTILE_LIGHT: MemoryRegion = MemoryRegion {
    name: "tactile_light",
    address: 0x8008_0B8A,
    length: 1,
};
pub const REGION_KEY_BIND_MODE: MemoryRegion = MemoryRegion {
    name: "key_bind_mode",
    address: 0x8008_1DE0,
    length: 81,
};

// Individual lighting parameter addresses mapped inside key_dynamic and key_Rgb_public.
pub const ADDR_LIGHT_MODE: u32 = 0x8008_0B78;
pub const ADDR_LIGHT_HUE: u32 = 0x8008_0B79;
pub const ADDR_LIGHT_SATURATION: u32 = 0x8008_0B7A;
pub const ADDR_LIGHT_BRIGHTNESS: u32 = 0x8008_0B7B;
pub const ADDR_LIGHT_SPEED: u32 = 0x8008_0B7C;
pub const ADDR_RGB_ENABLE: u32 = 0x8008_0B80;
pub const ADDR_CAPS_ENABLE: u32 = 0x8008_0B81;
pub const ADDR_RGB_FN_ENABLE: u32 = 0x8008_0B83;
pub const ADDR_LIGHT_SLEEP_TIME: u32 = 0x8008_0B84;
pub const ADDR_WIN_LOCK_STATE: u32 = 0x8008_0B88;
pub const ADDR_TACTILE_LIGHT: u32 = 0x8008_0B8A;

// Onboard profile enable flags overlapping currentConfig[4] and currentConfig[8].
pub const ADDR_CONFIG_SWITCH_3: u32 = 0x8007_01F4;
pub const ADDR_CONFIG_SWITCH_4: u32 = 0x8007_01F8;

/// Base address for per-key 48-byte advanced bind slots (combo/DKS).
pub const BIND_KEY_SETTING_BASE: u32 = 0x8008_0D00;
/// Size in bytes of each per-key advanced bind slot.
pub const BIND_KEY_SETTING_SLOT_LEN: u16 = 48;

/// Fixed Fn-layer key indices that cannot be remapped on Rainy 75 RT.
pub const FN_FIXED_KEY_INDICES: [usize; 10] = [0, 13, 28, 43, 62, 71, 73, 78, 79, 80];

/// Valid backlight sleep timeout choices in seconds (`0` disables sleep).
pub const ALLOWED_SLEEP_TIMEOUTS_SECS: [u32; 10] =
    [0, 60, 120, 180, 300, 600, 900, 1200, 1500, 1800];

/// All 20 dynamic lighting presets exposed by Rainy 75 RT (`lightListType = 0`).
pub const DYNAMIC_EFFECT_PRESETS: &[DynamicEffectPreset] = &[
    DynamicEffectPreset {
        option_id: 1,
        raw_byte: 5,
        name: "Ice Blue Solid",
    },
    DynamicEffectPreset {
        option_id: 3,
        raw_byte: 13,
        name: "Rainbow Horizontal",
    },
    DynamicEffectPreset {
        option_id: 5,
        raw_byte: 21,
        name: "Ice Blue Breathing",
    },
    DynamicEffectPreset {
        option_id: 12,
        raw_byte: 49,
        name: "Tri-Color Breathing",
    },
    DynamicEffectPreset {
        option_id: 13,
        raw_byte: 53,
        name: "RGB Horizontal Wave",
    },
    DynamicEffectPreset {
        option_id: 14,
        raw_byte: 57,
        name: "RGB Vertical Wave",
    },
    DynamicEffectPreset {
        option_id: 16,
        raw_byte: 65,
        name: "RGB Center Converge",
    },
    DynamicEffectPreset {
        option_id: 18,
        raw_byte: 73,
        name: "RGB Center Rotate",
    },
    DynamicEffectPreset {
        option_id: 21,
        raw_byte: 85,
        name: "RGB Marquee",
    },
    DynamicEffectPreset {
        option_id: 23,
        raw_byte: 93,
        name: "Rainbow Breathing",
    },
    DynamicEffectPreset {
        option_id: 24,
        raw_byte: 97,
        name: "Starlight",
    },
    DynamicEffectPreset {
        option_id: 25,
        raw_byte: 101,
        name: "Starry Sky",
    },
    DynamicEffectPreset {
        option_id: 29,
        raw_byte: 117,
        name: "Sparkling Ripple",
    },
    DynamicEffectPreset {
        option_id: 30,
        raw_byte: 121,
        name: "Piano RGB",
    },
    DynamicEffectPreset {
        option_id: 32,
        raw_byte: 129,
        name: "Single Color Blossom",
    },
    DynamicEffectPreset {
        option_id: 33,
        raw_byte: 133,
        name: "RGB Blossom",
    },
    DynamicEffectPreset {
        option_id: 35,
        raw_byte: 141,
        name: "Ice Blue Reactive",
    },
    DynamicEffectPreset {
        option_id: 39,
        raw_byte: 157,
        name: "Reactive Cross",
    },
    DynamicEffectPreset {
        option_id: 43,
        raw_byte: 173,
        name: "Reactive Global RGB",
    },
    DynamicEffectPreset {
        option_id: 50,
        raw_byte: 201,
        name: "Single Color Twinkle",
    },
];

/// Representative physical LED index for each of the 81 logical keys.
///
/// The spacebar (key index 75) spans LEDs 75..=79 and reports middle LED 77.
const KEY_TO_PRIMARY_LED: [usize; KEY_COUNT] = [
    14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, // row 0 (serpentine)
    15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, // row 1
    44, 43, 42, 41, 40, 39, 38, 37, 36, 35, 34, 33, 32, 31, 30, // row 2 (serpentine)
    45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, // row 3
    71, 70, 69, 68, 67, 66, 65, 64, 63, 62, 61, 60, 59, // row 4 (serpentine)
    72, 73, 74, 77, 80, // row 5 (LCtrl, LWin, LAlt, Space mid LED, Fn)
    81, 82, 83, 84, // row 5/6 (RCtrl, Left, Down, Right)
];

const SPACEBAR_KEY_INDEX: usize = 75;
const SPACEBAR_LED_INDICES: [usize; 5] = [75, 76, 77, 78, 79];

/// Returns the primary physical LED index for a logical key `0..81`.
pub fn primary_led_for_key(key_index: usize) -> Option<usize> {
    KEY_TO_PRIMARY_LED.get(key_index).copied()
}

/// Returns all supported Rainy 75 RT dynamic lighting presets.
pub fn dynamic_effect_presets() -> &'static [DynamicEffectPreset] {
    DYNAMIC_EFFECT_PRESETS
}

/// Resolves a dynamic effect option ID to its firmware raw byte (`4 * option_id + 1`).
pub fn encode_dynamic_effect_option(option_id: u8) -> Result<u8, Error> {
    DYNAMIC_EFFECT_PRESETS
        .iter()
        .find(|preset| preset.option_id == option_id)
        .map(|preset| preset.raw_byte)
        .ok_or_else(|| {
            Error::InvalidParameter(format!("unsupported lighting effect option {option_id}"))
        })
}

/// Resolves the 64-byte profile name slot address (`0x80070268 + 64 * profile_index`).
pub fn profile_name_address(profile_index: u8) -> Result<u32, Error> {
    if usize::from(profile_index) >= PROFILE_COUNT {
        return Err(Error::InvalidParameter(format!(
            "profile index {profile_index} out of range 0..{PROFILE_COUNT}"
        )));
    }
    Ok(
        REGION_KEY_CONFIG_NAME.address
            + u32::from(profile_index) * (PROFILE_NAME_SLOT_BYTES as u32),
    )
}

/// Resolves the 1-byte profile enable flag address for profiles 3 (`index 2`) and 4 (`index 3`).
pub fn profile_enable_address(profile_index: u8) -> Result<u32, Error> {
    match profile_index {
        2 => Ok(ADDR_CONFIG_SWITCH_3),
        3 => Ok(ADDR_CONFIG_SWITCH_4),
        0 | 1 => Err(Error::InvalidParameter(format!(
            "profile #{} is always enabled and cannot be disabled",
            profile_index + 1
        ))),
        _ => Err(Error::InvalidParameter(format!(
            "profile index {profile_index} out of range 0..{PROFILE_COUNT}"
        ))),
    }
}

/// Validates and encodes a profile name into a 64-byte zero-padded UTF-8 slot.
pub fn encode_profile_name(name: &str) -> Result<[u8; PROFILE_NAME_SLOT_BYTES], Error> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(Error::InvalidParameter(
            "profile name cannot be empty".to_owned(),
        ));
    }
    let char_count = trimmed.chars().count();
    if char_count > PROFILE_NAME_MAX_CHARS {
        return Err(Error::InvalidParameter(format!(
            "profile name exceeds {PROFILE_NAME_MAX_CHARS} characters (got {char_count})"
        )));
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() > PROFILE_NAME_SLOT_BYTES {
        return Err(Error::InvalidParameter(format!(
            "profile name UTF-8 encoding exceeds {PROFILE_NAME_SLOT_BYTES} bytes"
        )));
    }
    let mut slot = [0u8; PROFILE_NAME_SLOT_BYTES];
    slot[..bytes.len()].copy_from_slice(bytes);
    Ok(slot)
}

/// Validates brightness against the Rainy 75 RT `0..=40` range.
pub fn validate_brightness(brightness: u8) -> Result<u8, Error> {
    if brightness > BRIGHTNESS_MAX {
        return Err(Error::InvalidParameter(format!(
            "brightness {brightness} exceeds maximum {BRIGHTNESS_MAX}"
        )));
    }
    Ok(brightness)
}

/// Validates sleep timeout seconds against the documented option list.
pub fn validate_sleep_timeout(seconds: u32) -> Result<u32, Error> {
    if !ALLOWED_SLEEP_TIMEOUTS_SECS.contains(&seconds) {
        return Err(Error::InvalidParameter(format!(
            "unsupported light sleep timeout {seconds} s (allowed: {ALLOWED_SLEEP_TIMEOUTS_SECS:?})"
        )));
    }
    Ok(seconds)
}

/// Resolves the 2-byte flash/RAM address for one key slot while enforcing `FnFixedKeys`.
pub fn key_slot_address(layer: KeyLayer, key_index: u8) -> Result<u32, Error> {
    let idx = usize::from(key_index);
    if idx >= KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "key index {key_index} out of range 0..{KEY_COUNT}"
        )));
    }
    if layer == KeyLayer::Fn && FN_FIXED_KEY_INDICES.contains(&idx) {
        return Err(Error::InvalidParameter(format!(
            "Fn layer key index {key_index} is fixed and cannot be remapped"
        )));
    }
    let base = match layer {
        KeyLayer::Main => REGION_KEY_MAP.address,
        KeyLayer::Fn => REGION_KEY_MAP_FN.address,
    };
    Ok(base + (idx as u32) * 2)
}

/// Resolves the 2-byte SOCD override address (`key_map_cover`) for one key index.
pub fn socd_slot_address(key_index: u8) -> Result<u32, Error> {
    let idx = usize::from(key_index);
    if idx >= KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "key index {key_index} out of range 0..{KEY_COUNT}"
        )));
    }
    Ok(REGION_KEY_MAP_COVER.address + (idx as u32) * 2)
}

/// Resolves the 1-byte `key_bind_mode` address for one key index.
pub fn bind_mode_address(key_index: u8) -> Result<u32, Error> {
    let idx = usize::from(key_index);
    if idx >= KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "key index {key_index} out of range 0..{KEY_COUNT}"
        )));
    }
    Ok(REGION_KEY_BIND_MODE.address + idx as u32)
}

/// Resolves the 48-byte `bind_key_setting` slot base address for one key index.
pub fn bind_setting_address(key_index: u8) -> Result<u32, Error> {
    let idx = usize::from(key_index);
    if idx >= KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "key index {key_index} out of range 0..{KEY_COUNT}"
        )));
    }
    Ok(BIND_KEY_SETTING_BASE + (idx as u32) * u32::from(BIND_KEY_SETTING_SLOT_LEN))
}

/// Encoded byte buffers for all 8 Hall-effect performance regions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceRawRegions {
    pub property: [u8; KEY_COUNT],
    pub normal_press: [u8; KEY_COUNT * 2],
    pub normal_return: [u8; KEY_COUNT * 2],
    pub rt_press: [u8; KEY_COUNT * 2],
    pub rt_return: [u8; KEY_COUNT * 2],
    pub top_dead: [u8; KEY_COUNT * 2],
    pub bottom_dead: [u8; KEY_COUNT * 2],
    pub rt_pro_press: [u8; KEY_COUNT * 2],
}

/// Validates Normal press/release ordering for one key index.
pub fn validate_normal_ordering(
    key_index: usize,
    press_um: u16,
    return_um: u16,
    allow_equal_normal: bool,
) -> Result<(), Error> {
    if !(NORMAL_TRAVEL_MIN_UM..=NORMAL_TRAVEL_MAX_UM).contains(&press_um) {
        return Err(Error::InvalidParameter(format!(
            "key {key_index} normal press {press_um} um out of range {NORMAL_TRAVEL_MIN_UM}..={NORMAL_TRAVEL_MAX_UM}"
        )));
    }
    if !(NORMAL_TRAVEL_MIN_UM..=NORMAL_TRAVEL_MAX_UM).contains(&return_um) {
        return Err(Error::InvalidParameter(format!(
            "key {key_index} normal release {return_um} um out of range {NORMAL_TRAVEL_MIN_UM}..={NORMAL_TRAVEL_MAX_UM}"
        )));
    }
    if return_um > press_um {
        return Err(Error::InvalidParameter(format!(
            "key {key_index} normal release ({return_um} um) cannot exceed actuation ({press_um} um)"
        )));
    }
    if !allow_equal_normal
        && press_um >= NORMAL_FORCE_EQUAL_THRESHOLD_UM
        && press_um - return_um < NORMAL_MIN_GAP_UM
    {
        return Err(Error::InvalidParameter(format!(
            "key {key_index} normal release ({return_um} um) must be at least {NORMAL_MIN_GAP_UM} um below actuation ({press_um} um) unless equal mode is enabled"
        )));
    }
    Ok(())
}

/// Validates all 81 keys' hard Hall-effect bounds and encodes the 8 wire buffers.
pub fn encode_performance_regions(
    perf: &PerformanceConfig,
) -> Result<PerformanceRawRegions, Error> {
    if perf.modes.len() != KEY_COUNT
        || perf.normal_press_um.len() != KEY_COUNT
        || perf.normal_return_um.len() != KEY_COUNT
        || perf.rt_press_um.len() != KEY_COUNT
        || perf.rt_return_um.len() != KEY_COUNT
        || perf.top_dead_zone_um.len() != KEY_COUNT
        || perf.bottom_dead_zone_um.len() != KEY_COUNT
        || perf.rt_pro_initial_press_um.len() != KEY_COUNT
    {
        return Err(Error::InvalidParameter(format!(
            "performance config must have {KEY_COUNT} entries per array"
        )));
    }

    let mut property = [0u8; KEY_COUNT];
    let mut normal_press = [0u8; KEY_COUNT * 2];
    let mut normal_return = [0u8; KEY_COUNT * 2];
    let mut rt_press = [0u8; KEY_COUNT * 2];
    let mut rt_return = [0u8; KEY_COUNT * 2];
    let mut top_dead = [0u8; KEY_COUNT * 2];
    let mut bottom_dead = [0u8; KEY_COUNT * 2];
    let mut rt_pro_press = [0u8; KEY_COUNT * 2];

    for idx in 0..KEY_COUNT {
        let mode_raw = perf.modes[idx].to_raw().ok_or_else(|| {
            Error::InvalidParameter(format!(
                "cannot write unknown key mode {:?} at index {idx}",
                perf.modes[idx]
            ))
        })?;
        validate_normal_ordering(
            idx,
            perf.normal_press_um[idx],
            perf.normal_return_um[idx],
            true,
        )?;
        let rtp = perf.rt_press_um[idx];
        let rtr = perf.rt_return_um[idx];
        let top = perf.top_dead_zone_um[idx];
        let bot = perf.bottom_dead_zone_um[idx];
        let pro = perf.rt_pro_initial_press_um[idx];

        if !(RT_SENSITIVITY_MIN_UM..=RT_SENSITIVITY_MAX_UM).contains(&rtp) {
            return Err(Error::InvalidParameter(format!(
                "key {idx} RT trigger {rtp} um out of range {RT_SENSITIVITY_MIN_UM}..={RT_SENSITIVITY_MAX_UM}"
            )));
        }
        if !(RT_SENSITIVITY_MIN_UM..=RT_SENSITIVITY_MAX_UM).contains(&rtr) {
            return Err(Error::InvalidParameter(format!(
                "key {idx} RT release {rtr} um out of range {RT_SENSITIVITY_MIN_UM}..={RT_SENSITIVITY_MAX_UM}"
            )));
        }
        if top > RT_DEAD_ZONE_MAX_UM {
            return Err(Error::InvalidParameter(format!(
                "key {idx} top dead zone {top} um exceeds {RT_DEAD_ZONE_MAX_UM}"
            )));
        }
        if bot > RT_DEAD_ZONE_MAX_UM {
            return Err(Error::InvalidParameter(format!(
                "key {idx} bottom dead zone {bot} um exceeds {RT_DEAD_ZONE_MAX_UM}"
            )));
        }
        if !(RT_PRO_INITIAL_MIN_UM..=RT_PRO_INITIAL_MAX_UM).contains(&pro) {
            return Err(Error::InvalidParameter(format!(
                "key {idx} RT-Pro initial trigger {pro} um out of range {RT_PRO_INITIAL_MIN_UM}..={RT_PRO_INITIAL_MAX_UM}"
            )));
        }

        property[idx] = mode_raw;
        let off = idx * 2;
        normal_press[off..off + 2].copy_from_slice(&perf.normal_press_um[idx].to_le_bytes());
        normal_return[off..off + 2].copy_from_slice(&perf.normal_return_um[idx].to_le_bytes());
        rt_press[off..off + 2].copy_from_slice(&rtp.to_le_bytes());
        rt_return[off..off + 2].copy_from_slice(&rtr.to_le_bytes());
        top_dead[off..off + 2].copy_from_slice(&top.to_le_bytes());
        bottom_dead[off..off + 2].copy_from_slice(&bot.to_le_bytes());
        rt_pro_press[off..off + 2].copy_from_slice(&pro.to_le_bytes());
    }

    Ok(PerformanceRawRegions {
        property,
        normal_press,
        normal_return,
        rt_press,
        rt_return,
        top_dead,
        bottom_dead,
        rt_pro_press,
    })
}

/// Validates a Combo key binding and encodes its 8-byte keycode block and cover flag.
pub fn encode_combo_slot_parts(config: &ComboKeyConfig) -> Result<([u8; 8], u8), Error> {
    let mut has_action = false;
    let mut keycode_bytes = [0u8; ADVANCED_ACTION_COUNT * 2];
    for (slot, &code) in config.keycodes.iter().enumerate() {
        if code != KEYCODE_EMPTY {
            if !is_supported_keycode(code) {
                return Err(Error::InvalidParameter(format!(
                    "combo keycode {code} at slot {slot} is not in the Rainy 75 RT catalog"
                )));
            }
            has_action = true;
        }
        keycode_bytes[slot * 2..slot * 2 + 2].copy_from_slice(&code.to_le_bytes());
    }
    if !has_action {
        return Err(Error::InvalidParameter(
            "combo binding requires at least one non-empty keycode".to_owned(),
        ));
    }
    let cover = u8::from(!config.trigger_original);
    Ok((keycode_bytes, cover))
}

/// Validates a DKS binding and encodes the full 48-byte `bind_key_setting` slot.
pub fn encode_dks_slot(config: &DksKeyConfig) -> Result<[u8; 48], Error> {
    if !(DKS_TOP_MIN_UM..=DKS_TOP_MAX_UM).contains(&config.top_travel_um) {
        return Err(Error::InvalidParameter(format!(
            "DKS top travel {} um out of range {DKS_TOP_MIN_UM}..={DKS_TOP_MAX_UM}",
            config.top_travel_um
        )));
    }
    let min_bottom = config.top_travel_um.saturating_add(NORMAL_MIN_GAP_UM);
    if config.bottom_travel_um < min_bottom || config.bottom_travel_um > DKS_BOTTOM_MAX_UM {
        return Err(Error::InvalidParameter(format!(
            "DKS bottom travel {} um out of range {min_bottom}..={DKS_BOTTOM_MAX_UM}",
            config.bottom_travel_um
        )));
    }
    if !(DKS_SINGLE_TIME_MIN..=DKS_SINGLE_TIME_MAX).contains(&config.single_press_time) {
        return Err(Error::InvalidParameter(format!(
            "DKS single press time {} out of range {DKS_SINGLE_TIME_MIN}..={DKS_SINGLE_TIME_MAX}",
            config.single_press_time
        )));
    }
    if config.delay_time > DKS_DELAY_TIME_MAX {
        return Err(Error::InvalidParameter(format!(
            "DKS delay time {} exceeds {DKS_DELAY_TIME_MAX}",
            config.delay_time
        )));
    }
    if config.random_delay_time > DKS_DELAY_TIME_MAX {
        return Err(Error::InvalidParameter(format!(
            "DKS random delay time {} exceeds {DKS_DELAY_TIME_MAX}",
            config.random_delay_time
        )));
    }

    let mut has_action = false;
    let mut has_trigger = false;
    let mut slot = [0xFFu8; 48];

    for (action_idx, action) in config.actions.iter().enumerate() {
        if action.keycode != KEYCODE_EMPTY {
            if !is_supported_keycode(action.keycode) {
                return Err(Error::InvalidParameter(format!(
                    "DKS keycode {} at action {action_idx} is not in the Rainy 75 RT catalog",
                    action.keycode
                )));
            }
            has_action = true;
        }
        for (band_idx, band) in action.bands.iter().enumerate() {
            let raw = band.to_raw();
            if raw != 0 {
                has_trigger = true;
            }
            slot[action_idx * DKS_BAND_COUNT + band_idx] = raw;
        }
        let code_off = 16 + action_idx * 2;
        slot[code_off..code_off + 2].copy_from_slice(&action.keycode.to_le_bytes());
    }

    if !has_action {
        return Err(Error::InvalidParameter(
            "DKS binding requires at least one non-empty action keycode".to_owned(),
        ));
    }
    if !has_trigger {
        return Err(Error::InvalidParameter(
            "DKS binding requires at least one active trigger band".to_owned(),
        ));
    }

    slot[24..26].copy_from_slice(&config.top_travel_um.to_le_bytes());
    slot[26..28].copy_from_slice(&config.bottom_travel_um.to_le_bytes());
    slot[28..30]
        .copy_from_slice(&(config.single_press_time * DKS_TIME_TICK_MULTIPLIER).to_le_bytes());
    slot[30..32].copy_from_slice(&(config.delay_time * DKS_TIME_TICK_MULTIPLIER).to_le_bytes());
    slot[32..34]
        .copy_from_slice(&(config.random_delay_time * DKS_TIME_TICK_MULTIPLIER).to_le_bytes());
    slot[47] = u8::from(!config.trigger_original);

    Ok(slot)
}

/// Decodes one 48-byte `bind_key_setting` slot into typed Combo and DKS fields.
pub fn decode_advanced_key_slot(
    key_index: u8,
    bind_mode: BindMode,
    bytes: &[u8],
) -> Result<AdvancedKeySlot, Error> {
    require_len(
        "bind_key_setting",
        bytes,
        usize::from(BIND_KEY_SETTING_SLOT_LEN),
    )?;

    let mut combo_keycodes = [KEYCODE_EMPTY; ADVANCED_ACTION_COUNT];
    let mut combo_labels = std::array::from_fn(|_| keycode_label(KEYCODE_EMPTY));
    let mut dks_actions = std::array::from_fn(|_| DksAction {
        keycode: KEYCODE_EMPTY,
        label: keycode_label(KEYCODE_EMPTY),
        bands: [DksTriggerMode::Off; DKS_BAND_COUNT],
    });

    for action_idx in 0..ADVANCED_ACTION_COUNT {
        let off = 16 + action_idx * 2;
        let code = i16::from_le_bytes([bytes[off], bytes[off + 1]]);
        let label = keycode_label(code);
        let bands = std::array::from_fn(|band_idx| {
            DksTriggerMode::from_raw(bytes[action_idx * DKS_BAND_COUNT + band_idx])
                .unwrap_or(DksTriggerMode::Off)
        });
        combo_keycodes[action_idx] = code;
        combo_labels[action_idx] = label.clone();
        dks_actions[action_idx] = DksAction {
            keycode: code,
            label,
            bands,
        };
    }

    let top_travel_um = u16::from_le_bytes([bytes[24], bytes[25]]);
    let bottom_travel_um = u16::from_le_bytes([bytes[26], bytes[27]]);
    let single_press_time = u16::from_le_bytes([bytes[28], bytes[29]]) / DKS_TIME_TICK_MULTIPLIER;
    let delay_time = u16::from_le_bytes([bytes[30], bytes[31]]) / DKS_TIME_TICK_MULTIPLIER;
    let random_delay_time = u16::from_le_bytes([bytes[32], bytes[33]]) / DKS_TIME_TICK_MULTIPLIER;
    let trigger_original = bytes[47] == 0;

    Ok(AdvancedKeySlot {
        key_index,
        bind_mode,
        trigger_original,
        combo_keycodes,
        combo_labels,
        dks_actions,
        top_travel_um,
        bottom_travel_um,
        single_press_time,
        delay_time,
        random_delay_time,
    })
}

/// Clean-room open-source game key presets (independent of vendor preset arrays).
pub const GAME_PRESETS: &[GamePresetInfo] = &[
    GamePresetInfo {
        id: "factory_balanced",
        name: "Factory Balanced",
        description: "All 81 keys in Normal mode (1.60 mm actuation, 0.80 mm release), SOCD cleared.",
        supports_socd_ad: false,
    },
    GamePresetInfo {
        id: "fps_movement_rt",
        name: "FPS Movement (RT-Pro)",
        description: "WASD, Shift, Ctrl, and Space in RT-Pro (0.80 mm initial, 0.15 mm RT); remaining keys Normal.",
        supports_socd_ad: true,
    },
    GamePresetInfo {
        id: "fps_ultra_rt",
        name: "FPS High Sensitivity (RT)",
        description: "WASD in RT (0.10 mm RT trigger/release, 0.10 mm dead zones); modifiers in RT-Pro.",
        supports_socd_ad: true,
    },
    GamePresetInfo {
        id: "moba_ability",
        name: "MOBA Abilities (RT-Pro)",
        description: "Q/W/E/R/D/F and 1-6 in RT-Pro (1.00 mm initial, 0.20 mm RT); remaining keys Normal.",
        supports_socd_ad: false,
    },
];

/// Returns all built-in clean-room game key presets.
pub fn game_presets() -> &'static [GamePresetInfo] {
    GAME_PRESETS
}

/// Generates full 81-key performance settings and SOCD overlay codes for a clean-room preset.
pub fn build_game_preset(
    preset_id: &str,
    enable_socd_ad: bool,
) -> Result<(PerformanceConfig, Vec<i16>), Error> {
    let mut perf = PerformanceConfig {
        modes: vec![KeyMode::Normal; KEY_COUNT],
        normal_press_um: vec![1600; KEY_COUNT],
        normal_return_um: vec![800; KEY_COUNT],
        rt_press_um: vec![50; KEY_COUNT],
        rt_return_um: vec![30; KEY_COUNT],
        top_dead_zone_um: vec![1000; KEY_COUNT],
        bottom_dead_zone_um: vec![0; KEY_COUNT],
        rt_pro_initial_press_um: vec![1000; KEY_COUNT],
    };
    let mut socd = vec![KEYCODE_EMPTY; KEY_COUNT];

    const WASD: [usize; 4] = [32, 46, 47, 48];
    const FPS_MODS: [usize; 3] = [59, 72, 75]; // LShift, LCtrl, Space
    const MOBA_KEYS: [usize; 12] = [16, 17, 18, 19, 20, 21, 31, 32, 33, 34, 48, 49]; // 1-6, QWER, D, F

    match preset_id {
        "factory_balanced" => {}
        "fps_movement_rt" => {
            for &idx in WASD.iter().chain(FPS_MODS.iter()) {
                perf.modes[idx] = KeyMode::RapidTriggerPro;
                perf.rt_pro_initial_press_um[idx] = 800;
                perf.rt_press_um[idx] = 150;
                perf.rt_return_um[idx] = 150;
                perf.top_dead_zone_um[idx] = 100;
                perf.bottom_dead_zone_um[idx] = 100;
            }
            if enable_socd_ad {
                socd[usize::from(SOCD_INDEX_A)] = KEYCODE_D;
                socd[usize::from(SOCD_INDEX_D)] = KEYCODE_A;
            }
        }
        "fps_ultra_rt" => {
            for idx in 0..KEY_COUNT {
                perf.normal_press_um[idx] = 1400;
                perf.normal_return_um[idx] = 700;
            }
            for &idx in &WASD {
                perf.modes[idx] = KeyMode::RapidTrigger;
                perf.rt_press_um[idx] = 100;
                perf.rt_return_um[idx] = 100;
                perf.top_dead_zone_um[idx] = 100;
                perf.bottom_dead_zone_um[idx] = 100;
            }
            for &idx in &FPS_MODS {
                perf.modes[idx] = KeyMode::RapidTriggerPro;
                perf.rt_pro_initial_press_um[idx] = 600;
                perf.rt_press_um[idx] = 150;
                perf.rt_return_um[idx] = 150;
                perf.top_dead_zone_um[idx] = 100;
                perf.bottom_dead_zone_um[idx] = 100;
            }
            if enable_socd_ad {
                socd[usize::from(SOCD_INDEX_A)] = KEYCODE_D;
                socd[usize::from(SOCD_INDEX_D)] = KEYCODE_A;
            }
        }
        "moba_ability" => {
            for &idx in &MOBA_KEYS {
                perf.modes[idx] = KeyMode::RapidTriggerPro;
                perf.rt_pro_initial_press_um[idx] = 1000;
                perf.rt_press_um[idx] = 200;
                perf.rt_return_um[idx] = 200;
                perf.top_dead_zone_um[idx] = 100;
                perf.bottom_dead_zone_um[idx] = 100;
            }
        }
        _ => {
            return Err(Error::InvalidParameter(format!(
                "unknown game preset '{preset_id}'"
            )));
        }
    }

    Ok((perf, socd))
}

/// Encodes 81 logical per-key LED configs into the 255-byte RGB and 85-byte mode buffers.
pub fn encode_per_key_lighting(
    per_key: &[KeyRgb],
) -> Result<([u8; LED_COUNT * 3], [u8; LED_COUNT]), Error> {
    if per_key.len() != KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "per-key lighting expects {KEY_COUNT} entries, got {}",
            per_key.len()
        )));
    }

    let mut rgb_buf = [0u8; LED_COUNT * 3];
    let mut mode_buf = [0u8; LED_COUNT];

    for (expected_idx, entry) in per_key.iter().enumerate() {
        let mode_byte = match entry.mode {
            LedMode::Dynamic => 0u8,
            LedMode::Static => 1u8,
            LedMode::Unknown(raw) => {
                return Err(Error::InvalidParameter(format!(
                    "cannot write unknown LED mode {raw} at key index {expected_idx}"
                )));
            }
        };

        if expected_idx == SPACEBAR_KEY_INDEX {
            for led_idx in SPACEBAR_LED_INDICES {
                let off = led_idx * 3;
                rgb_buf[off] = entry.color.r;
                rgb_buf[off + 1] = entry.color.g;
                rgb_buf[off + 2] = entry.color.b;
                mode_buf[led_idx] = mode_byte;
            }
        } else {
            let led_idx = KEY_TO_PRIMARY_LED[expected_idx];
            let off = led_idx * 3;
            rgb_buf[off] = entry.color.r;
            rgb_buf[off + 1] = entry.color.g;
            rgb_buf[off + 2] = entry.color.b;
            mode_buf[led_idx] = mode_byte;
        }
    }

    Ok((rgb_buf, mode_buf))
}

fn require_len(name: &str, bytes: &[u8], expected: usize) -> Result<(), Error> {
    if bytes.len() != expected {
        return Err(Error::InvalidFrame(format!(
            "region '{name}' expected {expected} bytes, got {}",
            bytes.len()
        )));
    }
    Ok(())
}

/// Decodes the 4-byte `firmwareVersion` payload (`[patch, minor, major, reserved]`).
pub fn decode_firmware_version(bytes: &[u8]) -> Result<FirmwareVersion, Error> {
    require_len(REGION_FIRMWARE_VERSION.name, bytes, 4)?;
    let patch = bytes[0];
    let minor = bytes[1];
    let major = bytes[2];
    let packed = (u32::from(major) << 16) | (u32::from(minor) << 8) | u32::from(patch);
    Ok(FirmwareVersion {
        major,
        minor,
        patch,
        packed,
        display: format!("v{major}.{minor}.{patch}"),
        latest_known_packed: LATEST_KNOWN_FIRMWARE,
        update_available: packed < LATEST_KNOWN_FIRMWARE,
    })
}

/// Decodes `currentConfig` (12 B) and `key_configName` (256 B) into profile state.
pub fn decode_profile_state(
    current_config: &[u8],
    config_names: &[u8],
) -> Result<ProfileState, Error> {
    require_len(REGION_CURRENT_CONFIG.name, current_config, 12)?;
    require_len(REGION_KEY_CONFIG_NAME.name, config_names, 256)?;

    let active_index = current_config[0];
    if usize::from(active_index) >= PROFILE_COUNT {
        return Err(Error::InvalidFrame(format!(
            "active profile index {active_index} out of range 0..{PROFILE_COUNT}"
        )));
    }

    let config3_enabled = current_config[4] != 0;
    let config4_enabled = current_config[8] != 0;
    let mut profiles = Vec::with_capacity(PROFILE_COUNT);

    for idx in 0..PROFILE_COUNT {
        let slice = &config_names[idx * 64..(idx + 1) * 64];
        let trimmed = slice
            .iter()
            .copied()
            .take_while(|&b| b != 0)
            .collect::<Vec<u8>>();
        let name = String::from_utf8_lossy(&trimmed).into_owned();
        let enabled = match idx {
            0 | 1 => true,
            2 => config3_enabled,
            3 => config4_enabled,
            _ => false,
        };
        profiles.push(ProfileSlot {
            index: idx as u8,
            name,
            enabled,
            active: idx as u8 == active_index,
        });
    }

    Ok(ProfileState {
        active_index,
        config3_enabled,
        config4_enabled,
        profiles,
    })
}

/// Decodes 81 little-endian `u16` values from a 162-byte region.
pub fn decode_u16_keys(name: &str, bytes: &[u8]) -> Result<Vec<u16>, Error> {
    require_len(name, bytes, KEY_COUNT * 2)?;
    Ok(bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&chunk| u16::from_le_bytes(chunk))
        .collect())
}

/// Decodes 81 little-endian signed `i16` keycodes from a 162-byte region.
pub fn decode_i16_keys(name: &str, bytes: &[u8]) -> Result<Vec<i16>, Error> {
    require_len(name, bytes, KEY_COUNT * 2)?;
    Ok(bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&chunk| i16::from_le_bytes(chunk))
        .collect())
}

/// Fixed four magnetic switch types supported by Rainy 75 RT (`switchSettingType = 0`).
pub const FIXED_SWITCH_PRESETS: &[SwitchPresetInfo] = &[
    SwitchPresetInfo {
        raw_id: 0,
        switch_type: SwitchType::RgbMagneto,
        name: "RGB Magneto (TTC KOM RGB)",
        travel_um: 3375,
        color: RgbColor {
            r: 189,
            g: 70,
            b: 70,
        },
    },
    SwitchPresetInfo {
        raw_id: 1,
        switch_type: SwitchType::Magneto,
        name: "Magneto (TTC KOM)",
        travel_um: 3375,
        color: RgbColor {
            r: 255,
            g: 150,
            b: 150,
        },
    },
    SwitchPresetInfo {
        raw_id: 2,
        switch_type: SwitchType::CiYuPro,
        name: "CiYu Pro",
        travel_um: 3355,
        color: RgbColor {
            r: 102,
            g: 210,
            b: 206,
        },
    },
    SwitchPresetInfo {
        raw_id: 3,
        switch_type: SwitchType::TianWangGaming,
        name: "TianWang Gaming",
        travel_um: 3344,
        color: RgbColor {
            r: 255,
            g: 69,
            b: 0,
        },
    },
];

/// Returns the four fixed magnetic switch profiles supported by Rainy 75 RT.
pub fn fixed_switch_presets() -> &'static [SwitchPresetInfo] {
    FIXED_SWITCH_PRESETS
}

/// Validates and encodes 81 per-key switch types into the 162-byte `key_body` buffer.
pub fn encode_switch_bodies(switches: &[SwitchType]) -> Result<[u8; KEY_COUNT * 2], Error> {
    if switches.len() != KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "switch body list expects {KEY_COUNT} entries, got {}",
            switches.len()
        )));
    }

    let mut distinct = BTreeSet::new();
    let mut buf = [0u8; KEY_COUNT * 2];
    for (idx, &sw) in switches.iter().enumerate() {
        let raw = sw.to_raw().ok_or_else(|| {
            Error::InvalidParameter(format!(
                "cannot write unknown switch type {sw:?} at index {idx}"
            ))
        })?;
        distinct.insert(raw);
        buf[idx * 2..idx * 2 + 2].copy_from_slice(&raw.to_le_bytes());
    }

    if distinct.len() > MAX_DISTINCT_SWITCH_TYPES {
        return Err(Error::InvalidParameter(format!(
            "at most {MAX_DISTINCT_SWITCH_TYPES} distinct switch types are supported"
        )));
    }
    Ok(buf)
}

/// Converts a key travel depth in micrometers to a `0..=100` travel percentage.
pub fn compute_travel_percent(height_um: u16, max_travel_um: u16) -> u8 {
    if height_um == 0 || max_travel_um == 0 {
        return 0;
    }
    if height_um > max_travel_um.saturating_sub(3) {
        return 100;
    }
    let num = u32::from(height_um) * 100;
    let den = u32::from(max_travel_um);
    num.div_ceil(den).min(100) as u8
}

/// Decodes the 81 per-key switch bodies (`0x80070144`, 162 B).
pub fn decode_switch_bodies(bytes: &[u8]) -> Result<Vec<SwitchType>, Error> {
    let raw = decode_u16_keys(REGION_KEY_BODY.name, bytes)?;
    Ok(raw.into_iter().map(SwitchType::from_raw).collect())
}

/// Decodes keymap, Fn layer, SOCD override layer, and bind modes.
pub fn decode_keymap_config(
    main_bytes: &[u8],
    fn_bytes: &[u8],
    socd_bytes: &[u8],
    bind_mode_bytes: &[u8],
) -> Result<KeymapConfig, Error> {
    let main_codes = decode_i16_keys(REGION_KEY_MAP.name, main_bytes)?;
    let fn_codes = decode_i16_keys(REGION_KEY_MAP_FN.name, fn_bytes)?;
    let socd_codes = decode_i16_keys(REGION_KEY_MAP_COVER.name, socd_bytes)?;
    require_len(REGION_KEY_BIND_MODE.name, bind_mode_bytes, KEY_COUNT)?;

    let mut keys = Vec::with_capacity(KEY_COUNT);
    for idx in 0..KEY_COUNT {
        let main_code = main_codes[idx];
        let fn_code = fn_codes[idx];
        let socd_code = socd_codes[idx];
        keys.push(KeyEntry {
            index: idx as u8,
            main_code,
            main_label: keycode_label(main_code),
            fn_code,
            fn_label: keycode_label(fn_code),
            fn_fixed: FN_FIXED_KEY_INDICES.contains(&idx),
            socd_override_code: socd_code,
            socd_override_label: keycode_label(socd_code),
            bind_mode: BindMode::from_raw(bind_mode_bytes[idx]),
        });
    }

    Ok(KeymapConfig { keys })
}

/// Decodes all 8 Hall-effect performance regions into typed per-key settings.
#[allow(clippy::too_many_arguments)]
pub fn decode_performance_config(
    property_bytes: &[u8],
    normal_press_bytes: &[u8],
    normal_return_bytes: &[u8],
    rt_press_bytes: &[u8],
    rt_return_bytes: &[u8],
    top_dead_bytes: &[u8],
    bottom_dead_bytes: &[u8],
    rt_pro_press_bytes: &[u8],
) -> Result<PerformanceConfig, Error> {
    require_len(REGION_KEY_PROPERTY.name, property_bytes, KEY_COUNT)?;
    let modes = property_bytes
        .iter()
        .copied()
        .map(KeyMode::from_raw)
        .collect::<Vec<_>>();
    let normal_press_um = decode_u16_keys(REGION_KEY_NORMAL_PRESS.name, normal_press_bytes)?;
    let normal_return_um = decode_u16_keys(REGION_KEY_NORMAL_RETURN.name, normal_return_bytes)?;
    let rt_press_um = decode_u16_keys(REGION_KEY_PRESS.name, rt_press_bytes)?;
    let rt_return_um = decode_u16_keys(REGION_KEY_RETURN.name, rt_return_bytes)?;
    let top_dead_zone_um = decode_u16_keys(REGION_KEY_TOP_DEAD.name, top_dead_bytes)?;
    let bottom_dead_zone_um = decode_u16_keys(REGION_KEY_BOTTOM_DEAD.name, bottom_dead_bytes)?;
    let rt_pro_initial_press_um = decode_u16_keys(REGION_KEY_PRESS_PRO.name, rt_pro_press_bytes)?;

    Ok(PerformanceConfig {
        modes,
        normal_press_um,
        normal_return_um,
        rt_press_um,
        rt_return_um,
        top_dead_zone_um,
        bottom_dead_zone_um,
        rt_pro_initial_press_um,
    })
}

/// Decodes global lighting, dynamic effect, tactile light, and per-key LED state.
pub fn decode_lighting_config(
    rgb_bytes: &[u8],
    rgb_mode_bytes: &[u8],
    public_bytes: &[u8],
    dynamic_bytes: &[u8],
    tactile_bytes: &[u8],
) -> Result<LightingConfig, Error> {
    require_len(REGION_KEY_RGB.name, rgb_bytes, LED_COUNT * 3)?;
    require_len(REGION_KEY_RGB_MODE.name, rgb_mode_bytes, LED_COUNT)?;
    require_len(REGION_KEY_RGB_PUBLIC.name, public_bytes, 9)?;
    require_len(REGION_KEY_DYNAMIC.name, dynamic_bytes, 5)?;
    require_len(REGION_TACTILE_LIGHT.name, tactile_bytes, 1)?;

    let effect_raw = dynamic_bytes[0];
    let effect = DynamicEffect::from_raw_byte(effect_raw);
    let sleep_timeout_secs = u32::from_le_bytes([
        public_bytes[4],
        public_bytes[5],
        public_bytes[6],
        public_bytes[7],
    ]);

    let mut per_key = Vec::with_capacity(KEY_COUNT);
    for (key_idx, &led_idx) in KEY_TO_PRIMARY_LED.iter().enumerate() {
        let off = led_idx * 3;
        per_key.push(KeyRgb {
            key_index: key_idx as u8,
            mode: LedMode::from_raw(rgb_mode_bytes[led_idx]),
            color: RgbColor {
                r: rgb_bytes[off],
                g: rgb_bytes[off + 1],
                b: rgb_bytes[off + 2],
            },
        });
    }

    Ok(LightingConfig {
        enabled: public_bytes[0] != 0,
        caps_indicator: public_bytes[1] != 0,
        unknown_public_byte_2: public_bytes[2],
        fn_indicator: public_bytes[3] != 0,
        sleep_timeout_secs,
        win_lock_indicator: public_bytes[8] != 0,
        tactile_light: tactile_bytes[0] != 0,
        effect,
        hue: dynamic_bytes[1],
        saturation: dynamic_bytes[2],
        brightness: dynamic_bytes[3],
        speed: dynamic_bytes[4],
        per_key,
    })
}

/// Decodes calibration endpoints and auto-calibration state.
pub fn decode_calibration_config(
    auto_calib_bytes: &[u8],
    top_bytes: &[u8],
    bottom_bytes: &[u8],
) -> Result<CalibrationConfig, Error> {
    require_len(REGION_AUTO_CALIB_ENABLE.name, auto_calib_bytes, 1)?;
    let top_adc = decode_u16_keys(REGION_TOP_VALUE.name, top_bytes)?;
    let bottom_adc = decode_u16_keys(REGION_BOT_VALUE.name, bottom_bytes)?;

    Ok(CalibrationConfig {
        auto_calibration_enabled: auto_calib_bytes[0] != 0,
        top_adc,
        bottom_adc,
    })
}

/// Validates and encodes 81 per-key `top_value` and `bot_value` ADC tables into 162-byte buffers.
pub fn encode_calibration_bounds(
    top_adc: &[u16],
    bottom_adc: &[u16],
) -> Result<([u8; KEY_COUNT * 2], [u8; KEY_COUNT * 2]), Error> {
    if top_adc.len() != KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "top_value table must have {KEY_COUNT} entries, got {}",
            top_adc.len()
        )));
    }
    if bottom_adc.len() != KEY_COUNT {
        return Err(Error::InvalidParameter(format!(
            "bot_value table must have {KEY_COUNT} entries, got {}",
            bottom_adc.len()
        )));
    }

    let mut top_buf = [0u8; KEY_COUNT * 2];
    let mut bot_buf = [0u8; KEY_COUNT * 2];
    for idx in 0..KEY_COUNT {
        let top = top_adc[idx];
        let bot = bottom_adc[idx];
        if top == 0 || top == u16::MAX || bot == 0 || bot == u16::MAX || top == bot {
            return Err(Error::InvalidParameter(format!(
                "invalid calibration ADC bounds at key #{idx}: top={top}, bottom={bot}"
            )));
        }
        let off = idx * 2;
        top_buf[off..off + 2].copy_from_slice(&top.to_le_bytes());
        bot_buf[off..off + 2].copy_from_slice(&bot.to_le_bytes());
    }
    Ok((top_buf, bot_buf))
}
