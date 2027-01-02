use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::model::DeviceSnapshot;
use crate::protocol::memory::BIND_KEY_SETTING_SLOT_LEN;
use crate::protocol::{KEY_COUNT, LED_COUNT, PRODUCT_ID, VENDOR_ID};

/// Current schema version for open Rainy 75 RT JSON backups and exports.
pub const BACKUP_SCHEMA_VERSION: u32 = 2;
/// Schema version for complete pre-flash device backups including `0x8007xxxx` and all enabled profiles.
pub const FULL_BACKUP_SCHEMA_VERSION: u32 = 3;

/// Selective sections included in an export or restored from a `ConfigBackup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRestoreScope {
    pub keymap: bool,
    pub lighting: bool,
    #[serde(default)]
    pub performance: bool,
    #[serde(default)]
    pub advanced: bool,
}

impl Default for BackupRestoreScope {
    fn default() -> Self {
        Self {
            keymap: true,
            lighting: true,
            performance: true,
            advanced: true,
        }
    }
}

impl BackupRestoreScope {
    /// Returns true if no sections are selected.
    pub fn is_empty(self) -> bool {
        !self.keymap && !self.lighting && !self.performance && !self.advanced
    }

    /// Returns a scope enabling every section present in `backup`.
    pub fn for_backup(backup: &ConfigBackup) -> Self {
        backup.available_sections()
    }
}

/// Options governing a safe configuration import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    pub scope: BackupRestoreScope,
    #[serde(default)]
    pub save: bool,
    #[serde(default)]
    pub allow_firmware_mismatch: bool,
}

/// Result returned by `import_config`, pairing the refreshed snapshot with a pre-import backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub snapshot: DeviceSnapshot,
    pub pre_import_backup: ConfigBackup,
}

/// Raw 48-byte advanced key slot captured for one active Combo or DKS key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedSlotBackup {
    pub key_index: u8,
    pub bytes: Vec<u8>,
}

/// Raw Hall-effect performance region bytes (8 regions) for lossless backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceBackupRegions {
    pub key_property: Vec<u8>,
    pub key_normal_press: Vec<u8>,
    pub key_normal_return: Vec<u8>,
    pub key_press: Vec<u8>,
    pub key_return: Vec<u8>,
    pub key_top_dead: Vec<u8>,
    pub key_bottom_dead: Vec<u8>,
    pub key_press_pro: Vec<u8>,
}

/// Raw SOCD, bind-mode, and active 48-byte slot bytes for lossless backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedBackupRegions {
    pub key_map_cover: Vec<u8>,
    pub key_bind_mode: Vec<u8>,
    pub bind_slots: Vec<AdvancedSlotBackup>,
}

/// Raw region bytes captured for lossless backup, selective export, and restore.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRegions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_map: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_map_fn: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_rgb: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_rgb_mode: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_rgb_public: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_dynamic: Vec<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tactile_light: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<PerformanceBackupRegions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advanced: Option<AdvancedBackupRegions>,
}

/// Open, versioned configuration backup or export file for Rainy 75 RT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigBackup {
    pub schema_version: u32,
    pub vendor_id: u16,
    pub product_id: u16,
    pub firmware_packed: u32,
    pub firmware_display: String,
    pub active_profile_index: u8,
    pub active_profile_name: String,
    pub regions: BackupRegions,
}

impl ConfigBackup {
    /// Reports which configuration sections are present in this file.
    pub fn available_sections(&self) -> BackupRestoreScope {
        let r = &self.regions;
        let has_keymap = !r.key_map.is_empty() || !r.key_map_fn.is_empty();
        let has_lighting = !r.key_rgb.is_empty()
            || !r.key_rgb_mode.is_empty()
            || !r.key_rgb_public.is_empty()
            || !r.key_dynamic.is_empty()
            || !r.tactile_light.is_empty();
        BackupRestoreScope {
            keymap: has_keymap,
            lighting: has_lighting,
            performance: r.performance.is_some(),
            advanced: r.advanced.is_some(),
        }
    }

    /// Validates backup schema (v1 or v2), USB product identity, and exact region byte lengths.
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema_version != 1 && self.schema_version != BACKUP_SCHEMA_VERSION {
            return Err(Error::InvalidParameter(format!(
                "unsupported backup schema version {}, expected 1 or {BACKUP_SCHEMA_VERSION}",
                self.schema_version
            )));
        }
        if self.vendor_id != VENDOR_ID || self.product_id != PRODUCT_ID {
            return Err(Error::InvalidParameter(format!(
                "backup targets {:04X}:{:04X}, expected Rainy 75 RT {:04X}:{:04X}",
                self.vendor_id, self.product_id, VENDOR_ID, PRODUCT_ID
            )));
        }

        let sections = self.available_sections();
        if sections.is_empty() {
            return Err(Error::InvalidParameter(
                "backup file contains no configuration sections".to_owned(),
            ));
        }
        if self.schema_version == 1 && (!sections.keymap || !sections.lighting) {
            return Err(Error::InvalidParameter(
                "schema v1 backup must include both keymap and lighting regions".to_owned(),
            ));
        }

        if sections.keymap {
            check_len("key_map", &self.regions.key_map, KEY_COUNT * 2)?;
            check_len("key_map_fn", &self.regions.key_map_fn, KEY_COUNT * 2)?;
        }
        if sections.lighting {
            check_len("key_rgb", &self.regions.key_rgb, LED_COUNT * 3)?;
            check_len("key_rgb_mode", &self.regions.key_rgb_mode, LED_COUNT)?;
            check_len("key_rgb_public", &self.regions.key_rgb_public, 9)?;
            check_len("key_dynamic", &self.regions.key_dynamic, 5)?;
            check_len("tactile_light", &self.regions.tactile_light, 1)?;
        }

        if let Some(perf) = &self.regions.performance {
            check_len("key_property", &perf.key_property, KEY_COUNT)?;
            check_len("key_normalPress", &perf.key_normal_press, KEY_COUNT * 2)?;
            check_len("key_normalReturn", &perf.key_normal_return, KEY_COUNT * 2)?;
            check_len("key_press", &perf.key_press, KEY_COUNT * 2)?;
            check_len("key_return", &perf.key_return, KEY_COUNT * 2)?;
            check_len("key_topDead", &perf.key_top_dead, KEY_COUNT * 2)?;
            check_len("key_bottomDead", &perf.key_bottom_dead, KEY_COUNT * 2)?;
            check_len("key_press_pro", &perf.key_press_pro, KEY_COUNT * 2)?;
        }

        if let Some(adv) = &self.regions.advanced {
            check_len("key_map_cover", &adv.key_map_cover, KEY_COUNT * 2)?;
            check_len("key_bind_mode", &adv.key_bind_mode, KEY_COUNT)?;
            for slot in &adv.bind_slots {
                if usize::from(slot.key_index) >= KEY_COUNT {
                    return Err(Error::InvalidParameter(format!(
                        "backup advanced slot index {} out of range 0..{KEY_COUNT}",
                        slot.key_index
                    )));
                }
                check_len(
                    "bind_key_setting",
                    &slot.bytes,
                    usize::from(BIND_KEY_SETTING_SLOT_LEN),
                )?;
            }
        }
        Ok(())
    }
}

fn check_len(name: &str, bytes: &[u8], expected: usize) -> Result<(), Error> {
    if bytes.len() != expected {
        return Err(Error::InvalidParameter(format!(
            "backup region '{name}' expected {expected} bytes, got {}",
            bytes.len()
        )));
    }
    Ok(())
}

/// Device-global `0x8007xxxx` regions captured before firmware flashing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullGlobalBackup {
    pub current_config: Vec<u8>,
    pub key_config_name: Vec<u8>,
    pub key_body: Vec<u8>,
    pub top_value: Vec<u8>,
    pub bot_value: Vec<u8>,
}

/// One enabled onboard profile's complete `0x8008xxxx` backup entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileBackupEntry {
    pub profile_index: u8,
    pub profile_name: String,
    pub auto_calib_enable: u8,
    pub regions: BackupRegions,
}

/// Complete schema v3 device backup capturing global calibration/switches and all enabled profiles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullDeviceBackup {
    pub schema_version: u32,
    pub vendor_id: u16,
    pub product_id: u16,
    pub firmware_packed: u32,
    pub firmware_display: String,
    pub hardware_serial: Option<String>,
    pub active_profile_index: u8,
    pub global_regions: FullGlobalBackup,
    pub profiles: Vec<ProfileBackupEntry>,
}

impl FullDeviceBackup {
    /// Validates schema v3 structure, USB identity, global `0x8007xxxx` lengths, and profile entries.
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema_version != FULL_BACKUP_SCHEMA_VERSION {
            return Err(Error::InvalidParameter(format!(
                "unsupported full backup schema version {}, expected {FULL_BACKUP_SCHEMA_VERSION}",
                self.schema_version
            )));
        }
        if self.vendor_id != VENDOR_ID || self.product_id != PRODUCT_ID {
            return Err(Error::InvalidParameter(format!(
                "full backup targets {:04X}:{:04X}, expected {:04X}:{:04X}",
                self.vendor_id, self.product_id, VENDOR_ID, PRODUCT_ID
            )));
        }
        check_len("currentConfig", &self.global_regions.current_config, 12)?;
        check_len("key_configName", &self.global_regions.key_config_name, 256)?;
        check_len("key_body", &self.global_regions.key_body, KEY_COUNT * 2)?;
        check_len("top_value", &self.global_regions.top_value, KEY_COUNT * 2)?;
        check_len("bot_value", &self.global_regions.bot_value, KEY_COUNT * 2)?;
        if self.profiles.is_empty() {
            return Err(Error::InvalidParameter(
                "full device backup contains no profile entries".to_owned(),
            ));
        }
        for entry in &self.profiles {
            let synthetic = ConfigBackup {
                schema_version: BACKUP_SCHEMA_VERSION,
                vendor_id: self.vendor_id,
                product_id: self.product_id,
                firmware_packed: self.firmware_packed,
                firmware_display: self.firmware_display.clone(),
                active_profile_index: entry.profile_index,
                active_profile_name: entry.profile_name.clone(),
                regions: entry.regions.clone(),
            };
            synthetic.validate()?;
        }
        Ok(())
    }
}
