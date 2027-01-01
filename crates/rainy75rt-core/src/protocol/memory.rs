use crate::error::Error;
use crate::keycodes::keycode_label;
use crate::model::{
    BindMode, CalibrationConfig, DynamicEffect, DynamicEffectPreset, FirmwareVersion, KeyEntry,
    KeyLayer, KeyMode, KeyRgb, KeymapConfig, LedMode, LightingConfig, PerformanceConfig,
    ProfileSlot, ProfileState, RgbColor, SwitchType,
};
use crate::protocol::{BRIGHTNESS_MAX, KEY_COUNT, LATEST_KNOWN_FIRMWARE, LED_COUNT, PROFILE_COUNT};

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
