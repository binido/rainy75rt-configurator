use rainy75rt_core::{
    BackupRestoreScope, KEY_COUNT, KeyLayer, LedMode, LightingGlobalUpdate, PRODUCT_ID,
    PROFILE_COUNT, PerKeyLightingUpdate, Rainy75RtClient, RgbColor, USAGE_ID, USAGE_PAGE,
    VENDOR_ID, enumerate_devices,
};

/// Connected Rainy 75 RT is discovered, read, and passes reversible RAM write round-trips.
#[test]
fn physical_device_detect_read_and_reversible_ram_roundtrip() {
    let devices = enumerate_devices().expect("HID enumeration failed");
    assert!(
        !devices.is_empty(),
        "expected at least one connected Rainy 75 RT (0x36B0:0x352F)"
    );

    let first = &devices[0];
    assert_eq!(first.vendor_id, VENDOR_ID);
    assert_eq!(first.product_id, PRODUCT_ID);
    assert!(
        (first.usage_page == USAGE_PAGE && first.usage == USAGE_ID) || first.interface_number == 2,
        "unexpected HID interface metadata: {first:?}"
    );

    let (detected, mut client) =
        Rainy75RtClient::connect(Some(&first.path)).expect("failed to open Rainy 75 RT");
    assert_eq!(detected.path, first.path);

    let backup = client
        .export_backup()
        .expect("failed to export pre-test backup");
    let orig_snapshot = client
        .read_full_snapshot()
        .expect("failed to read configuration snapshot");
    assert!(orig_snapshot.firmware.packed > 0);
    assert_eq!(orig_snapshot.profiles.profiles.len(), PROFILE_COUNT);
    assert_eq!(orig_snapshot.keymap.keys.len(), KEY_COUNT);

    // Run reversible RAM-only mutations without flash save, then always restore from backup.
    let probe_result = (|| -> Result<(), String> {
        // 1. Global lighting 1-byte write (hue).
        let test_hue = orig_snapshot.lighting.hue.wrapping_add(1);
        let updated_lighting = client
            .apply_lighting_global_update(&LightingGlobalUpdate {
                hue: Some(test_hue),
                ..Default::default()
            })
            .map_err(|err| format!("hue write failed: {err}"))?;
        if updated_lighting.hue != test_hue {
            return Err(format!(
                "hue mismatch: expected {test_hue}, got {}",
                updated_lighting.hue
            ));
        }

        // 2. Single-key Main-layer remap (index 0) and FnFixedKeys guard check.
        let orig_code = orig_snapshot.keymap.keys[0].main_code;
        let test_code = if orig_code == 58 { 41 } else { 58 };
        if client.set_key_mapping(KeyLayer::Fn, 0, 58).is_ok() {
            return Err("FnFixedKeys guard unexpectedly allowed Fn remap on index 0".to_owned());
        }
        let updated_keymap = client
            .set_key_mapping(KeyLayer::Main, 0, test_code)
            .map_err(|err| format!("keymap write failed: {err}"))?;
        if updated_keymap.keys[0].main_code != test_code {
            return Err(format!(
                "keymap mismatch at index 0: expected {test_code}, got {}",
                updated_keymap.keys[0].main_code
            ));
        }

        // 3. Per-key RGB write across serpentine index 0 (LED 14) and Spacebar index 75 (5 LEDs).
        let probe_color = RgbColor {
            r: 0x12,
            g: 0x34,
            b: 0x56,
        };
        let updated_per_key = client
            .update_per_key_lighting(&[
                PerKeyLightingUpdate {
                    key_index: 0,
                    mode: LedMode::Static,
                    color: probe_color,
                },
                PerKeyLightingUpdate {
                    key_index: 75,
                    mode: LedMode::Static,
                    color: probe_color,
                },
            ])
            .map_err(|err| format!("per-key RGB write failed: {err}"))?;
        if updated_per_key.per_key[0].color != probe_color
            || updated_per_key.per_key[0].mode != LedMode::Static
            || updated_per_key.per_key[75].color != probe_color
            || updated_per_key.per_key[75].mode != LedMode::Static
        {
            return Err("per-key RGB readback did not match written Static #123456".to_owned());
        }

        Ok(())
    })();

    let restore_result = client.restore_backup(
        &backup,
        BackupRestoreScope {
            keymap: true,
            lighting: true,
        },
        false,
    );

    if let Err(err) = probe_result {
        panic!("reversible RAM probe failed (restore result: {restore_result:?}): {err}");
    }
    let restored = restore_result.expect("failed to restore backup");
    assert_eq!(restored.keymap, orig_snapshot.keymap);
    assert_eq!(restored.lighting, orig_snapshot.lighting);

    let telemetry = client
        .sample_telemetry()
        .expect("failed to read heartbeat telemetry frame");
    assert_eq!(telemetry.raw_adc.len(), KEY_COUNT);
    assert_eq!(telemetry.heights_um.len(), KEY_COUNT);

    client.disconnect();
    assert!(!client.is_connected());
}
