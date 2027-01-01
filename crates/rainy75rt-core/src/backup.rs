use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::protocol::{KEY_COUNT, LED_COUNT, PRODUCT_ID, VENDOR_ID};

/// Current schema version for open Rainy 75 RT JSON backups.
pub const BACKUP_SCHEMA_VERSION: u32 = 1;

/// Selective sections restored from a `ConfigBackup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRestoreScope {
    pub keymap: bool,
    pub lighting: bool,
}

impl Default for BackupRestoreScope {
    fn default() -> Self {
        Self {
            keymap: true,
            lighting: true,
        }
    }
}

/// Raw keymap and lighting region bytes for lossless backup and restore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRegions {
    pub key_map: Vec<u8>,
    pub key_map_fn: Vec<u8>,
    pub key_rgb: Vec<u8>,
    pub key_rgb_mode: Vec<u8>,
    pub key_rgb_public: Vec<u8>,
    pub key_dynamic: Vec<u8>,
    pub tactile_light: Vec<u8>,
}

/// Open, versioned configuration backup produced before mutating device settings.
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
    /// Validates backup schema, USB product identity, and exact region byte lengths.
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema_version != BACKUP_SCHEMA_VERSION {
            return Err(Error::InvalidParameter(format!(
                "unsupported backup schema version {}, expected {BACKUP_SCHEMA_VERSION}",
                self.schema_version
            )));
        }
        if self.vendor_id != VENDOR_ID || self.product_id != PRODUCT_ID {
            return Err(Error::InvalidParameter(format!(
                "backup targets {:04X}:{:04X}, expected Rainy 75 RT {:04X}:{:04X}",
                self.vendor_id, self.product_id, VENDOR_ID, PRODUCT_ID
            )));
        }
        check_len("key_map", &self.regions.key_map, KEY_COUNT * 2)?;
        check_len("key_map_fn", &self.regions.key_map_fn, KEY_COUNT * 2)?;
        check_len("key_rgb", &self.regions.key_rgb, LED_COUNT * 3)?;
        check_len("key_rgb_mode", &self.regions.key_rgb_mode, LED_COUNT)?;
        check_len("key_rgb_public", &self.regions.key_rgb_public, 9)?;
        check_len("key_dynamic", &self.regions.key_dynamic, 5)?;
        check_len("tactile_light", &self.regions.tactile_light, 1)?;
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
