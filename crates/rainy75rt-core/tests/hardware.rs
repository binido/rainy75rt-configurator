use std::time::Duration;

use rainy75rt_core::{
    BackupRestoreScope, BindMode, ComboKeyConfig, DksActionInput, DksKeyConfig, DksTriggerMode,
    KEY_COUNT, KEYCODE_EMPTY, KeyLayer, KeyMode, LedMode, LightingGlobalUpdate, PRODUCT_ID,
    PROFILE_COUNT, PerKeyLightingUpdate, PerformanceUpdate, Rainy75RtClient, RgbColor,
    SocdQuickPair, SwitchType, USAGE_ID, USAGE_PAGE, VENDOR_ID, enumerate_devices,
};

/// Connected Rainy 75 RT passes reversible RAM write round-trips for keymap, RGB, Hall-effect, SOCD, Combo, and DKS.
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
        .expect("failed to export pre-test schema v2 backup");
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

        // 4. Hall-effect mode-only update + full 8-region RT-Pro parameter update on key 32 (W).
        let mode_only = client
            .apply_performance_update(&PerformanceUpdate {
                key_indices: vec![32],
                mode: Some(KeyMode::RapidTrigger),
                ..Default::default()
            })
            .map_err(|err| format!("mode-only performance write failed: {err}"))?;
        if mode_only.modes[32] != KeyMode::RapidTrigger {
            return Err("mode-only write did not set W to RapidTrigger".to_owned());
        }

        let full_perf = client
            .apply_performance_update(&PerformanceUpdate {
                key_indices: vec![32],
                mode: Some(KeyMode::RapidTriggerPro),
                rt_press_um: Some(150),
                rt_return_um: Some(150),
                top_dead_zone_um: Some(100),
                bottom_dead_zone_um: Some(100),
                rt_pro_initial_press_um: Some(800),
                ..Default::default()
            })
            .map_err(|err| format!("8-region performance write failed: {err}"))?;
        if full_perf.modes[32] != KeyMode::RapidTriggerPro
            || full_perf.rt_press_um[32] != 150
            || full_perf.rt_return_um[32] != 150
            || full_perf.top_dead_zone_um[32] != 100
            || full_perf.bottom_dead_zone_um[32] != 100
            || full_perf.rt_pro_initial_press_um[32] != 800
        {
            return Err("8-region performance readback mismatch on key 32".to_owned());
        }

        // 5. SOCD quick setup (A-D and W-S opposing overrides).
        let socd_ad = client
            .apply_socd_quick_setup(SocdQuickPair::Ad)
            .map_err(|err| format!("SOCD A-D write failed: {err}"))?;
        if socd_ad.keys[46].socd_override_code != 7 || socd_ad.keys[48].socd_override_code != 4 {
            return Err("SOCD A-D readback mismatch".to_owned());
        }
        let socd_ws = client
            .apply_socd_quick_setup(SocdQuickPair::Ws)
            .map_err(|err| format!("SOCD W-S write failed: {err}"))?;
        if socd_ws.keys[32].socd_override_code != 22 || socd_ws.keys[47].socd_override_code != 26 {
            return Err("SOCD W-S readback mismatch".to_owned());
        }

        // 6. Combo (mode 1) and DKS (mode 2) 48-byte slot writes + readback on key 1 (F1).
        let (combo_km, combo_slot) = client
            .set_combo_key(
                1,
                &ComboKeyConfig {
                    keycodes: [-8, 6, KEYCODE_EMPTY, KEYCODE_EMPTY],
                    trigger_original: true,
                },
            )
            .map_err(|err| format!("Combo write failed: {err}"))?;
        if combo_km.keys[1].bind_mode != BindMode::Combo
            || combo_slot.combo_keycodes != [-8, 6, KEYCODE_EMPTY, KEYCODE_EMPTY]
            || !combo_slot.trigger_original
        {
            return Err("Combo readback mismatch on key 1".to_owned());
        }

        let (dks_km, dks_slot) = client
            .set_dks_key(
                1,
                &DksKeyConfig {
                    actions: [
                        DksActionInput {
                            keycode: 26, // W
                            bands: [
                                DksTriggerMode::Long,
                                DksTriggerMode::Off,
                                DksTriggerMode::Off,
                                DksTriggerMode::Off,
                            ],
                        },
                        DksActionInput {
                            keycode: -7, // LShift
                            bands: [
                                DksTriggerMode::Off,
                                DksTriggerMode::Short,
                                DksTriggerMode::Off,
                                DksTriggerMode::Off,
                            ],
                        },
                        DksActionInput {
                            keycode: KEYCODE_EMPTY,
                            bands: [DksTriggerMode::Off; 4],
                        },
                        DksActionInput {
                            keycode: KEYCODE_EMPTY,
                            bands: [DksTriggerMode::Off; 4],
                        },
                    ],
                    top_travel_um: 800,
                    bottom_travel_um: 2800,
                    single_press_time: 5,
                    delay_time: 2,
                    random_delay_time: 1,
                    trigger_original: false,
                },
            )
            .map_err(|err| format!("DKS write failed: {err}"))?;
        if dks_km.keys[1].bind_mode != BindMode::Dks
            || dks_slot.top_travel_um != 800
            || dks_slot.bottom_travel_um != 2800
            || dks_slot.single_press_time != 5
            || dks_slot.delay_time != 2
            || dks_slot.random_delay_time != 1
            || dks_slot.trigger_original
            || dks_slot.dks_actions[0].keycode != 26
            || dks_slot.dks_actions[0].bands[0] != DksTriggerMode::Long
            || dks_slot.dks_actions[1].keycode != -7
            || dks_slot.dks_actions[1].bands[1] != DksTriggerMode::Short
        {
            return Err("DKS 48-byte slot readback mismatch on key 1".to_owned());
        }

        Ok(())
    })();

    let restore_result =
        client.restore_backup(&backup, BackupRestoreScope::for_backup(&backup), false);

    if let Err(err) = probe_result {
        panic!("reversible RAM probe failed (restore result: {restore_result:?}): {err}");
    }
    let restored = restore_result.expect("failed to restore schema v2 backup");
    assert_eq!(restored.keymap, orig_snapshot.keymap);
    assert_eq!(restored.performance, orig_snapshot.performance);
    assert_eq!(restored.lighting, orig_snapshot.lighting);

    // 7. Reversible profile controls: rename slot 2, toggle enable slot 2, and switch 0 <-> 1.
    let orig_profile_idx = orig_snapshot.profiles.active_index;
    let orig_slot2_name = orig_snapshot.profiles.profiles[2].name.clone();
    let orig_slot2_enabled = orig_snapshot.profiles.config3_enabled;

    let profile_probe = (|| -> Result<(), String> {
        let renamed = client
            .set_profile_name(2, "TestP3")
            .map_err(|err| format!("profile rename failed: {err}"))?;
        if renamed.profiles[2].name != "TestP3" {
            return Err("profile #3 rename readback mismatch".to_owned());
        }

        let toggled = client
            .set_profile_enabled(2, !orig_slot2_enabled)
            .map_err(|err| format!("profile #3 enable toggle failed: {err}"))?;
        if toggled.config3_enabled == orig_slot2_enabled {
            return Err("profile #3 enable toggle readback mismatch".to_owned());
        }

        let alt_idx = if orig_profile_idx == 0 { 1 } else { 0 };
        let switched = client
            .switch_profile(alt_idx)
            .map_err(|err| format!("profile switch to {alt_idx} failed: {err}"))?;
        if switched.profiles.active_index != alt_idx {
            return Err(format!(
                "expected active profile {alt_idx}, got {}",
                switched.profiles.active_index
            ));
        }

        let lighting_export = client
            .export_backup_sections(BackupRestoreScope {
                keymap: false,
                lighting: true,
                performance: false,
                advanced: false,
            })
            .map_err(|err| format!("selective export failed: {err}"))?;
        if lighting_export.available_sections()
            != (BackupRestoreScope {
                keymap: false,
                lighting: true,
                performance: false,
                advanced: false,
            })
        {
            return Err("selective export sections mismatch".to_owned());
        }
        Ok(())
    })();

    let switch_back = client.switch_profile(orig_profile_idx);
    let restore_name = client.set_profile_name(2, &orig_slot2_name);
    let restore_enable = client.set_profile_enabled(2, orig_slot2_enabled);

    if let Err(err) = profile_probe {
        panic!(
            "reversible profile probe failed (switch_back={:?}, name={:?}, enable={:?}): {err}",
            switch_back.as_ref().map(|s| s.profiles.active_index),
            restore_name.as_ref().map(|p| &p.profiles[2].name),
            restore_enable.as_ref().map(|p| p.config3_enabled),
        );
    }
    let final_snap = switch_back.expect("failed to switch back to original profile");
    assert_eq!(final_snap.profiles.active_index, orig_profile_idx);
    let final_profiles = restore_enable.expect("failed to restore profile #3 enable flag");
    let _ = restore_name.expect("failed to restore profile #3 name");
    assert_eq!(final_profiles.profiles[2].name, orig_slot2_name);
    assert_eq!(final_profiles.config3_enabled, orig_slot2_enabled);

    // 8. Reversible switch body (key 0) and auto-calibration toggle (RAM only, no flash save).
    let orig_sw0 = orig_snapshot.switches[0];
    let test_sw0 = if orig_sw0 == SwitchType::CiYuPro {
        SwitchType::Magneto
    } else {
        SwitchType::CiYuPro
    };
    let orig_auto_calib = orig_snapshot.calibration.auto_calibration_enabled;

    let sw_calib_probe = (|| -> Result<(), String> {
        let updated_sw = client
            .set_switch_bodies(&[0], test_sw0)
            .map_err(|err| format!("switch body write failed: {err}"))?;
        if updated_sw[0] != test_sw0 {
            return Err("switch body readback mismatch on key 0".to_owned());
        }

        let toggled_calib = client
            .set_auto_calibration(!orig_auto_calib, false)
            .map_err(|err| format!("auto-calibration toggle failed: {err}"))?;
        if toggled_calib.auto_calibration_enabled == orig_auto_calib {
            return Err("auto-calibration readback mismatch".to_owned());
        }
        Ok(())
    })();

    let restore_sw = client.set_switch_bodies(&[0], orig_sw0);
    let restore_calib = client.set_auto_calibration(orig_auto_calib, false);

    if let Err(err) = sw_calib_probe {
        panic!(
            "reversible switch/calib probe failed (sw={:?}, calib={:?}): {err}",
            restore_sw.as_ref().map(|s| s[0]),
            restore_calib.as_ref().map(|c| c.auto_calibration_enabled),
        );
    }
    assert_eq!(restore_sw.expect("failed to restore switch 0")[0], orig_sw0);
    assert_eq!(
        restore_calib
            .expect("failed to restore auto-calibration")
            .auto_calibration_enabled,
        orig_auto_calib
    );

    // 9. Read-only system queries: 0x1D MCU serial and 0x74 firmware edition status.
    let mcu_serial = client
        .read_hardware_serial()
        .expect("failed to read 0x1D hardware serial");
    assert_eq!(mcu_serial.len(), 32);
    assert!(mcu_serial.chars().all(|c| c.is_ascii_hexdigit()));

    let fw_status = client
        .read_firmware_status()
        .expect("failed to query 0x74 firmware status");
    assert_eq!(fw_status.current.packed, orig_snapshot.firmware.packed);

    // 10. Multi-frame Key Tester streaming (~25 Hz heartbeat burst).
    let first_frame = client
        .sample_telemetry()
        .expect("failed to read initial heartbeat telemetry frame");
    assert_eq!(first_frame.raw_adc.len(), KEY_COUNT);
    assert_eq!(first_frame.heights_um.len(), KEY_COUNT);

    let mut streamed = 1usize;
    for _ in 0..8 {
        if let Some(frame) = client
            .poll_telemetry_frame(Duration::from_millis(80))
            .expect("telemetry poll failed")
        {
            assert_eq!(frame.raw_adc.len(), KEY_COUNT);
            streamed += 1;
            if streamed >= 5 {
                break;
            }
        }
    }
    assert!(
        streamed >= 5,
        "expected >= 5 streamed telemetry frames from 0x00 burst, got {streamed}"
    );

    // 11. Manual calibration 0xFE 979-byte stream + reversible +1 ADC RAM-only bounds roundtrip.
    // Wait briefly so the 0x00 burst finishes before entering 0xFE calibration mode.
    while client
        .poll_telemetry_frame(Duration::from_millis(120))
        .expect("drain before calibration failed")
        .is_some()
    {}

    client
        .start_calibration_stream()
        .expect("failed to start 0xFE calibration stream");
    let mut cal_frames = 0usize;
    let mut retried_start = false;
    for attempt in 0..16 {
        if let Some(frame) = client
            .poll_telemetry_frame(Duration::from_millis(80))
            .expect("calibration telemetry poll failed")
            && frame.averaged
            && frame.raw_adc.len() == KEY_COUNT
        {
            cal_frames += 1;
            if cal_frames >= 3 {
                break;
            }
        } else if cal_frames == 0 && !retried_start && attempt >= 3 {
            // Firmware occasionally drops the first 0xFE 01 immediately after a 0x00 burst drains.
            retried_start = true;
            client
                .start_calibration_stream()
                .expect("failed to retry 0xFE calibration stream");
        }
    }
    client
        .stop_calibration_stream()
        .expect("failed to stop 0xFE calibration stream");
    assert!(
        cal_frames >= 3,
        "expected >= 3 live 979-byte 0xFD calibration frames, got {cal_frames}"
    );

    let orig_top = orig_snapshot.calibration.top_adc.clone();
    let orig_bot = orig_snapshot.calibration.bottom_adc.clone();
    let mut mut_top = orig_top.clone();
    let mut mut_bot = orig_bot.clone();
    mut_top[0] = mut_top[0].saturating_add(1);
    mut_bot[0] = mut_bot[0].saturating_add(1);

    let cal_write_probe = (|| -> Result<(), String> {
        let written = client
            .write_calibration_bounds(&mut_top, &mut_bot, false)
            .map_err(|err| format!("calibration bounds write failed: {err}"))?;
        if written.top_adc[0] != mut_top[0] || written.bottom_adc[0] != mut_bot[0] {
            return Err("calibration bounds readback mismatch".to_owned());
        }
        Ok(())
    })();
    let restore_bounds = client.write_calibration_bounds(&orig_top, &orig_bot, false);
    if let Err(err) = cal_write_probe {
        panic!("reversible calibration bounds probe failed (restore={restore_bounds:?}): {err}");
    }
    let restored_cal = restore_bounds.expect("failed to restore original calibration bounds");
    assert_eq!(restored_cal.top_adc, orig_top);
    assert_eq!(restored_cal.bottom_adc, orig_bot);

    client.disconnect();
    assert!(!client.is_connected());
}
