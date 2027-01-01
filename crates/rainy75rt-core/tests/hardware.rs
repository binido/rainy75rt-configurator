use rainy75rt_core::{
    KEY_COUNT, PRODUCT_ID, PROFILE_COUNT, Rainy75RtClient, USAGE_ID, USAGE_PAGE, VENDOR_ID,
    enumerate_devices,
};

/// Connected Rainy 75 RT is discovered on its vendor HID interface and returns a valid read-only snapshot.
#[test]
fn physical_device_detect_and_read_snapshot() {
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

    let snapshot = client
        .read_full_snapshot()
        .expect("failed to read configuration snapshot");
    assert!(snapshot.firmware.packed > 0);
    assert_eq!(snapshot.profiles.profiles.len(), PROFILE_COUNT);
    assert_eq!(snapshot.keymap.keys.len(), KEY_COUNT);
    assert_eq!(snapshot.performance.modes.len(), KEY_COUNT);
    assert_eq!(snapshot.switches.len(), KEY_COUNT);
    assert_eq!(snapshot.lighting.per_key.len(), KEY_COUNT);
    assert_eq!(snapshot.calibration.top_adc.len(), KEY_COUNT);
    assert_eq!(snapshot.calibration.bottom_adc.len(), KEY_COUNT);

    let telemetry = client
        .sample_telemetry()
        .expect("failed to read heartbeat telemetry frame");
    assert_eq!(telemetry.raw_adc.len(), KEY_COUNT);
    assert_eq!(telemetry.heights_um.len(), KEY_COUNT);

    client.disconnect();
    assert!(!client.is_connected());
}
