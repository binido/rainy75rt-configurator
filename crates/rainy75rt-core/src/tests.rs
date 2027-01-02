use std::collections::VecDeque;
use std::time::Duration;

use crate::backup::{
    AdvancedBackupRegions, BACKUP_SCHEMA_VERSION, BackupRegions, BackupRestoreScope, ConfigBackup,
    ImportOptions, PerformanceBackupRegions,
};
use crate::calibration::CalibrationAccumulator;
use crate::client::{ClientConfig, Rainy75RtClient};
use crate::error::{Error, TransportError};
use crate::keycodes::{is_supported_keycode, supported_keycodes};
use crate::model::{
    BindMode, CalibrationConfig, CalibrationDirection, ComboKeyConfig, DksActionInput,
    DksKeyConfig, DksTriggerMode, DynamicEffect, FirmwareEdition, KeyLayer, KeyMode, KeyRgb,
    LedMode, LightingGlobalUpdate, PerformanceConfig, PerformanceUpdate, RgbColor, SocdQuickPair,
    SwitchType,
};
use crate::protocol::crc::crc16_modbus;
use crate::protocol::frame::{
    InboundFrame, decode_input_report, encode_calibration_request, encode_firmware_status_request,
    encode_heartbeat_request, encode_profile_switch_request, encode_read_request,
    encode_reboot_request, encode_save_request, encode_serial_request, encode_write_request,
};
use crate::protocol::memory::{
    ADDR_CONFIG_SWITCH_3, ADDR_LIGHT_BRIGHTNESS, ADDR_LIGHT_HUE, ADDR_LIGHT_MODE,
    ADDR_LIGHT_SLEEP_TIME, ADDR_RGB_ENABLE, REGION_AUTO_CALIB_ENABLE, REGION_BOT_VALUE,
    REGION_CURRENT_CONFIG, REGION_FIRMWARE_VERSION, REGION_KEY_BIND_MODE, REGION_KEY_BODY,
    REGION_KEY_BOTTOM_DEAD, REGION_KEY_CONFIG_NAME, REGION_KEY_DYNAMIC, REGION_KEY_MAP,
    REGION_KEY_MAP_COVER, REGION_KEY_MAP_FN, REGION_KEY_NORMAL_PRESS, REGION_KEY_NORMAL_RETURN,
    REGION_KEY_PRESS, REGION_KEY_PRESS_PRO, REGION_KEY_PROPERTY, REGION_KEY_RETURN, REGION_KEY_RGB,
    REGION_KEY_RGB_MODE, REGION_KEY_RGB_PUBLIC, REGION_KEY_TOP_DEAD, REGION_TACTILE_LIGHT,
    REGION_TOP_VALUE, build_game_preset, compute_travel_percent, decode_advanced_key_slot,
    decode_calibration_config, decode_firmware_version, decode_keymap_config,
    decode_lighting_config, decode_performance_config, decode_profile_state, decode_switch_bodies,
    encode_combo_slot_parts, encode_dks_slot, encode_per_key_lighting, encode_performance_regions,
    encode_profile_name, encode_switch_bodies, fixed_switch_presets, game_presets,
    key_slot_address, primary_led_for_key, profile_enable_address, profile_name_address,
    socd_slot_address, validate_normal_ordering,
};
use crate::protocol::{
    FRAME_END, FRAME_START, KEY_COUNT, KEYCODE_A, KEYCODE_D, KEYCODE_EMPTY, KEYCODE_S, KEYCODE_W,
    LED_COUNT, OPCODE_CALIBRATION, OPCODE_CONFIG_CHANGE, OPCODE_FW_STATUS, OPCODE_READ,
    OPCODE_REBOOT, OPCODE_SAVE, OPCODE_SERIAL, OPCODE_TELEMETRY, OPCODE_WRITE, PRODUCT_ID,
    REPORT_SIZE, SERIAL_FRAME_LEN, SOCD_INDEX_A, SOCD_INDEX_D, SOCD_INDEX_S, SOCD_INDEX_W,
    TELEMETRY_979_LEN, TELEMETRY_1001_LEN, VENDOR_ID,
};
use crate::transport::HidTransport;

type ReadOutcome = Result<Option<[u8; REPORT_SIZE]>, TransportError>;

struct MockTransport {
    writes: Vec<[u8; REPORT_SIZE]>,
    write_errors: VecDeque<Result<(), TransportError>>,
    reads: VecDeque<ReadOutcome>,
    closed: bool,
}

impl MockTransport {
    fn new(reads: Vec<ReadOutcome>) -> Self {
        Self {
            writes: Vec::new(),
            write_errors: VecDeque::new(),
            reads: reads.into(),
            closed: false,
        }
    }

    fn with_write_results(
        write_errors: Vec<Result<(), TransportError>>,
        reads: Vec<ReadOutcome>,
    ) -> Self {
        Self {
            writes: Vec::new(),
            write_errors: write_errors.into(),
            reads: reads.into(),
            closed: false,
        }
    }
}

impl HidTransport for MockTransport {
    fn write_report(&mut self, report: &[u8; REPORT_SIZE]) -> Result<(), TransportError> {
        if self.closed {
            return Err(TransportError::Closed);
        }
        self.writes.push(*report);
        if let Some(res) = self.write_errors.pop_front() {
            return res;
        }
        Ok(())
    }

    fn read_report_timeout(
        &mut self,
        _timeout: Duration,
    ) -> Result<Option<[u8; REPORT_SIZE]>, TransportError> {
        if self.closed {
            return Err(TransportError::Closed);
        }
        self.reads.pop_front().unwrap_or(Ok(None))
    }

    fn close(&mut self) {
        self.closed = true;
    }
}

fn fast_config() -> ClientConfig {
    ClientConfig {
        read_timeout: Duration::from_millis(25),
        write_timeout: Duration::from_millis(25),
        save_settle_delay: Duration::ZERO,
        profile_switch_timeout: Duration::from_millis(25),
        telemetry_timeout: Duration::from_millis(25),
        close_settle_delay: Duration::ZERO,
        telemetry_drain_idle: Duration::ZERO,
        telemetry_drain_max: Duration::ZERO,
        max_attempts: 3,
        retry_delay: Duration::ZERO,
    }
}

fn build_read_response(address: u32, payload: &[u8]) -> [u8; REPORT_SIZE] {
    let mut report = [0u8; REPORT_SIZE];
    let plen = 13 + payload.len();
    report[0] = FRAME_START;
    report[1] = OPCODE_READ;
    report[2..4].copy_from_slice(&(plen as u16).to_le_bytes());
    report[4..8].copy_from_slice(&address.to_le_bytes());
    report[8..10].copy_from_slice(&(payload.len() as u16).to_be_bytes());
    report[10..10 + payload.len()].copy_from_slice(payload);
    let crc = crc16_modbus(&report[..plen - 3]);
    report[plen - 3..plen - 1].copy_from_slice(&crc.to_le_bytes());
    report[plen - 1] = FRAME_END;
    report
}

fn build_short_ack(opcode: u8) -> [u8; REPORT_SIZE] {
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = opcode;
    report[2] = 0x05;
    report[3] = 0x00;
    report[4] = FRAME_END;
    report
}

fn build_telemetry_report(raw_adc_base: u16, height_base: u16) -> [u8; REPORT_SIZE] {
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_TELEMETRY;
    report[2..4].copy_from_slice(&(TELEMETRY_1001_LEN as u16).to_le_bytes());
    for i in 0..KEY_COUNT {
        let r_off = 4 + i * 2;
        let h_off = 4 + KEY_COUNT * 2 + i * 2;
        report[r_off..r_off + 2].copy_from_slice(&(raw_adc_base + i as u16).to_le_bytes());
        report[h_off..h_off + 2].copy_from_slice(&(height_base + i as u16).to_le_bytes());
    }
    let crc = crc16_modbus(&report[..TELEMETRY_1001_LEN - 3]);
    report[TELEMETRY_1001_LEN - 3..TELEMETRY_1001_LEN - 1].copy_from_slice(&crc.to_le_bytes());
    report[TELEMETRY_1001_LEN - 1] = FRAME_END;
    report
}

fn build_config_change_report(profile_index: u8) -> [u8; REPORT_SIZE] {
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_CONFIG_CHANGE;
    report[2..4].copy_from_slice(&6u16.to_le_bytes());
    report[4] = profile_index;
    report[5] = FRAME_END;
    report
}

/// Standard CRC-16/MODBUS check value and captured hardware frames match expected checksums.
#[test]
fn crc16_modbus_matches_standard_and_hardware_vectors() {
    let cases: &[(&str, &[u8], u16)] = &[
        ("standard check", b"123456789", 0x4B37),
        (
            "firmwareVersion capture",
            &[
                0xBE, 0x04, 0x11, 0x00, 0xE8, 0x01, 0x07, 0x80, 0x00, 0x04, 0x2B, 0x00, 0x00, 0x00,
            ],
            0x2197,
        ),
        (
            "currentConfig capture",
            &[
                0xBE, 0x04, 0x19, 0x00, 0xF0, 0x01, 0x07, 0x80, 0x00, 0x0C, 0x01, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            ],
            0x8998,
        ),
        (
            "tactile_light capture",
            &[
                0xBE, 0x04, 0x0E, 0x00, 0x8A, 0x0B, 0x08, 0x80, 0x00, 0x01, 0x00,
            ],
            0x598A,
        ),
        (
            "key_dynamic capture",
            &[
                0xBE, 0x04, 0x12, 0x00, 0x78, 0x0B, 0x08, 0x80, 0x00, 0x05, 0x55, 0x90, 0xFF, 0x1E,
                0x1A,
            ],
            0x3F45,
        ),
        (
            "key_Rgb_public capture",
            &[
                0xBE, 0x04, 0x16, 0x00, 0x80, 0x0B, 0x08, 0x80, 0x00, 0x09, 0x01, 0x01, 0x01, 0x01,
                0x00, 0x00, 0x00, 0x00, 0x01,
            ],
            0x7DDC,
        ),
    ];

    for &(label, input, expected) in cases {
        assert_eq!(crc16_modbus(input), expected, "vector failed: {label}");
    }
}

/// Read, write, save, and heartbeat encoders produce exact wire bytes zero-padded to 1024 bytes.
#[test]
fn frame_encoders_match_confirmed_wire_format() {
    let fw_req = encode_read_request(REGION_FIRMWARE_VERSION.address, 4).unwrap();
    assert_eq!(
        &fw_req[..11],
        &[
            0xBE, 0x04, 0x0B, 0x00, 0xE8, 0x01, 0x07, 0x80, 0x00, 0x04, 0xED
        ]
    );
    assert!(fw_req[11..].iter().all(|&b| b == 0));

    let km_req = encode_read_request(REGION_KEY_MAP.address, 162).unwrap();
    assert_eq!(
        &km_req[..11],
        &[
            0xBE, 0x04, 0x0B, 0x00, 0x44, 0x01, 0x08, 0x80, 0x00, 0xA2, 0xED
        ]
    );

    let write_req = encode_write_request(REGION_KEY_MAP.address, &[0x29, 0x00]).unwrap();
    assert_eq!(
        &write_req[..15],
        &[
            0xBE, 0x03, 0x0F, 0x00, 0x44, 0x01, 0x08, 0x80, 0x00, 0x02, 0x29, 0x00, 0x5B, 0x5A,
            0xED
        ]
    );
    assert!(write_req[15..].iter().all(|&b| b == 0));

    let save_req = encode_save_request();
    assert_eq!(&save_req[..5], &[0xBE, 0x02, 0x05, 0x00, 0xED]);
    assert!(save_req[5..].iter().all(|&b| b == 0));

    let hb_req = encode_heartbeat_request();
    assert_eq!(&hb_req[..5], &[0xBE, 0x00, 0x05, 0x00, 0xED]);
    assert!(hb_req[5..].iter().all(|&b| b == 0));
}

/// Read and write encoders reject empty or oversized payload lengths.
#[test]
fn frame_encoders_reject_invalid_lengths() {
    assert!(matches!(
        encode_read_request(REGION_FIRMWARE_VERSION.address, 0),
        Err(Error::InvalidParameter(_))
    ));
    assert!(matches!(
        encode_read_request(REGION_FIRMWARE_VERSION.address, 1012),
        Err(Error::InvalidParameter(_))
    ));
    assert!(matches!(
        encode_write_request(ADDR_LIGHT_HUE, &[]),
        Err(Error::InvalidParameter(_))
    ));
    assert!(matches!(
        encode_write_request(ADDR_LIGHT_HUE, &[0u8; 1012]),
        Err(Error::InvalidParameter(_))
    ));
}

/// Decoder accepts valid read response, write/save ack, telemetry, and config-change reports.
#[test]
fn decode_input_report_accepts_valid_frames() {
    let read_report = build_read_response(0x8007_01E8, &[43, 0, 0, 0]);
    assert_eq!(
        decode_input_report(&read_report),
        Ok(InboundFrame::ReadResponse {
            opcode: OPCODE_READ,
            address: 0x8007_01E8,
            payload: vec![43, 0, 0, 0],
        })
    );

    assert_eq!(
        decode_input_report(&build_short_ack(OPCODE_WRITE)),
        Ok(InboundFrame::WriteAck)
    );
    assert_eq!(
        decode_input_report(&build_short_ack(OPCODE_SAVE)),
        Ok(InboundFrame::SaveAck)
    );

    let telem_report = build_telemetry_report(30_000, 10);
    match decode_input_report(&telem_report).unwrap() {
        InboundFrame::Telemetry(frame) => {
            assert_eq!(frame.raw_adc.len(), KEY_COUNT);
            assert_eq!(frame.heights_um.len(), KEY_COUNT);
            assert_eq!(frame.raw_adc[0], 30_000);
            assert_eq!(frame.raw_adc[80], 30_080);
            assert_eq!(frame.heights_um[0], 10);
            assert_eq!(frame.heights_um[80], 90);
        }
        other => panic!("expected telemetry frame, got {other:?}"),
    }

    let cfg_report = build_config_change_report(2);
    assert_eq!(
        decode_input_report(&cfg_report),
        Ok(InboundFrame::ConfigChanged { profile_index: 2 })
    );
}

/// Decoder rejects truncated, bad-marker, bad-length, bad-CRC, and unknown-opcode reports.
#[test]
fn decode_input_report_rejects_malformed_and_corrupt_frames() {
    assert!(matches!(
        decode_input_report(&[0xBE, 0x04, 0x11]),
        Err(Error::InvalidFrame(_))
    ));

    let mut bad_start = build_read_response(0x8007_01E8, &[43, 0, 0, 0]);
    bad_start[0] = 0xAA;
    assert!(matches!(
        decode_input_report(&bad_start),
        Err(Error::InvalidFrame(_))
    ));

    let mut bad_end = build_read_response(0x8007_01E8, &[43, 0, 0, 0]);
    bad_end[16] = 0x00;
    assert!(matches!(
        decode_input_report(&bad_end),
        Err(Error::InvalidFrame(_))
    ));

    let mut bad_write_ack = build_short_ack(OPCODE_WRITE);
    bad_write_ack[4] = 0x00;
    assert!(matches!(
        decode_input_report(&bad_write_ack),
        Err(Error::InvalidFrame(_))
    ));

    let mut bad_crc = build_read_response(0x8007_01E8, &[43, 0, 0, 0]);
    bad_crc[10] ^= 0x01;
    assert!(matches!(
        decode_input_report(&bad_crc),
        Err(Error::ChecksumMismatch { .. })
    ));

    let mut mismatch_len = build_read_response(0x8007_01E8, &[43, 0, 0, 0]);
    mismatch_len[9] = 0x05;
    let fixed_crc = crc16_modbus(&mismatch_len[..14]);
    mismatch_len[14..16].copy_from_slice(&fixed_crc.to_le_bytes());
    assert!(matches!(
        decode_input_report(&mismatch_len),
        Err(Error::InvalidFrame(_))
    ));

    let mut unknown_op = [0u8; REPORT_SIZE];
    unknown_op[0] = FRAME_START;
    unknown_op[1] = 0x77;
    unknown_op[2..4].copy_from_slice(&6u16.to_le_bytes());
    unknown_op[5] = FRAME_END;
    assert!(matches!(
        decode_input_report(&unknown_op),
        Err(Error::UnexpectedResponse(_))
    ));
}

/// Client skips interleaved telemetry and config notifications until the matching read arrives.
#[test]
fn client_demultiplexes_interleaved_telemetry_and_retries_corrupt_frames() {
    let mut corrupt = build_read_response(REGION_FIRMWARE_VERSION.address, &[43, 0, 0, 0]);
    corrupt[10] ^= 0xFF;

    let transport = MockTransport::new(vec![
        Ok(Some(build_telemetry_report(30_400, 0))),
        Ok(Some(build_config_change_report(1))),
        Ok(Some(corrupt)),
        Ok(Some(build_read_response(
            REGION_FIRMWARE_VERSION.address,
            &[43, 0, 0, 0],
        ))),
    ]);

    let mut client = Rainy75RtClient::new(transport, fast_config());
    let fw = client.read_firmware_version().unwrap();
    assert_eq!(fw.display, "v0.0.43");
    assert!(fw.update_available);
    assert!(client.is_connected());
}

/// Client reports Timeout after exhausting configured retry attempts.
#[test]
fn client_times_out_after_max_attempts() {
    let transport = MockTransport::new(vec![Ok(None), Ok(None), Ok(None)]);
    let mut client = Rainy75RtClient::new(transport, fast_config());

    let err = client.read_firmware_version().unwrap_err();
    assert_eq!(
        err,
        Error::Timeout {
            attempts: 3,
            timeout_ms: 25,
        }
    );
    assert!(client.is_connected());
}

/// Unexpected disconnect closes the client and rejects subsequent operations with NotConnected.
#[test]
fn client_marks_disconnected_on_unexpected_disconnect() {
    let transport = MockTransport::with_write_results(
        vec![Ok(())],
        vec![Err(TransportError::Disconnected("ENODEV".to_owned()))],
    );
    let mut client = Rainy75RtClient::new(transport, fast_config());

    assert!(matches!(
        client.read_firmware_version(),
        Err(Error::DeviceDisconnected(_))
    ));
    assert!(!client.is_connected());
    assert_eq!(client.read_firmware_version(), Err(Error::NotConnected));
}

/// Permission errors during transport writes surface as PermissionDenied.
#[test]
fn client_surfaces_permission_error_on_write() {
    let transport = MockTransport::with_write_results(
        vec![Err(TransportError::PermissionDenied("EACCES".to_owned()))],
        vec![],
    );
    let mut client = Rainy75RtClient::new(transport, fast_config());

    assert!(matches!(
        client.read_firmware_version(),
        Err(Error::PermissionDenied(_))
    ));
}

/// Heartbeat telemetry sample returns the first valid telemetry frame and ignores read frames.
#[test]
fn client_samples_heartbeat_telemetry() {
    let transport = MockTransport::new(vec![
        Ok(Some(build_read_response(
            REGION_FIRMWARE_VERSION.address,
            &[43, 0, 0, 0],
        ))),
        Ok(Some(build_telemetry_report(30_500, 12))),
    ]);
    let mut client = Rainy75RtClient::new(transport, fast_config());

    let frame = client.sample_telemetry().unwrap();
    assert_eq!(frame.raw_adc[0], 30_500);
    assert_eq!(frame.heights_um[0], 12);
}

/// Keymap writes enforce FnFixedKeys, reject absent macro codes, and verify readback.
#[test]
fn key_mapping_writes_enforce_guards_and_verify_readback() {
    assert!(!is_supported_keycode(151)); // macro M1 absent on RT
    assert!(!is_supported_keycode(325)); // board LED absent on RT
    assert!(supported_keycodes().len() > 140);

    // Fixed Fn key index 0 (Esc) is rejected before any HID write.
    assert!(matches!(
        key_slot_address(KeyLayer::Fn, 0),
        Err(Error::InvalidParameter(_))
    ));
    // Main layer index 0 is allowed.
    assert_eq!(
        key_slot_address(KeyLayer::Main, 0).unwrap(),
        REGION_KEY_MAP.address
    );

    let u16_fill =
        |val: i16| -> Vec<u8> { (0..KEY_COUNT).flat_map(|_| val.to_le_bytes()).collect() };
    let target_addr = REGION_KEY_MAP_FN.address + 3 * 2; // F3 on Fn layer (index 3)
    let encoded_vol_up = 201i16.to_le_bytes();
    let mut fn_updated = u16_fill(KEYCODE_EMPTY);
    fn_updated[6..8].copy_from_slice(&encoded_vol_up);

    let transport = MockTransport::new(vec![
        Ok(Some(build_telemetry_report(30_400, 0))), // interleaved telemetry skipped
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(target_addr, &encoded_vol_up))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP.address,
            &u16_fill(41),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_FN.address,
            &fn_updated,
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_COVER.address,
            &u16_fill(KEYCODE_EMPTY),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_BIND_MODE.address,
            &[0u8; KEY_COUNT],
        ))),
    ]);

    let mut client = Rainy75RtClient::new(transport, fast_config());
    assert!(matches!(
        client.set_key_mapping(KeyLayer::Fn, 0, 201),
        Err(Error::InvalidParameter(_))
    ));
    assert!(matches!(
        client.set_key_mapping(KeyLayer::Main, 3, 151),
        Err(Error::InvalidParameter(_))
    ));

    let km = client.set_key_mapping(KeyLayer::Fn, 3, 201).unwrap();
    assert_eq!(km.keys[3].fn_code, 201);
    assert_eq!(km.keys[3].fn_label, "Vol+");
}

/// Global lighting updates validate bounds before writing and verify each written field.
#[test]
fn lighting_global_update_validates_bounds_and_verifies_readback() {
    let transport = MockTransport::new(vec![
        // enabled
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(ADDR_RGB_ENABLE, &[1]))),
        // effect option 21 -> raw 85
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(ADDR_LIGHT_MODE, &[85]))),
        // hue 120
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(ADDR_LIGHT_HUE, &[120]))),
        // brightness 10
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(ADDR_LIGHT_BRIGHTNESS, &[10]))),
        // sleep timeout 300s
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            ADDR_LIGHT_SLEEP_TIME,
            &300u32.to_le_bytes(),
        ))),
        // Final read_lighting_config()
        Ok(Some(build_read_response(
            REGION_KEY_RGB.address,
            &[0xFFu8; LED_COUNT * 3],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_RGB_MODE.address,
            &[0u8; LED_COUNT],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_RGB_PUBLIC.address,
            &[1, 1, 1, 1, 0x2C, 0x01, 0, 0, 1],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_DYNAMIC.address,
            &[85, 120, 255, 10, 26],
        ))),
        Ok(Some(build_read_response(
            REGION_TACTILE_LIGHT.address,
            &[0],
        ))),
    ]);

    let mut client = Rainy75RtClient::new(transport, fast_config());

    // Reject brightness > 40 before writing.
    let bad_brightness = LightingGlobalUpdate {
        brightness: Some(41),
        ..Default::default()
    };
    assert!(matches!(
        client.apply_lighting_global_update(&bad_brightness),
        Err(Error::InvalidParameter(_))
    ));

    // Reject unknown effect option ID before writing.
    let bad_effect = LightingGlobalUpdate {
        effect_option_id: Some(99),
        ..Default::default()
    };
    assert!(matches!(
        client.apply_lighting_global_update(&bad_effect),
        Err(Error::InvalidParameter(_))
    ));

    // Reject invalid sleep timeout before writing.
    let bad_sleep = LightingGlobalUpdate {
        sleep_timeout_secs: Some(45),
        ..Default::default()
    };
    assert!(matches!(
        client.apply_lighting_global_update(&bad_sleep),
        Err(Error::InvalidParameter(_))
    ));

    let valid = LightingGlobalUpdate {
        enabled: Some(true),
        effect_option_id: Some(21),
        hue: Some(120),
        brightness: Some(10),
        sleep_timeout_secs: Some(300),
        ..Default::default()
    };
    let light = client.apply_lighting_global_update(&valid).unwrap();
    assert!(light.enabled);
    assert_eq!(light.hue, 120);
    assert_eq!(light.brightness, 10);
    assert_eq!(light.sleep_timeout_secs, 300);
}

/// Per-key lighting encoder maps key 0 to LED 14 and broadcasts spacebar key 75 across LEDs 75..=79.
#[test]
fn per_key_lighting_encoder_maps_serpentine_and_spacebar_leds() {
    let mut keys = (0..KEY_COUNT)
        .map(|i| KeyRgb {
            key_index: i as u8,
            mode: LedMode::Dynamic,
            color: RgbColor { r: 0, g: 0, b: 0 },
        })
        .collect::<Vec<_>>();
    keys[0].mode = LedMode::Static;
    keys[0].color = RgbColor {
        r: 12,
        g: 34,
        b: 56,
    };
    keys[75].mode = LedMode::Static;
    keys[75].color = RgbColor {
        r: 200,
        g: 100,
        b: 50,
    };

    let (rgb_buf, mode_buf) = encode_per_key_lighting(&keys).unwrap();
    assert_eq!(&rgb_buf[14 * 3..14 * 3 + 3], &[12, 34, 56]);
    assert_eq!(mode_buf[14], 1);
    for led in 75..=79 {
        assert_eq!(&rgb_buf[led * 3..led * 3 + 3], &[200, 100, 50]);
        assert_eq!(mode_buf[led], 1);
    }
}

/// Save command transmits 0x02 once and confirms keyboard responsiveness via firmware read.
#[test]
fn save_to_flash_sends_single_save_and_verifies_liveness() {
    let transport = MockTransport::new(vec![Ok(Some(build_read_response(
        REGION_FIRMWARE_VERSION.address,
        &[43, 0, 0, 0],
    )))]);
    let mut client = Rainy75RtClient::new(transport, fast_config());
    client.save_to_flash().unwrap();
}

/// Readback mismatch after a write returns UnexpectedResponse instead of silently succeeding.
#[test]
fn write_verification_fails_on_readback_mismatch() {
    let transport = MockTransport::new(vec![
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(ADDR_LIGHT_HUE, &[99]))), // wrote 120, read back 99
    ]);
    let mut client = Rainy75RtClient::new(transport, fast_config());
    let update = LightingGlobalUpdate {
        hue: Some(120),
        ..Default::default()
    };
    assert!(matches!(
        client.apply_lighting_global_update(&update),
        Err(Error::UnexpectedResponse(_))
    ));
}

/// Backup validation accepts schema v1 and v2 and rejects wrong PIDs, missing sections, and bad sizes.
#[test]
fn backup_validation_rejects_incompatible_files() {
    let valid_v2 = ConfigBackup {
        schema_version: BACKUP_SCHEMA_VERSION,
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID,
        firmware_packed: 43,
        firmware_display: "v0.0.43".to_owned(),
        active_profile_index: 1,
        active_profile_name: "Windows".to_owned(),
        regions: BackupRegions {
            key_map: vec![0; KEY_COUNT * 2],
            key_map_fn: vec![0; KEY_COUNT * 2],
            key_rgb: vec![0; LED_COUNT * 3],
            key_rgb_mode: vec![0; LED_COUNT],
            key_rgb_public: vec![0; 9],
            key_dynamic: vec![0; 5],
            tactile_light: vec![0; 1],
            performance: Some(PerformanceBackupRegions {
                key_property: vec![0; KEY_COUNT],
                key_normal_press: vec![0; KEY_COUNT * 2],
                key_normal_return: vec![0; KEY_COUNT * 2],
                key_press: vec![0; KEY_COUNT * 2],
                key_return: vec![0; KEY_COUNT * 2],
                key_top_dead: vec![0; KEY_COUNT * 2],
                key_bottom_dead: vec![0; KEY_COUNT * 2],
                key_press_pro: vec![0; KEY_COUNT * 2],
            }),
            advanced: Some(AdvancedBackupRegions {
                key_map_cover: vec![0; KEY_COUNT * 2],
                key_bind_mode: vec![0; KEY_COUNT],
                bind_slots: vec![],
            }),
        },
    };
    valid_v2.validate().unwrap();

    // Schema v1 backups remain valid without performance/advanced regions.
    let mut valid_v1 = valid_v2.clone();
    valid_v1.schema_version = 1;
    valid_v1.regions.performance = None;
    valid_v1.regions.advanced = None;
    valid_v1.validate().unwrap();
    assert_eq!(
        BackupRestoreScope::for_backup(&valid_v1),
        BackupRestoreScope {
            keymap: true,
            lighting: true,
            performance: false,
            advanced: false,
        }
    );

    let mut wrong_pid = valid_v2.clone();
    wrong_pid.product_id = 0x5055;
    assert!(matches!(
        wrong_pid.validate(),
        Err(Error::InvalidParameter(_))
    ));

    let mut wrong_len = valid_v2.clone();
    wrong_len.regions.key_dynamic.pop();
    assert!(matches!(
        wrong_len.validate(),
        Err(Error::InvalidParameter(_))
    ));

    // Selective schema v2 backup with only lighting is valid, while an empty v2 backup fails.
    let mut lighting_only_v2 = valid_v2.clone();
    lighting_only_v2.regions.key_map.clear();
    lighting_only_v2.regions.key_map_fn.clear();
    lighting_only_v2.regions.performance = None;
    lighting_only_v2.regions.advanced = None;
    lighting_only_v2.validate().unwrap();
    assert_eq!(
        lighting_only_v2.available_sections(),
        BackupRestoreScope {
            keymap: false,
            lighting: true,
            performance: false,
            advanced: false,
        }
    );

    let mut empty_v2 = valid_v2.clone();
    empty_v2.regions = BackupRegions::default();
    assert!(matches!(
        empty_v2.validate(),
        Err(Error::InvalidParameter(_))
    ));

    // Restoring with empty scope or requesting absent v1 sections fails before any HID I/O.
    let mut client = Rainy75RtClient::new(MockTransport::new(vec![]), fast_config());
    assert!(matches!(
        client.restore_backup(
            &valid_v2,
            BackupRestoreScope {
                keymap: false,
                lighting: false,
                performance: false,
                advanced: false,
            },
            false,
        ),
        Err(Error::InvalidParameter(_))
    ));
    assert!(matches!(
        client.restore_backup(
            &valid_v1,
            BackupRestoreScope {
                keymap: false,
                lighting: false,
                performance: true,
                advanced: false,
            },
            false,
        ),
        Err(Error::InvalidParameter(_))
    ));
}

/// Configuration decoders accurately convert firmware, profiles, keymaps, performance, lighting, and calibration.
#[test]
fn configuration_decoders_convert_live_hardware_values() {
    let fw = decode_firmware_version(&[43, 0, 0, 0]).unwrap();
    assert_eq!(fw.major, 0);
    assert_eq!(fw.minor, 0);
    assert_eq!(fw.patch, 43);
    assert_eq!(fw.packed, 43);
    assert!(fw.update_available);

    let mut names = vec![0u8; 256];
    names[0..3].copy_from_slice(b"Mac");
    names[64..71].copy_from_slice(b"Windows");
    let profiles = decode_profile_state(&[1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], &names).unwrap();
    assert_eq!(profiles.active_index, 1);
    assert!(!profiles.config3_enabled);
    assert!(profiles.config4_enabled);
    assert_eq!(profiles.profiles[0].name, "Mac");
    assert_eq!(profiles.profiles[1].name, "Windows");
    assert!(profiles.profiles[1].active);
    assert!(!profiles.profiles[2].enabled);
    assert!(profiles.profiles[3].enabled);

    let mut main_map = vec![0u8; KEY_COUNT * 2];
    main_map[0..2].copy_from_slice(&41i16.to_le_bytes()); // Esc
    main_map[59 * 2..59 * 2 + 2].copy_from_slice(&(-7i16).to_le_bytes()); // LShift
    let mut fn_map = vec![0u8; KEY_COUNT * 2];
    for i in 0..KEY_COUNT {
        fn_map[i * 2..i * 2 + 2].copy_from_slice(&1000i16.to_le_bytes());
    }
    fn_map[0..2].copy_from_slice(&319i16.to_le_bytes()); // 5sReset
    let socd_map = fn_map.clone();
    let mut bind_modes = vec![0u8; KEY_COUNT];
    bind_modes[1] = 1;
    bind_modes[2] = 2;

    let km = decode_keymap_config(&main_map, &fn_map, &socd_map, &bind_modes).unwrap();
    assert_eq!(km.keys[0].main_label, "Esc");
    assert_eq!(km.keys[0].fn_label, "5sReset");
    assert!(km.keys[0].fn_fixed);
    assert_eq!(km.keys[59].main_code, -7);
    assert_eq!(km.keys[59].main_label, "LShift");
    assert_eq!(km.keys[1].bind_mode, BindMode::Combo);
    assert_eq!(km.keys[2].bind_mode, BindMode::Dks);

    let mut prop = vec![0u8; KEY_COUNT];
    prop[32] = 1; // W -> RT
    prop[46] = 2; // A -> RT-Pro
    let u16_region = |val: u16| -> Vec<u8> {
        (0..KEY_COUNT)
            .flat_map(|_| val.to_le_bytes())
            .collect::<Vec<_>>()
    };
    let perf = decode_performance_config(
        &prop,
        &u16_region(1600),
        &u16_region(800),
        &u16_region(50),
        &u16_region(30),
        &u16_region(1000),
        &u16_region(0),
        &u16_region(1000),
    )
    .unwrap();
    assert_eq!(perf.modes[0], KeyMode::Normal);
    assert_eq!(perf.modes[32], KeyMode::RapidTrigger);
    assert_eq!(perf.modes[46], KeyMode::RapidTriggerPro);
    assert_eq!(perf.normal_press_um[0], 1600);
    assert_eq!(perf.rt_press_um[32], 50);

    let switches = decode_switch_bodies(&u16_region(1)).unwrap();
    assert_eq!(switches[0], SwitchType::Magneto);
    assert_eq!(switches[0].travel_um(), Some(3375));

    let mut rgb = vec![0xFFu8; LED_COUNT * 3];
    // Key 0 maps to LED 14 (serpentine row 0); spacebar key 75 maps to middle LED 77.
    rgb[14 * 3..14 * 3 + 3].copy_from_slice(&[10, 20, 30]);
    rgb[77 * 3..77 * 3 + 3].copy_from_slice(&[40, 50, 60]);
    let mut rgb_mode = vec![0u8; LED_COUNT];
    rgb_mode[14] = 1;
    let lighting = decode_lighting_config(
        &rgb,
        &rgb_mode,
        &[1, 1, 1, 1, 0x2C, 0x01, 0, 0, 1], // 300s sleep
        &[85, 144, 255, 30, 26],
        &[0],
    )
    .unwrap();
    assert!(lighting.enabled);
    assert_eq!(lighting.sleep_timeout_secs, 300);
    assert_eq!(
        lighting.effect,
        DynamicEffect {
            raw_byte: 85,
            option_id: Some(21),
            name: "RGB Marquee".to_owned(),
        }
    );
    assert_eq!(primary_led_for_key(0), Some(14));
    assert_eq!(primary_led_for_key(75), Some(77));
    assert_eq!(lighting.per_key[0].mode, LedMode::Static);
    assert_eq!(
        lighting.per_key[0].color,
        RgbColor {
            r: 10,
            g: 20,
            b: 30
        }
    );
    assert_eq!(
        lighting.per_key[75].color,
        RgbColor {
            r: 40,
            g: 50,
            b: 60
        }
    );

    let calib = decode_calibration_config(&[1], &u16_region(30_500), &u16_region(19_000)).unwrap();
    assert!(calib.auto_calibration_enabled);
    assert_eq!(calib.top_adc[0], 30_500);
    assert_eq!(calib.bottom_adc[0], 19_000);
}

/// Full read-only snapshot reads all 24 startup/calibration regions in deterministic sequence.
#[test]
fn client_reads_full_snapshot_across_all_confirmed_regions() {
    let u16_fill =
        |val: u16| -> Vec<u8> { (0..KEY_COUNT).flat_map(|_| val.to_le_bytes()).collect() };
    let mut names = vec![0u8; 256];
    names[64..71].copy_from_slice(b"Windows");

    let responses = vec![
        build_read_response(REGION_FIRMWARE_VERSION.address, &[43, 0, 0, 0]),
        build_read_response(
            REGION_CURRENT_CONFIG.address,
            &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ),
        build_read_response(REGION_KEY_CONFIG_NAME.address, &names),
        build_read_response(REGION_KEY_MAP.address, &u16_fill(41)),
        build_read_response(REGION_KEY_MAP_FN.address, &u16_fill(1000)),
        build_read_response(REGION_KEY_MAP_COVER.address, &u16_fill(1000)),
        build_read_response(REGION_KEY_BIND_MODE.address, &[0u8; KEY_COUNT]),
        build_read_response(REGION_KEY_PROPERTY.address, &[0u8; KEY_COUNT]),
        build_read_response(REGION_KEY_NORMAL_PRESS.address, &u16_fill(1600)),
        build_read_response(REGION_KEY_NORMAL_RETURN.address, &u16_fill(800)),
        build_read_response(REGION_KEY_PRESS.address, &u16_fill(50)),
        build_read_response(REGION_KEY_RETURN.address, &u16_fill(30)),
        build_read_response(REGION_KEY_TOP_DEAD.address, &u16_fill(1000)),
        build_read_response(REGION_KEY_BOTTOM_DEAD.address, &u16_fill(0)),
        build_read_response(REGION_KEY_PRESS_PRO.address, &u16_fill(1000)),
        build_read_response(REGION_KEY_BODY.address, &u16_fill(1)),
        build_read_response(REGION_KEY_RGB.address, &[0xFFu8; LED_COUNT * 3]),
        build_read_response(REGION_KEY_RGB_MODE.address, &[0u8; LED_COUNT]),
        build_read_response(REGION_KEY_RGB_PUBLIC.address, &[1, 1, 1, 1, 0, 0, 0, 0, 1]),
        build_read_response(REGION_KEY_DYNAMIC.address, &[85, 144, 255, 30, 26]),
        build_read_response(REGION_TACTILE_LIGHT.address, &[0]),
        build_read_response(REGION_AUTO_CALIB_ENABLE.address, &[1]),
        build_read_response(REGION_TOP_VALUE.address, &u16_fill(30_500)),
        build_read_response(REGION_BOT_VALUE.address, &u16_fill(19_000)),
    ];

    let transport = MockTransport::new(responses.into_iter().map(|r| Ok(Some(r))).collect());
    let mut client = Rainy75RtClient::new(transport, fast_config());
    let snapshot = client.read_full_snapshot().unwrap();

    assert_eq!(snapshot.firmware.display, "v0.0.43");
    assert_eq!(snapshot.profiles.active_index, 1);
    assert_eq!(snapshot.keymap.keys.len(), KEY_COUNT);
    assert_eq!(snapshot.performance.modes.len(), KEY_COUNT);
    assert_eq!(snapshot.switches.len(), KEY_COUNT);
    assert_eq!(snapshot.lighting.per_key.len(), KEY_COUNT);
    assert!(snapshot.calibration.auto_calibration_enabled);
}

/// Hall-effect validators enforce Normal ordering, equal-point thresholds, and hard travel bounds.
#[test]
fn performance_validation_enforces_normal_ordering_and_bounds() {
    validate_normal_ordering(0, 1600, 800, false).unwrap();
    // Gap < 0.10 mm is rejected unless allow_equal_normal is enabled.
    assert!(matches!(
        validate_normal_ordering(0, 1600, 1550, false),
        Err(Error::InvalidParameter(_))
    ));
    validate_normal_ordering(0, 1600, 1600, true).unwrap();
    // Below 0.15 mm press, equal release is allowed automatically.
    validate_normal_ordering(0, 120, 120, false).unwrap();
    // Release above actuation is always rejected.
    assert!(matches!(
        validate_normal_ordering(0, 800, 900, true),
        Err(Error::InvalidParameter(_))
    ));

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
    encode_performance_regions(&perf).unwrap();

    perf.rt_press_um[32] = 5; // below 10 um minimum
    assert!(matches!(
        encode_performance_regions(&perf),
        Err(Error::InvalidParameter(_))
    ));
}

/// Performance mode-only update writes key_property only, while distance edits verify all 8 regions.
#[test]
fn performance_update_writes_mode_only_or_all_eight_regions_with_readback() {
    let u16_fill =
        |val: u16| -> Vec<u8> { (0..KEY_COUNT).flat_map(|_| val.to_le_bytes()).collect() };
    let mut updated_prop = vec![0u8; KEY_COUNT];
    updated_prop[32] = 1; // W -> RapidTrigger

    let read_all_8 = |prop: &[u8], rt_p: &[u8]| -> Vec<ReadOutcome> {
        vec![
            Ok(Some(build_read_response(REGION_KEY_PROPERTY.address, prop))),
            Ok(Some(build_read_response(
                REGION_KEY_NORMAL_PRESS.address,
                &u16_fill(1600),
            ))),
            Ok(Some(build_read_response(
                REGION_KEY_NORMAL_RETURN.address,
                &u16_fill(800),
            ))),
            Ok(Some(build_read_response(REGION_KEY_PRESS.address, rt_p))),
            Ok(Some(build_read_response(
                REGION_KEY_RETURN.address,
                &u16_fill(30),
            ))),
            Ok(Some(build_read_response(
                REGION_KEY_TOP_DEAD.address,
                &u16_fill(1000),
            ))),
            Ok(Some(build_read_response(
                REGION_KEY_BOTTOM_DEAD.address,
                &u16_fill(0),
            ))),
            Ok(Some(build_read_response(
                REGION_KEY_PRESS_PRO.address,
                &u16_fill(1000),
            ))),
        ]
    };

    // Mode-only update reads 8 regions, writes + verifies only key_property, then reads 8 regions.
    let mut mode_responses = read_all_8(&[0u8; KEY_COUNT], &u16_fill(50));
    mode_responses.push(Ok(Some(build_short_ack(OPCODE_WRITE))));
    mode_responses.push(Ok(Some(build_read_response(
        REGION_KEY_PROPERTY.address,
        &updated_prop,
    ))));
    mode_responses.extend(read_all_8(&updated_prop, &u16_fill(50)));

    let mut client = Rainy75RtClient::new(MockTransport::new(mode_responses), fast_config());
    let result = client
        .apply_performance_update(&PerformanceUpdate {
            key_indices: vec![32],
            mode: Some(KeyMode::RapidTrigger),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(result.modes[32], KeyMode::RapidTrigger);

    // Distance update writes and verifies all 8 regions in confirmed order.
    let mut updated_rt_press = u16_fill(50);
    updated_rt_press[32 * 2..32 * 2 + 2].copy_from_slice(&150u16.to_le_bytes());

    let mut full_responses = read_all_8(&updated_prop, &u16_fill(50));
    let expected_writes: &[(&[u8], u32)] = &[
        (&updated_prop, REGION_KEY_PROPERTY.address),
        (&u16_fill(1600), REGION_KEY_NORMAL_PRESS.address),
        (&u16_fill(800), REGION_KEY_NORMAL_RETURN.address),
        (&updated_rt_press, REGION_KEY_PRESS.address),
        (&u16_fill(30), REGION_KEY_RETURN.address),
        (&u16_fill(1000), REGION_KEY_TOP_DEAD.address),
        (&u16_fill(0), REGION_KEY_BOTTOM_DEAD.address),
        (&u16_fill(1000), REGION_KEY_PRESS_PRO.address),
    ];
    for &(payload, addr) in expected_writes {
        full_responses.push(Ok(Some(build_short_ack(OPCODE_WRITE))));
        full_responses.push(Ok(Some(build_read_response(addr, payload))));
    }
    full_responses.extend(read_all_8(&updated_prop, &updated_rt_press));

    let mut client = Rainy75RtClient::new(MockTransport::new(full_responses), fast_config());
    let result = client
        .apply_performance_update(&PerformanceUpdate {
            key_indices: vec![32],
            rt_press_um: Some(150),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(result.rt_press_um[32], 150);
}

/// SOCD quick setup writes opposing keycodes (D on A, A on D, S on W, W on S) with readback.
#[test]
fn socd_quick_setup_writes_opposing_keys_for_ad_and_ws() {
    let i16_fill =
        |val: i16| -> Vec<u8> { (0..KEY_COUNT).flat_map(|_| val.to_le_bytes()).collect() };

    let mut socd_ws = i16_fill(KEYCODE_EMPTY);
    socd_ws[usize::from(SOCD_INDEX_W) * 2..usize::from(SOCD_INDEX_W) * 2 + 2]
        .copy_from_slice(&KEYCODE_S.to_le_bytes());
    socd_ws[usize::from(SOCD_INDEX_S) * 2..usize::from(SOCD_INDEX_S) * 2 + 2]
        .copy_from_slice(&KEYCODE_W.to_le_bytes());

    let mut socd_ad = i16_fill(KEYCODE_EMPTY);
    socd_ad[usize::from(SOCD_INDEX_A) * 2..usize::from(SOCD_INDEX_A) * 2 + 2]
        .copy_from_slice(&KEYCODE_D.to_le_bytes());
    socd_ad[usize::from(SOCD_INDEX_D) * 2..usize::from(SOCD_INDEX_D) * 2 + 2]
        .copy_from_slice(&KEYCODE_A.to_le_bytes());

    let responses = vec![
        // A-D quick setup
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            socd_slot_address(SOCD_INDEX_A).unwrap(),
            &KEYCODE_D.to_le_bytes(),
        ))),
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            socd_slot_address(SOCD_INDEX_D).unwrap(),
            &KEYCODE_A.to_le_bytes(),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP.address,
            &i16_fill(41),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_FN.address,
            &i16_fill(KEYCODE_EMPTY),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_COVER.address,
            &socd_ad,
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_BIND_MODE.address,
            &[0u8; KEY_COUNT],
        ))),
        // W-S quick setup
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            socd_slot_address(SOCD_INDEX_W).unwrap(),
            &KEYCODE_S.to_le_bytes(),
        ))),
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            socd_slot_address(SOCD_INDEX_S).unwrap(),
            &KEYCODE_W.to_le_bytes(),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP.address,
            &i16_fill(41),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_FN.address,
            &i16_fill(KEYCODE_EMPTY),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_COVER.address,
            &socd_ws,
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_BIND_MODE.address,
            &[0u8; KEY_COUNT],
        ))),
    ];

    let mut client = Rainy75RtClient::new(MockTransport::new(responses), fast_config());
    let ad = client.apply_socd_quick_setup(SocdQuickPair::Ad).unwrap();
    assert_eq!(
        ad.keys[usize::from(SOCD_INDEX_A)].socd_override_code,
        KEYCODE_D
    );
    assert_eq!(
        ad.keys[usize::from(SOCD_INDEX_D)].socd_override_code,
        KEYCODE_A
    );

    let ws = client.apply_socd_quick_setup(SocdQuickPair::Ws).unwrap();
    assert_eq!(
        ws.keys[usize::from(SOCD_INDEX_W)].socd_override_code,
        KEYCODE_S
    );
    assert_eq!(
        ws.keys[usize::from(SOCD_INDEX_S)].socd_override_code,
        KEYCODE_W
    );
}

/// Combo and DKS codecs match captured hardware slot layout and reject invalid configs.
#[test]
fn combo_and_dks_codecs_roundtrip_and_reject_invalid_slots() {
    // Captured factory slot 0 from physical Rainy 75 RT (v0.0.43).
    let live_slot0: [u8; 48] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xE8, 0x03, 0xE8, 0x03, 0xE8, 0x03, 0xE8,
        0x03, 0x64, 0x00, 0xB8, 0x0B, 0x08, 0x00, 0x18, 0x00, 0x10, 0x00, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01,
    ];
    let decoded_live = decode_advanced_key_slot(0, BindMode::Normal, &live_slot0).unwrap();
    assert_eq!(decoded_live.top_travel_um, 100);
    assert_eq!(decoded_live.bottom_travel_um, 3000);
    assert_eq!(decoded_live.single_press_time, 1);
    assert_eq!(decoded_live.delay_time, 3);
    assert_eq!(decoded_live.random_delay_time, 2);
    assert!(!decoded_live.trigger_original);

    // Combo encoding + cover inversion (trigger_original = true -> cover byte 0).
    let (combo_bytes, cover) = encode_combo_slot_parts(&ComboKeyConfig {
        keycodes: [-8, 6, KEYCODE_EMPTY, KEYCODE_EMPTY], // LCtrl + C
        trigger_original: true,
    })
    .unwrap();
    assert_eq!(cover, 0);
    assert_eq!(&combo_bytes[0..4], &[0xF8, 0xFF, 0x06, 0x00]);
    assert!(matches!(
        encode_combo_slot_parts(&ComboKeyConfig {
            keycodes: [KEYCODE_EMPTY; 4],
            trigger_original: false,
        }),
        Err(Error::InvalidParameter(_))
    ));

    // DKS encoding + full 48-byte roundtrip.
    let dks_cfg = DksKeyConfig {
        actions: [
            DksActionInput {
                keycode: KEYCODE_W,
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
    };
    let wire = encode_dks_slot(&dks_cfg).unwrap();
    assert_eq!(&wire[34..47], &[0xFF; 13]);
    assert_eq!(wire[47], 1);
    assert_eq!(u16::from_le_bytes([wire[28], wire[29]]), 40); // 5 * 8
    let roundtrip = decode_advanced_key_slot(32, BindMode::Dks, &wire).unwrap();
    assert_eq!(roundtrip.dks_actions[0].keycode, KEYCODE_W);
    assert_eq!(roundtrip.dks_actions[0].bands[0], DksTriggerMode::Long);
    assert_eq!(roundtrip.dks_actions[1].keycode, -7);
    assert_eq!(roundtrip.dks_actions[1].bands[1], DksTriggerMode::Short);
    assert_eq!(roundtrip.top_travel_um, 800);
    assert_eq!(roundtrip.bottom_travel_um, 2800);
    assert_eq!(roundtrip.single_press_time, 5);
    assert_eq!(roundtrip.delay_time, 2);
    assert_eq!(roundtrip.random_delay_time, 1);

    // Reject DKS with bottom <= top or without active trigger bands.
    let mut bad_travel = dks_cfg;
    bad_travel.bottom_travel_um = 800;
    assert!(matches!(
        encode_dks_slot(&bad_travel),
        Err(Error::InvalidParameter(_))
    ));
}

/// Clean-room game presets produce valid performance configs and optional A-D SOCD maps.
#[test]
fn game_presets_generate_valid_performance_and_optional_socd() {
    assert!(game_presets().len() >= 4);
    for preset in game_presets() {
        let (perf, socd_off) = build_game_preset(preset.id, false).unwrap();
        encode_performance_regions(&perf).unwrap();
        assert!(socd_off.iter().all(|&c| c == KEYCODE_EMPTY));

        let (perf_on, socd_on) = build_game_preset(preset.id, true).unwrap();
        encode_performance_regions(&perf_on).unwrap();
        if preset.supports_socd_ad {
            assert_eq!(socd_on[usize::from(SOCD_INDEX_A)], KEYCODE_D);
            assert_eq!(socd_on[usize::from(SOCD_INDEX_D)], KEYCODE_A);
        }
    }
    assert!(matches!(
        build_game_preset("nonexistent", false),
        Err(Error::InvalidParameter(_))
    ));
}

/// Profile rename and enable helpers enforce 10-char limit, slot addresses, and active-profile guard.
#[test]
fn profile_rename_and_enable_enforce_bounds_and_verify_readback() {
    assert_eq!(profile_name_address(0).unwrap(), 0x8007_0268);
    assert_eq!(profile_name_address(2).unwrap(), 0x8007_0268 + 128);
    assert!(matches!(
        profile_name_address(4),
        Err(Error::InvalidParameter(_))
    ));
    assert!(matches!(
        profile_enable_address(0),
        Err(Error::InvalidParameter(_))
    ));
    assert_eq!(profile_enable_address(2).unwrap(), ADDR_CONFIG_SWITCH_3);

    assert!(matches!(
        encode_profile_name("   "),
        Err(Error::InvalidParameter(_))
    ));
    assert!(matches!(
        encode_profile_name("ElevenChars"),
        Err(Error::InvalidParameter(_))
    ));
    let encoded_name = encode_profile_name("FPS配置").unwrap();
    assert_eq!(&encoded_name[..9], "FPS配置".as_bytes());
    assert!(encoded_name[9..].iter().all(|&b| b == 0));

    let mut names = vec![0u8; 256];
    names[0..3].copy_from_slice(b"Mac");
    names[128..128 + 9].copy_from_slice("FPS配置".as_bytes());

    let transport = MockTransport::new(vec![
        // set_profile_name(2, "FPS配置")
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(0x8007_0268 + 128, &encoded_name))),
        Ok(Some(build_read_response(
            REGION_CURRENT_CONFIG.address,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_CONFIG_NAME.address,
            &names,
        ))),
        // set_profile_enabled(2, true)
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(ADDR_CONFIG_SWITCH_3, &[1]))),
        Ok(Some(build_read_response(
            REGION_CURRENT_CONFIG.address,
            &[0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_CONFIG_NAME.address,
            &names,
        ))),
        // Attempt to disable currently active profile #3 -> rejected before any write.
        Ok(Some(build_read_response(
            REGION_CURRENT_CONFIG.address,
            &[2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
        ))),
    ]);

    let mut client = Rainy75RtClient::new(transport, fast_config());
    let renamed = client.set_profile_name(2, "FPS配置").unwrap();
    assert_eq!(renamed.profiles[2].name, "FPS配置");

    let enabled = client.set_profile_enabled(2, true).unwrap();
    assert!(enabled.config3_enabled);

    assert!(matches!(
        client.set_profile_enabled(2, false),
        Err(Error::InvalidParameter(_))
    ));
}

/// Profile switch encodes 0xC0, rejects disabled slots, skips telemetry, and verifies active index.
#[test]
fn profile_switch_sends_c0_and_reloads_snapshot() {
    let req = encode_profile_switch_request(1).unwrap();
    assert_eq!(&req[..6], &[0xBE, 0xC0, 0x06, 0x00, 0x01, 0xED]);
    assert!(req[6..].iter().all(|&b| b == 0));
    assert!(matches!(
        encode_profile_switch_request(4),
        Err(Error::InvalidParameter(_))
    ));

    let u16_fill =
        |val: u16| -> Vec<u8> { (0..KEY_COUNT).flat_map(|_| val.to_le_bytes()).collect() };
    let mut names = vec![0u8; 256];
    names[64..71].copy_from_slice(b"Windows");

    let responses = vec![
        // Switching to disabled profile 2 fails before transmitting 0xC0.
        Ok(Some(build_read_response(
            REGION_CURRENT_CONFIG.address,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ))),
        // Switching from 0 -> 1 succeeds after skipping interleaved telemetry.
        Ok(Some(build_read_response(
            REGION_CURRENT_CONFIG.address,
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ))),
        Ok(Some(build_telemetry_report(30_400, 0))),
        Ok(Some(build_config_change_report(1))),
        // Full snapshot reload for profile 1
        Ok(Some(build_read_response(
            REGION_FIRMWARE_VERSION.address,
            &[43, 0, 0, 0],
        ))),
        Ok(Some(build_read_response(
            REGION_CURRENT_CONFIG.address,
            &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_CONFIG_NAME.address,
            &names,
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP.address,
            &u16_fill(41),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_FN.address,
            &u16_fill(1000),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_MAP_COVER.address,
            &u16_fill(1000),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_BIND_MODE.address,
            &[0u8; KEY_COUNT],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_PROPERTY.address,
            &[0u8; KEY_COUNT],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_NORMAL_PRESS.address,
            &u16_fill(1600),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_NORMAL_RETURN.address,
            &u16_fill(800),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_PRESS.address,
            &u16_fill(50),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_RETURN.address,
            &u16_fill(30),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_TOP_DEAD.address,
            &u16_fill(1000),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_BOTTOM_DEAD.address,
            &u16_fill(0),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_PRESS_PRO.address,
            &u16_fill(1000),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_BODY.address,
            &u16_fill(1),
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_RGB.address,
            &[0xFFu8; LED_COUNT * 3],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_RGB_MODE.address,
            &[0u8; LED_COUNT],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_RGB_PUBLIC.address,
            &[1, 1, 1, 1, 0, 0, 0, 0, 1],
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_DYNAMIC.address,
            &[85, 144, 255, 30, 26],
        ))),
        Ok(Some(build_read_response(
            REGION_TACTILE_LIGHT.address,
            &[0],
        ))),
        Ok(Some(build_read_response(
            REGION_AUTO_CALIB_ENABLE.address,
            &[1],
        ))),
        Ok(Some(build_read_response(
            REGION_TOP_VALUE.address,
            &u16_fill(30_500),
        ))),
        Ok(Some(build_read_response(
            REGION_BOT_VALUE.address,
            &u16_fill(19_000),
        ))),
    ];

    let mut client = Rainy75RtClient::new(MockTransport::new(responses), fast_config());
    assert!(matches!(
        client.switch_profile(2),
        Err(Error::InvalidParameter(_))
    ));
    let switched = client.switch_profile(1).unwrap();
    assert_eq!(switched.profiles.active_index, 1);
    assert_eq!(switched.profiles.profiles[1].name, "Windows");
}

/// Config import rejects firmware mismatch unless explicitly allowed before any write.
#[test]
fn config_import_enforces_firmware_version_guard() {
    let backup = ConfigBackup {
        schema_version: BACKUP_SCHEMA_VERSION,
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID,
        firmware_packed: 47,
        firmware_display: "v0.0.47".to_owned(),
        active_profile_index: 1,
        active_profile_name: "Windows".to_owned(),
        regions: BackupRegions {
            key_rgb: vec![0xFF; LED_COUNT * 3],
            key_rgb_mode: vec![0; LED_COUNT],
            key_rgb_public: vec![1, 1, 1, 1, 0, 0, 0, 0, 1],
            key_dynamic: vec![85, 144, 255, 30, 26],
            tactile_light: vec![0],
            ..Default::default()
        },
    };
    backup.validate().unwrap();

    let transport = MockTransport::new(vec![Ok(Some(build_read_response(
        REGION_FIRMWARE_VERSION.address,
        &[43, 0, 0, 0], // device runs v0.0.43 while file targets v0.0.47
    )))]);
    let mut client = Rainy75RtClient::new(transport, fast_config());
    assert!(matches!(
        client.import_config(
            &backup,
            ImportOptions {
                scope: backup.available_sections(),
                save: false,
                allow_firmware_mismatch: false,
            },
        ),
        Err(Error::InvalidParameter(_))
    ));
}

/// 979-byte averaged telemetry frames decode 6-sample averages per key and compute travel percent.
#[test]
fn telemetry_979_decoder_and_travel_percent_match_spec() {
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_TELEMETRY;
    report[2..4].copy_from_slice(&(TELEMETRY_979_LEN as u16).to_le_bytes());
    for sample in 0..6u16 {
        let val = 30_000 + sample * 6; // average across 0..5 is 30_015
        for key in 0..KEY_COUNT {
            let off = 4 + (usize::from(sample) * KEY_COUNT + key) * 2;
            report[off..off + 2].copy_from_slice(&(val + key as u16).to_le_bytes());
        }
    }
    let crc = crc16_modbus(&report[..TELEMETRY_979_LEN - 3]);
    report[TELEMETRY_979_LEN - 3..TELEMETRY_979_LEN - 1].copy_from_slice(&crc.to_le_bytes());
    report[TELEMETRY_979_LEN - 1] = FRAME_END;

    match decode_input_report(&report).unwrap() {
        InboundFrame::Telemetry(frame) => {
            assert!(frame.averaged);
            assert!(frame.heights_um.is_empty());
            assert_eq!(frame.raw_adc.len(), KEY_COUNT);
            assert_eq!(frame.raw_adc[0], 30_015);
            assert_eq!(frame.raw_adc[10], 30_025);
        }
        other => panic!("expected averaged telemetry frame, got {other:?}"),
    }

    assert_eq!(compute_travel_percent(0, 3375), 0);
    assert_eq!(compute_travel_percent(1688, 3375), 51);
    assert_eq!(compute_travel_percent(3373, 3375), 100);
    assert_eq!(compute_travel_percent(4000, 3375), 100);
}

/// Switch body writes and auto-calibration toggle validate bounds and verify readback.
#[test]
fn switch_body_and_auto_calibration_writes_verify_readback() {
    assert_eq!(fixed_switch_presets().len(), 4);
    assert!(matches!(
        encode_switch_bodies(&vec![SwitchType::Unknown(9); KEY_COUNT]),
        Err(Error::InvalidParameter(_))
    ));

    let u16_fill =
        |val: u16| -> Vec<u8> { (0..KEY_COUNT).flat_map(|_| val.to_le_bytes()).collect() };
    let orig_body = u16_fill(1);
    let mut updated_body = orig_body.clone();
    updated_body[0..2].copy_from_slice(&2u16.to_le_bytes()); // key 0 -> CiYuPro

    let transport = MockTransport::new(vec![
        // set_switch_bodies(&[0], CiYuPro)
        Ok(Some(build_read_response(
            REGION_KEY_BODY.address,
            &orig_body,
        ))),
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            REGION_KEY_BODY.address,
            &updated_body,
        ))),
        Ok(Some(build_read_response(
            REGION_KEY_BODY.address,
            &updated_body,
        ))),
        // set_auto_calibration(false, false)
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            REGION_AUTO_CALIB_ENABLE.address,
            &[0],
        ))),
        Ok(Some(build_read_response(
            REGION_AUTO_CALIB_ENABLE.address,
            &[0],
        ))),
        Ok(Some(build_read_response(
            REGION_TOP_VALUE.address,
            &u16_fill(30_500),
        ))),
        Ok(Some(build_read_response(
            REGION_BOT_VALUE.address,
            &u16_fill(19_000),
        ))),
        // send_heartbeat + poll_telemetry_frame
        Ok(Some(build_telemetry_report(30_200, 1200))),
    ]);

    let mut client = Rainy75RtClient::new(transport, fast_config());
    let switches = client.set_switch_bodies(&[0], SwitchType::CiYuPro).unwrap();
    assert_eq!(switches[0], SwitchType::CiYuPro);
    assert_eq!(switches[1], SwitchType::Magneto);

    let calib = client.set_auto_calibration(false, false).unwrap();
    assert!(!calib.auto_calibration_enabled);

    client.send_heartbeat().unwrap();
    let polled = client
        .poll_telemetry_frame(Duration::from_millis(25))
        .unwrap()
        .unwrap();
    assert!(!polled.averaged);
    assert_eq!(polled.heights_um[0], 1200);
}

/// Graceful disconnect drains remaining telemetry burst frames before closing the handle.
#[test]
fn disconnect_drains_in_flight_telemetry_before_closing() {
    let transport = MockTransport::new(vec![
        Ok(Some(build_telemetry_report(30_000, 100))),
        Ok(Some(build_telemetry_report(30_010, 200))),
        Ok(Some(build_telemetry_report(30_020, 300))),
        Ok(None),
    ]);
    let mut cfg = fast_config();
    cfg.telemetry_drain_idle = Duration::from_millis(10);
    cfg.telemetry_drain_max = Duration::from_millis(100);

    let mut client = Rainy75RtClient::new(transport, cfg);
    client.send_heartbeat().unwrap();
    let first = client
        .poll_telemetry_frame(Duration::from_millis(25))
        .unwrap()
        .unwrap();
    assert_eq!(first.heights_um[0], 100);

    client.disconnect();
    assert!(!client.is_connected());
    assert!(client.transport().closed);
    assert!(client.transport().reads.is_empty());
}

/// Hardware serial (`0x1D`) and firmware edition status (`0x74`) decode confirmed wire formats.
#[test]
fn hardware_serial_and_firmware_status_queries_match_protocol() {
    let serial_req = encode_serial_request();
    assert_eq!(&serial_req[..5], &[0xBE, OPCODE_SERIAL, 0x05, 0x00, 0xED]);
    let status_req = encode_firmware_status_request();
    assert_eq!(
        &status_req[..5],
        &[0xBE, OPCODE_FW_STATUS, 0x05, 0x00, 0xED]
    );

    let mut serial_resp = [0u8; REPORT_SIZE];
    let sample_serial: [u8; 16] = [
        0xd9, 0x49, 0xd4, 0x44, 0x56, 0x8a, 0xf4, 0xc4, 0x0b, 0x6d, 0x60, 0x3c, 0x9c, 0xfc, 0x7a,
        0x7d,
    ];
    serial_resp[0] = FRAME_START;
    serial_resp[1] = OPCODE_SERIAL;
    serial_resp[2..4].copy_from_slice(&(SERIAL_FRAME_LEN as u16).to_le_bytes());
    serial_resp[4..20].copy_from_slice(&sample_serial);
    serial_resp[20] = FRAME_END;

    let mut netbar_ack = [0u8; REPORT_SIZE];
    netbar_ack[..5].copy_from_slice(&[FRAME_START, OPCODE_FW_STATUS, 5, 0, FRAME_END]);

    let transport = MockTransport::new(vec![
        Ok(Some(serial_resp)),
        Ok(Some(build_read_response(
            REGION_FIRMWARE_VERSION.address,
            &[43, 0, 0, 0],
        ))),
        Ok(None),
        Ok(Some(build_read_response(
            REGION_FIRMWARE_VERSION.address,
            &[43, 0, 0, 0],
        ))),
        Ok(Some(netbar_ack)),
    ]);

    let mut client = Rainy75RtClient::new(transport, fast_config());
    let serial = client.read_hardware_serial().unwrap();
    assert_eq!(serial, "d949d444568af4c40b6d603c9cfc7a7d");

    let std_status = client.read_firmware_status().unwrap();
    assert_eq!(std_status.edition, FirmwareEdition::Standard);
    assert_eq!(std_status.recommended_file, "0.0.47.uf2");
    assert!(std_status.update_available);

    let netbar_status = client.read_firmware_status().unwrap();
    assert_eq!(netbar_status.edition, FirmwareEdition::NetBar);
    assert_eq!(netbar_status.recommended_file, "0.0.53-netbar.uf2");
}

/// Reboot command (`0xFF`) sends one 5-byte frame and immediately closes the stale HID handle.
#[test]
fn reboot_keyboard_sends_single_ff_frame_and_disconnects() {
    let req = encode_reboot_request();
    assert_eq!(&req[..5], &[0xBE, OPCODE_REBOOT, 0x05, 0x00, 0xED]);
    assert!(req[5..].iter().all(|&b| b == 0));

    let transport = MockTransport::new(vec![]);
    let mut cfg = fast_config();
    cfg.close_settle_delay = Duration::from_millis(200);
    let mut client = Rainy75RtClient::new(transport, cfg);

    client.reboot_keyboard().unwrap();
    assert!(!client.is_connected());
    assert!(client.transport().closed);
    assert_eq!(client.transport().writes.len(), 1);
    assert_eq!(client.transport().writes[0], req);
    assert!(matches!(client.reboot_keyboard(), Err(Error::NotConnected)));
}

/// Calibration accumulator tracks rising and falling sensors, locks resting overshoot, and merges only calibrated keys.
#[test]
fn calibration_accumulator_and_bounds_write_verify_protocol() {
    assert_eq!(
        &encode_calibration_request(true)[..6],
        &[0xBE, OPCODE_CALIBRATION, 0x06, 0x00, 0x01, 0xED]
    );
    assert_eq!(
        &encode_calibration_request(false)[..6],
        &[0xBE, OPCODE_CALIBRATION, 0x06, 0x00, 0x00, 0xED]
    );

    let mut acc = CalibrationAccumulator::new();
    // Key 0 is falling-on-press (<= 32768), key 1 is rising-on-press (> 32768), key 2 stays untouched.
    let mut frame0 = vec![30_500u16; KEY_COUNT];
    frame0[1] = 35_000;
    let s0 = acc.ingest_raw(&frame0).unwrap();
    assert_eq!(s0.keys[0].direction, CalibrationDirection::FallingOnPress);
    assert_eq!(s0.keys[1].direction, CalibrationDirection::RisingOnPress);
    assert!(!s0.can_finish);

    // Mid-press > 3000 locks each pressed key's resting endpoint without locking untouched keys.
    let mut frame1 = frame0.clone();
    frame1[0] = 26_000;
    frame1[1] = 39_500;
    let _ = acc.ingest_raw(&frame1).unwrap();

    // Full bottom-out (> 7000 span) marks keys 0 and 1 calibrated.
    let mut frame2 = frame0.clone();
    frame2[0] = 18_500;
    frame2[1] = 44_000;
    let s2 = acc.ingest_raw(&frame2).unwrap();
    assert_eq!(s2.calibrated_count, 2);
    assert!(s2.can_finish);

    // Release overshoot after resting lock must not overwrite resting endpoints for keys 0 or 1.
    let mut frame3 = frame0.clone();
    frame3[0] = 31_200;
    frame3[1] = 34_200;
    let _ = acc.ingest_raw(&frame3).unwrap();

    let existing = CalibrationConfig {
        auto_calibration_enabled: true,
        top_adc: vec![30_000; KEY_COUNT],
        bottom_adc: vec![19_000; KEY_COUNT],
    };
    let merged = acc.merge_into(&existing).unwrap();
    assert_eq!(merged.updated_keys, vec![0, 1]);
    assert_eq!(merged.top_adc[0], 30_500);
    assert_eq!(merged.bottom_adc[0], 18_500);
    assert_eq!(merged.top_adc[1], 35_000);
    assert_eq!(merged.bottom_adc[1], 44_000);
    assert_eq!(merged.top_adc[2], 30_000);
    assert_eq!(merged.bottom_adc[2], 19_000);

    let top_bytes: Vec<u8> = merged
        .top_adc
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let bot_bytes: Vec<u8> = merged
        .bottom_adc
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let transport = MockTransport::new(vec![
        // write_calibration_bounds(top, bot, save=false)
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            REGION_TOP_VALUE.address,
            &top_bytes,
        ))),
        Ok(Some(build_short_ack(OPCODE_WRITE))),
        Ok(Some(build_read_response(
            REGION_BOT_VALUE.address,
            &bot_bytes,
        ))),
        // final read_calibration_config
        Ok(Some(build_read_response(
            REGION_AUTO_CALIB_ENABLE.address,
            &[1],
        ))),
        Ok(Some(build_read_response(
            REGION_TOP_VALUE.address,
            &top_bytes,
        ))),
        Ok(Some(build_read_response(
            REGION_BOT_VALUE.address,
            &bot_bytes,
        ))),
    ]);

    let mut client = Rainy75RtClient::new(transport, fast_config());
    client.start_calibration_stream().unwrap();
    client.stop_calibration_stream().unwrap();
    let written = client
        .write_calibration_bounds(&merged.top_adc, &merged.bottom_adc, false)
        .unwrap();
    assert_eq!(written.top_adc[0], 30_500);
    assert_eq!(written.bottom_adc[0], 18_500);
    assert_eq!(written.top_adc[1], 35_000);
    assert_eq!(written.bottom_adc[1], 44_000);
}

/// Cross-platform HID error classification maps Linux, Windows, and macOS errors to typed variants.
#[test]
fn hid_error_classifiers_handle_linux_windows_and_macos_messages() {
    use crate::transport::{classify_io_error_message, classify_open_error_message};

    for msg in [
        "Permission denied (os error 13)",
        "EACCES opening /dev/hidraw4",
        "IOHIDDeviceOpen failed: kIOReturnNotPermitted",
        "Operation not permitted (EPERM)",
        "The process cannot access the file because it is being used by another process",
        "Sharing violation opening HID path",
        "Exclusive access denied",
    ] {
        assert!(
            matches!(classify_open_error_message(msg), Error::PermissionDenied(_)),
            "expected PermissionDenied for {msg}"
        );
    }

    for msg in [
        "No such file or directory",
        "The system cannot find the file specified",
    ] {
        assert!(
            matches!(classify_open_error_message(msg), Error::DeviceNotFound),
            "expected DeviceNotFound for {msg}"
        );
    }

    for msg in [
        "Input/output error",
        "No such device (ENODEV)",
        "Broken pipe (EPIPE)",
        "A device attached to the system is not functioning",
        "Device is not connected (0x0000048F)",
        "kIOReturnNotAttached",
        "Device unplugged during transfer",
    ] {
        assert!(
            matches!(
                classify_io_error_message(msg),
                TransportError::Disconnected(_)
            ),
            "expected Disconnected for {msg}"
        );
    }

    assert!(matches!(
        classify_io_error_message("Access is denied."),
        TransportError::PermissionDenied(_)
    ));
    assert!(matches!(
        classify_io_error_message("unexpected transient stall"),
        TransportError::Io(_)
    ));
}

fn build_synthetic_uf2(
    family_id: u32,
    start_addr: u32,
    vid: u16,
    pid: u16,
    product_utf16: &str,
) -> Vec<u8> {
    let mut payload = vec![0u8; 256];
    payload[0..2].copy_from_slice(&vid.to_le_bytes());
    payload[2..4].copy_from_slice(&pid.to_le_bytes());
    let utf16: Vec<u8> = product_utf16
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    payload[16..16 + utf16.len()].copy_from_slice(&utf16);

    let mut blk = vec![0u8; crate::firmware::UF2_BLOCK_SIZE];
    blk[0..4].copy_from_slice(&crate::firmware::UF2_MAGIC_START0.to_le_bytes());
    blk[4..8].copy_from_slice(&crate::firmware::UF2_MAGIC_START1.to_le_bytes());
    blk[8..12].copy_from_slice(&crate::firmware::UF2_FLAG_FAMILY_ID_PRESENT.to_le_bytes());
    blk[12..16].copy_from_slice(&start_addr.to_le_bytes());
    blk[16..20].copy_from_slice(&256u32.to_le_bytes());
    blk[20..24].copy_from_slice(&0u32.to_le_bytes());
    blk[24..28].copy_from_slice(&1u32.to_le_bytes());
    blk[28..32].copy_from_slice(&family_id.to_le_bytes());
    blk[32..32 + 256].copy_from_slice(&payload);
    blk[508..512].copy_from_slice(&crate::firmware::UF2_MAGIC_END.to_le_bytes());
    blk
}

/// UF2 validator, SHA-256, INFO_UF2 parser, and DFU entry enforce strict safety checks.
#[test]
fn uf2_validator_info_parser_and_dfu_command_enforce_safety_guards() {
    use crate::firmware::{
        RAINY75RT_APP_FLASH_START, RAINY75RT_UF2_FAMILY_ID, parse_info_uf2_txt, sha256_hex,
        validate_uf2_image, verify_uf2_compatible_with_device,
    };
    use crate::protocol::OPCODE_ENTER_DFU;
    use crate::protocol::frame::encode_enter_dfu_request;

    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    let std_uf2 = build_synthetic_uf2(
        RAINY75RT_UF2_FAMILY_ID,
        RAINY75RT_APP_FLASH_START,
        VENDOR_ID,
        PRODUCT_ID,
        "Rainy 75 RT ",
    );
    let info = validate_uf2_image(&std_uf2).unwrap();
    assert_eq!(info.edition, FirmwareEdition::Standard);
    assert!(!info.known_official);

    // Unknown SHA-256 is blocked unless explicit override is enabled.
    assert!(
        verify_uf2_compatible_with_device(
            &info,
            FirmwareEdition::Standard,
            Some("Rainy 75 RT "),
            false
        )
        .is_err()
    );
    assert!(
        verify_uf2_compatible_with_device(
            &info,
            FirmwareEdition::Standard,
            Some("Rainy 75 RT "),
            true
        )
        .is_ok()
    );
    // Edition and USB product mismatches are always blocked.
    assert!(
        verify_uf2_compatible_with_device(
            &info,
            FirmwareEdition::NetBar,
            Some("Rainy-75 RT "),
            true
        )
        .is_err()
    );
    assert!(
        verify_uf2_compatible_with_device(
            &info,
            FirmwareEdition::Unknown,
            Some("Rainy 75 RT "),
            true
        )
        .is_err()
    );

    let netbar_uf2 = build_synthetic_uf2(
        RAINY75RT_UF2_FAMILY_ID,
        RAINY75RT_APP_FLASH_START,
        VENDOR_ID,
        PRODUCT_ID,
        "Rainy-75 RT ",
    );
    assert_eq!(
        validate_uf2_image(&netbar_uf2).unwrap().edition,
        FirmwareEdition::NetBar
    );

    // Reject wrong family ID (Zen 65 RT), wrong variant PID (0x3530), and config-area flash write.
    let zen_uf2 = build_synthetic_uf2(
        0x0B4D_5465,
        RAINY75RT_APP_FLASH_START,
        VENDOR_ID,
        PRODUCT_ID,
        "Rainy 75 RT ",
    );
    assert!(validate_uf2_image(&zen_uf2).is_err());

    let j75_uf2 = build_synthetic_uf2(
        RAINY75RT_UF2_FAMILY_ID,
        RAINY75RT_APP_FLASH_START,
        VENDOR_ID,
        0x3530,
        "Rainy 75 RT ",
    );
    assert!(validate_uf2_image(&j75_uf2).is_err());

    let config_overwrite_uf2 = build_synthetic_uf2(
        RAINY75RT_UF2_FAMILY_ID,
        0x8007_0000,
        VENDOR_ID,
        PRODUCT_ID,
        "Rainy 75 RT ",
    );
    assert!(validate_uf2_image(&config_overwrite_uf2).is_err());

    let parsed_info = parse_info_uf2_txt(
        "TinyUF2 Bootloader 0.9.0\r\nModel: FIBO_75\r\nBoard-ID: FIBO_75\r\nDate: Aug 19 2024\r\n",
    )
    .unwrap();
    assert_eq!(parsed_info.board_id, "FIBO_75");
    assert!(
        parse_info_uf2_txt("TinyUF2 Bootloader 0.9.0\nModel: OTHER\nBoard-ID: OTHER_BOARD\n")
            .is_err()
    );

    // Confirm 0xFC frame encoding, single TX + immediate disconnect, and 0x74 Unknown on corrupt frame.
    let dfu_req = encode_enter_dfu_request();
    assert_eq!(&dfu_req[..5], &[0xBE, OPCODE_ENTER_DFU, 0x05, 0x00, 0xED]);
    assert!(dfu_req[5..].iter().all(|&b| b == 0));

    let corrupt_reply = [0x99u8; REPORT_SIZE];
    let transport = MockTransport::new(vec![
        Ok(Some(build_read_response(
            REGION_FIRMWARE_VERSION.address,
            &[47, 0, 0, 0],
        ))),
        Ok(Some(corrupt_reply)),
    ]);
    let mut client = Rainy75RtClient::new(transport, fast_config());
    let status = client.read_firmware_status().unwrap();
    assert_eq!(status.edition, FirmwareEdition::Unknown);

    client.enter_dfu_mode().unwrap();
    assert!(!client.is_connected());
    assert!(client.transport().closed);
    assert_eq!(client.transport().writes.last().unwrap(), &dfu_req);
}
