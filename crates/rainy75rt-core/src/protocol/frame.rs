use crate::error::Error;
use crate::model::TelemetryFrame;
use crate::protocol::crc::crc16_modbus;
use crate::protocol::{
    CALIBRATION_CMD_LEN, CONFIG_SWITCH_FRAME_LEN, FRAME_END, FRAME_START, KEY_COUNT,
    MAX_READ_PAYLOAD, MAX_WRITE_PAYLOAD, OPCODE_CALIBRATION, OPCODE_CONFIG_CHANGE,
    OPCODE_ENTER_DFU, OPCODE_FW_STATUS, OPCODE_HEARTBEAT, OPCODE_READ, OPCODE_READ_ALT,
    OPCODE_REBOOT, OPCODE_SAVE, OPCODE_SERIAL, OPCODE_TELEMETRY, OPCODE_WRITE, PROFILE_COUNT,
    READ_REQUEST_LEN, REPORT_SIZE, SERIAL_BYTES_LEN, SERIAL_FRAME_LEN, SHORT_ACK_LEN,
    TELEMETRY_979_LEN, TELEMETRY_1001_LEN,
};

/// Decoded inbound HID report from the Rainy 75 RT vendor interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboundFrame {
    ReadResponse {
        opcode: u8,
        address: u32,
        payload: Vec<u8>,
    },
    WriteAck,
    SaveAck,
    RebootAck,
    SerialNumber(String),
    FirmwareStatusAck,
    Telemetry(TelemetryFrame),
    ConfigChanged {
        profile_index: u8,
    },
}

/// Encodes a confirmed read request (`0x04`) into a 1024-byte zero-padded report.
pub fn encode_read_request(address: u32, length: u16) -> Result<[u8; REPORT_SIZE], Error> {
    if length == 0 || usize::from(length) > MAX_READ_PAYLOAD {
        return Err(Error::InvalidParameter(format!(
            "read length must be in 1..={MAX_READ_PAYLOAD}, got {length}"
        )));
    }

    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_READ;
    report[2..4].copy_from_slice(&(READ_REQUEST_LEN as u16).to_le_bytes());
    report[4..8].copy_from_slice(&address.to_le_bytes());
    // Data length in the 0x04 header is big-endian, unlike frame length and address.
    report[8..10].copy_from_slice(&length.to_be_bytes());
    report[10] = FRAME_END;
    Ok(report)
}

/// Encodes a confirmed write request (`0x03`) with CRC-16/MODBUS into a 1024-byte report.
pub fn encode_write_request(address: u32, payload: &[u8]) -> Result<[u8; REPORT_SIZE], Error> {
    if payload.is_empty() || payload.len() > MAX_WRITE_PAYLOAD {
        return Err(Error::InvalidParameter(format!(
            "write payload length must be in 1..={MAX_WRITE_PAYLOAD}, got {}",
            payload.len()
        )));
    }

    let plen = 13 + payload.len();
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_WRITE;
    report[2..4].copy_from_slice(&(plen as u16).to_le_bytes());
    report[4..8].copy_from_slice(&address.to_le_bytes());
    report[8..10].copy_from_slice(&(payload.len() as u16).to_be_bytes());
    report[10..10 + payload.len()].copy_from_slice(payload);
    let crc = crc16_modbus(&report[..plen - 3]);
    report[plen - 3..plen - 1].copy_from_slice(&crc.to_le_bytes());
    report[plen - 1] = FRAME_END;
    Ok(report)
}

/// Encodes a confirmed flash save command (`0x02`) into a 1024-byte zero-padded report.
pub fn encode_save_request() -> [u8; REPORT_SIZE] {
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_SAVE;
    report[2] = SHORT_ACK_LEN as u8;
    report[3] = 0x00;
    report[4] = FRAME_END;
    report
}

/// Encodes a confirmed heartbeat command (`0x00`) into a 1024-byte zero-padded report.
pub fn encode_heartbeat_request() -> [u8; REPORT_SIZE] {
    encode_short_command(OPCODE_HEARTBEAT)
}

/// Encodes a confirmed hardware serial number query (`0x1D`) into a 1024-byte report.
pub fn encode_serial_request() -> [u8; REPORT_SIZE] {
    encode_short_command(OPCODE_SERIAL)
}

/// Encodes a confirmed firmware update/NetBar status query (`0x74`) into a 1024-byte report.
pub fn encode_firmware_status_request() -> [u8; REPORT_SIZE] {
    encode_short_command(OPCODE_FW_STATUS)
}

/// Encodes a confirmed keyboard reboot command (`0xFF`) into a 1024-byte report.
pub fn encode_reboot_request() -> [u8; REPORT_SIZE] {
    encode_short_command(OPCODE_REBOOT)
}

/// Encodes a confirmed DFU bootloader entry command (`0xFC`) into a 1024-byte report.
pub fn encode_enter_dfu_request() -> [u8; REPORT_SIZE] {
    encode_short_command(OPCODE_ENTER_DFU)
}

/// Encodes a confirmed manual calibration stream start (`true`) or stop (`false`) frame (`0xFE`).
pub fn encode_calibration_request(start: bool) -> [u8; REPORT_SIZE] {
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_CALIBRATION;
    report[2] = CALIBRATION_CMD_LEN as u8;
    report[3] = 0x00;
    report[4] = u8::from(start);
    report[5] = FRAME_END;
    report
}

fn encode_short_command(opcode: u8) -> [u8; REPORT_SIZE] {
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = opcode;
    report[2] = SHORT_ACK_LEN as u8;
    report[3] = 0x00;
    report[4] = FRAME_END;
    report
}

/// Encodes a confirmed profile switch command (`0xC0`) into a 1024-byte zero-padded report.
pub fn encode_profile_switch_request(profile_index: u8) -> Result<[u8; REPORT_SIZE], Error> {
    if usize::from(profile_index) >= PROFILE_COUNT {
        return Err(Error::InvalidParameter(format!(
            "profile index {profile_index} out of range 0..{PROFILE_COUNT}"
        )));
    }
    let mut report = [0u8; REPORT_SIZE];
    report[0] = FRAME_START;
    report[1] = OPCODE_CONFIG_CHANGE;
    report[2] = CONFIG_SWITCH_FRAME_LEN as u8;
    report[3] = 0x00;
    report[4] = profile_index;
    report[5] = FRAME_END;
    Ok(report)
}

/// Decodes and validates a 1024-byte inbound HID report.
pub fn decode_input_report(report: &[u8]) -> Result<InboundFrame, Error> {
    if report.len() < SHORT_ACK_LEN {
        return Err(Error::InvalidFrame(format!(
            "input report too short: {} bytes",
            report.len()
        )));
    }
    if report[0] != FRAME_START {
        return Err(Error::InvalidFrame(format!(
            "invalid start marker 0x{:02X}, expected 0x{:02X}",
            report[0], FRAME_START
        )));
    }

    let opcode = report[1];
    let plen = usize::from(u16::from_le_bytes([report[2], report[3]]));
    if plen < SHORT_ACK_LEN || plen > report.len() || plen > REPORT_SIZE {
        return Err(Error::InvalidFrame(format!(
            "invalid logical frame length {plen} for opcode 0x{opcode:02X}"
        )));
    }

    match opcode {
        OPCODE_READ | OPCODE_READ_ALT => decode_read_response(report, opcode, plen),
        OPCODE_WRITE => decode_short_ack(report, plen, InboundFrame::WriteAck),
        OPCODE_SAVE => decode_short_ack(report, plen, InboundFrame::SaveAck),
        OPCODE_REBOOT => decode_short_ack(report, plen, InboundFrame::RebootAck),
        OPCODE_SERIAL => decode_serial_response(report, plen),
        OPCODE_FW_STATUS => decode_fw_status_response(report, plen),
        OPCODE_TELEMETRY => decode_telemetry_frame(report, plen),
        OPCODE_CONFIG_CHANGE => decode_config_change(report, plen),
        other => Err(Error::UnexpectedResponse(format!(
            "unrecognized inbound opcode 0x{other:02X}"
        ))),
    }
}

fn decode_serial_response(report: &[u8], plen: usize) -> Result<InboundFrame, Error> {
    if plen != SERIAL_FRAME_LEN {
        return Err(Error::InvalidFrame(format!(
            "serial response frame length {plen}, expected {SERIAL_FRAME_LEN}"
        )));
    }
    if report[SERIAL_FRAME_LEN - 1] != FRAME_END {
        return Err(Error::InvalidFrame(format!(
            "invalid serial response end marker 0x{:02X}",
            report[SERIAL_FRAME_LEN - 1]
        )));
    }
    let mut hex = String::with_capacity(SERIAL_BYTES_LEN * 2);
    for byte in &report[4..4 + SERIAL_BYTES_LEN] {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(InboundFrame::SerialNumber(hex))
}

fn decode_fw_status_response(report: &[u8], plen: usize) -> Result<InboundFrame, Error> {
    if report[plen - 1] != FRAME_END {
        return Err(Error::InvalidFrame(format!(
            "invalid firmware status end marker 0x{:02X}",
            report[plen - 1]
        )));
    }
    Ok(InboundFrame::FirmwareStatusAck)
}

fn decode_short_ack(
    report: &[u8],
    plen: usize,
    frame: InboundFrame,
) -> Result<InboundFrame, Error> {
    if plen != SHORT_ACK_LEN {
        return Err(Error::InvalidFrame(format!(
            "ack frame length {plen}, expected {SHORT_ACK_LEN}"
        )));
    }
    if report[SHORT_ACK_LEN - 1] != FRAME_END {
        return Err(Error::InvalidFrame(format!(
            "invalid ack end marker 0x{:02X}",
            report[SHORT_ACK_LEN - 1]
        )));
    }
    Ok(frame)
}

fn verify_frame_crc_and_end(report: &[u8], plen: usize) -> Result<(), Error> {
    if report[plen - 1] != FRAME_END {
        return Err(Error::InvalidFrame(format!(
            "invalid end marker 0x{:02X} at offset {}, expected 0x{:02X}",
            report[plen - 1],
            plen - 1,
            FRAME_END
        )));
    }
    let expected = u16::from_le_bytes([report[plen - 3], report[plen - 2]]);
    let actual = crc16_modbus(&report[..plen - 3]);
    if expected != actual {
        return Err(Error::ChecksumMismatch { expected, actual });
    }
    Ok(())
}

fn decode_read_response(report: &[u8], opcode: u8, plen: usize) -> Result<InboundFrame, Error> {
    if plen < 13 {
        return Err(Error::InvalidFrame(format!(
            "read response frame length {plen} is below minimum 13 bytes"
        )));
    }
    verify_frame_crc_and_end(report, plen)?;

    let address = u32::from_le_bytes([report[4], report[5], report[6], report[7]]);
    let data_len = usize::from(u16::from_be_bytes([report[8], report[9]]));
    if plen != 13 + data_len {
        return Err(Error::InvalidFrame(format!(
            "read response header length {data_len} conflicts with frame length {plen}"
        )));
    }

    let payload = report[10..10 + data_len].to_vec();
    Ok(InboundFrame::ReadResponse {
        opcode,
        address,
        payload,
    })
}

fn decode_telemetry_frame(report: &[u8], plen: usize) -> Result<InboundFrame, Error> {
    if plen != TELEMETRY_1001_LEN && plen != TELEMETRY_979_LEN {
        return Err(Error::InvalidFrame(format!(
            "unsupported telemetry frame length {plen}, expected {TELEMETRY_1001_LEN} or {TELEMETRY_979_LEN}"
        )));
    }
    verify_frame_crc_and_end(report, plen)?;

    if plen == TELEMETRY_979_LEN {
        // 979-byte frame holds 6 consecutive 81-key u16 LE samples averaged per key.
        let mut raw_adc = Vec::with_capacity(KEY_COUNT);
        for key in 0..KEY_COUNT {
            let mut sum: u32 = 0;
            for sample in 0..6 {
                let off = 4 + (sample * KEY_COUNT + key) * 2;
                sum += u32::from(u16::from_le_bytes([report[off], report[off + 1]]));
            }
            raw_adc.push((sum / 6) as u16);
        }
        return Ok(InboundFrame::Telemetry(TelemetryFrame {
            raw_adc,
            heights_um: Vec::new(),
            averaged: true,
        }));
    }

    let mut raw_adc = Vec::with_capacity(KEY_COUNT);
    let mut heights_um = Vec::with_capacity(KEY_COUNT);
    let raw_start = 4;
    let height_start = raw_start + KEY_COUNT * 2;

    for i in 0..KEY_COUNT {
        let r_off = raw_start + i * 2;
        let h_off = height_start + i * 2;
        raw_adc.push(u16::from_le_bytes([report[r_off], report[r_off + 1]]));
        heights_um.push(u16::from_le_bytes([report[h_off], report[h_off + 1]]));
    }

    Ok(InboundFrame::Telemetry(TelemetryFrame {
        raw_adc,
        heights_um,
        averaged: false,
    }))
}

fn decode_config_change(report: &[u8], plen: usize) -> Result<InboundFrame, Error> {
    if plen != 6 {
        return Err(Error::InvalidFrame(format!(
            "config change notification length {plen}, expected 6"
        )));
    }
    if report[5] != FRAME_END {
        return Err(Error::InvalidFrame(format!(
            "invalid config change end marker 0x{:02X}",
            report[5]
        )));
    }
    Ok(InboundFrame::ConfigChanged {
        profile_index: report[4],
    })
}
