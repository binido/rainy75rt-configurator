use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::model::{FirmwareEdition, FirmwareVersion};
use crate::protocol::{PRODUCT_ID, VENDOR_ID};

/// Fixed size of every UF2 block in bytes.
pub const UF2_BLOCK_SIZE: usize = 512;
pub const UF2_MAGIC_START0: u32 = 0x0A32_4655;
pub const UF2_MAGIC_START1: u32 = 0x9E5D_5157;
pub const UF2_MAGIC_END: u32 = 0x0AB1_6F30;
pub const UF2_FLAG_FAMILY_ID_PRESENT: u32 = 0x0000_2000;
/// Maximum UF2 file size accepted for Rainy 75 RT (2 MiB).
pub const UF2_MAX_FILE_SIZE: usize = 2 * 1024 * 1024;
/// Confirmed UF2 family ID shared by Rainy 75 RT (HPMicro HPM53xx) firmware images.
pub const RAINY75RT_UF2_FAMILY_ID: u32 = 0x0B4D_5075;
/// Start of application flash written by Rainy 75 RT UF2 images (above the TinyUF2 bootloader).
pub const RAINY75RT_APP_FLASH_START: u32 = 0x8004_0000;
/// Upper inclusive limit of application flash (strictly below `0x80070000` calibration/config).
pub const RAINY75RT_APP_FLASH_END: u32 = 0x8006_FFFF;

/// Confirmed USB identity exposed by the Rainy 75 RT TinyUF2 bootloader (`0xFC`).
pub const DFU_BOOTLOADER_VID: u16 = 0x34B7;
pub const DFU_BOOTLOADER_PID: u16 = 0x1001;
pub const DFU_BOARD_ID: &str = "FIBO_75";
pub const DFU_VOLUME_LABELS: &[&str] = &["RainyDLD", "DLD"];

/// Metadata entry for a verified official WOBKEY Rainy 75 RT `.uf2` hash (no binary bundled).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownOfficialUf2 {
    pub label: &'static str,
    pub edition: FirmwareEdition,
    pub sha256: &'static str,
    pub expected_bytes: usize,
    pub expected_blocks: u32,
}

/// Verified official `.uf2` SHA-256 checksums for Rainy 75 RT (`0x352F`).
pub const KNOWN_OFFICIAL_UF2_IMAGES: &[KnownOfficialUf2] = &[KnownOfficialUf2 {
    label: "v0.0.47 (Standard)",
    edition: FirmwareEdition::Standard,
    sha256: "a11ac0d62e105702ccea5704461754636a2a86569e3883d4f5b8b41ea5a783a5",
    expected_bytes: 153_088,
    expected_blocks: 299,
}];

/// Validated structural and identity metadata extracted from a local `.uf2` firmware file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidatedUf2Info {
    pub file_size: usize,
    pub block_count: u32,
    pub payload_bytes: usize,
    pub family_id: u32,
    pub start_address: u32,
    pub end_address: u32,
    pub edition: FirmwareEdition,
    pub product_string: String,
    pub sha256: String,
    pub known_official: bool,
    pub known_label: Option<String>,
}

/// Bootloader metadata parsed from `INFO_UF2.TXT` on the mounted DFU volume.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DfuBootloaderInfo {
    pub bootloader: String,
    pub model: String,
    pub board_id: String,
    pub date: Option<String>,
    pub volume_label: Option<String>,
}

/// Platform capability report for active `0xFC` DFU flashing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareFlashSupport {
    pub active_flash_supported: bool,
    pub platform: String,
    pub reason: Option<String>,
}

/// Outcome returned after completing a guarded Linux DFU firmware update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareFlashResult {
    pub previous_firmware: FirmwareVersion,
    pub current_firmware: FirmwareVersion,
    pub uf2: ValidatedUf2Info,
    pub bootloader: DfuBootloaderInfo,
    pub backup_path: String,
}

/// Reports whether active DFU flashing is enabled on the current OS build.
pub fn is_active_dfu_supported() -> bool {
    cfg!(target_os = "linux")
}

/// Describes active DFU flashing support on the current platform.
pub fn firmware_flash_support() -> FirmwareFlashSupport {
    if is_active_dfu_supported() {
        FirmwareFlashSupport {
            active_flash_supported: true,
            platform: std::env::consts::OS.to_owned(),
            reason: None,
        }
    } else {
        FirmwareFlashSupport {
            active_flash_supported: false,
            platform: std::env::consts::OS.to_owned(),
            reason: Some(
                "Active DFU flashing is enabled only on Linux until verified on physical Windows and macOS hardware. Local .uf2 validation and full backups remain available."
                    .to_owned(),
            ),
        }
    }
}

/// Computes lowercase hex SHA-256 per RFC 6234 without extra crate dependencies.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity((data.len() + 9).div_ceil(64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        use std::fmt::Write as _;
        let _ = write!(out, "{word:08x}");
    }
    out
}

/// Strictly validates a local Rainy 75 RT (`0x352F`) `.uf2` image before any DFU action.
pub fn validate_uf2_image(bytes: &[u8]) -> Result<ValidatedUf2Info, Error> {
    if bytes.is_empty() {
        return Err(Error::InvalidParameter("UF2 file is empty".to_owned()));
    }
    if bytes.len() > UF2_MAX_FILE_SIZE {
        return Err(Error::InvalidParameter(format!(
            "UF2 file size {} bytes exceeds 2 MiB limit",
            bytes.len()
        )));
    }
    if !bytes.len().is_multiple_of(UF2_BLOCK_SIZE) {
        return Err(Error::InvalidParameter(format!(
            "UF2 file size {} is not a multiple of {UF2_BLOCK_SIZE} bytes",
            bytes.len()
        )));
    }

    let total_blocks = (bytes.len() / UF2_BLOCK_SIZE) as u32;
    let mut min_addr = u32::MAX;
    let mut max_end_addr = 0u32;
    let mut payload = Vec::with_capacity(bytes.len() / 2);

    for (idx, blk) in bytes.as_chunks::<UF2_BLOCK_SIZE>().0.iter().enumerate() {
        let magic0 = u32::from_le_bytes([blk[0], blk[1], blk[2], blk[3]]);
        let magic1 = u32::from_le_bytes([blk[4], blk[5], blk[6], blk[7]]);
        let flags = u32::from_le_bytes([blk[8], blk[9], blk[10], blk[11]]);
        let target_addr = u32::from_le_bytes([blk[12], blk[13], blk[14], blk[15]]);
        let payload_size = u32::from_le_bytes([blk[16], blk[17], blk[18], blk[19]]);
        let block_no = u32::from_le_bytes([blk[20], blk[21], blk[22], blk[23]]);
        let num_blocks = u32::from_le_bytes([blk[24], blk[25], blk[26], blk[27]]);
        let family_id = u32::from_le_bytes([blk[28], blk[29], blk[30], blk[31]]);
        let magic_end = u32::from_le_bytes([blk[508], blk[509], blk[510], blk[511]]);

        if magic0 != UF2_MAGIC_START0 || magic1 != UF2_MAGIC_START1 || magic_end != UF2_MAGIC_END {
            return Err(Error::InvalidParameter(format!(
                "invalid UF2 magic markers in block {idx}"
            )));
        }
        if (flags & UF2_FLAG_FAMILY_ID_PRESENT) == 0 {
            return Err(Error::InvalidParameter(format!(
                "UF2 block {idx} is missing the family ID flag (0x2000)"
            )));
        }
        if family_id != RAINY75RT_UF2_FAMILY_ID {
            return Err(Error::InvalidParameter(format!(
                "UF2 block {idx} targets family 0x{family_id:08X}, expected Rainy 75 RT 0x{RAINY75RT_UF2_FAMILY_ID:08X}"
            )));
        }
        if block_no != idx as u32 || num_blocks != total_blocks {
            return Err(Error::InvalidParameter(format!(
                "UF2 block sequence mismatch at block {idx} (block_no={block_no}, num_blocks={num_blocks}, total={total_blocks})"
            )));
        }
        if payload_size == 0 || payload_size > 476 {
            return Err(Error::InvalidParameter(format!(
                "UF2 block {idx} has invalid payload size {payload_size}"
            )));
        }

        let end_addr = target_addr
            .checked_add(payload_size)
            .ok_or_else(|| Error::InvalidParameter("UF2 target address overflow".to_owned()))?;
        // Reject images that touch the bootloader (< 0x80040000) or config/calibration (>= 0x80070000).
        if target_addr < RAINY75RT_APP_FLASH_START || end_addr - 1 > RAINY75RT_APP_FLASH_END {
            return Err(Error::InvalidParameter(format!(
                "UF2 block {idx} address range 0x{target_addr:08X}..0x{end_addr:08X} is outside Rainy 75 RT app flash 0x{RAINY75RT_APP_FLASH_START:08X}..=0x{RAINY75RT_APP_FLASH_END:08X}"
            )));
        }

        min_addr = min_addr.min(target_addr);
        max_end_addr = max_end_addr.max(end_addr);
        payload.extend_from_slice(&blk[32..32 + payload_size as usize]);
    }

    // All 81-key RT variants share family ID 0x0B4D5075, so also check embedded USB VID:PID.
    let expected_vid_pid = vid_pid_le_bytes(VENDOR_ID, PRODUCT_ID);
    if !contains_subslice(&payload, &expected_vid_pid) {
        return Err(Error::InvalidParameter(
            "UF2 payload does not contain the Rainy 75 RT USB VID:PID (36B0:352F)".to_owned(),
        ));
    }
    for other_pid in [0x3530u16, 0x3531u16, 0x343Fu16] {
        let other_pair = vid_pid_le_bytes(VENDOR_ID, other_pid);
        if contains_subslice(&payload, &other_pair) {
            return Err(Error::InvalidParameter(format!(
                "UF2 payload contains non-352F variant PID 0x{other_pid:04X}"
            )));
        }
    }

    // Standard firmware embeds UTF-16LE "Rainy 75 RT " while NetBar embeds "Rainy-75 RT ".
    let std_marker = utf16le_bytes("Rainy 75 RT ");
    let netbar_marker = utf16le_bytes("Rainy-75 RT ");
    let has_std = contains_subslice(&payload, &std_marker);
    let has_netbar = contains_subslice(&payload, &netbar_marker);
    let (edition, product_string) = match (has_std, has_netbar) {
        (true, false) => (FirmwareEdition::Standard, "Rainy 75 RT ".to_owned()),
        (false, true) => (FirmwareEdition::NetBar, "Rainy-75 RT ".to_owned()),
        _ => {
            return Err(Error::InvalidParameter(
                "UF2 payload does not contain an unambiguous Rainy 75 RT Standard or NetBar USB product string"
                    .to_owned(),
            ));
        }
    };

    let sha256 = sha256_hex(bytes);
    let known = KNOWN_OFFICIAL_UF2_IMAGES.iter().find(|entry| {
        entry.sha256 == sha256
            && entry.edition == edition
            && entry.expected_bytes == bytes.len()
            && entry.expected_blocks == total_blocks
    });

    Ok(ValidatedUf2Info {
        file_size: bytes.len(),
        block_count: total_blocks,
        payload_bytes: payload.len(),
        family_id: RAINY75RT_UF2_FAMILY_ID,
        start_address: min_addr,
        end_address: max_end_addr,
        edition,
        product_string,
        sha256,
        known_official: known.is_some(),
        known_label: known.map(|entry| entry.label.to_owned()),
    })
}

/// Checks that a validated `.uf2` matches the connected keyboard's edition and hash policy.
pub fn verify_uf2_compatible_with_device(
    uf2: &ValidatedUf2Info,
    device_edition: FirmwareEdition,
    device_product: Option<&str>,
    allow_unknown_hash: bool,
) -> Result<(), Error> {
    if device_edition == FirmwareEdition::Unknown {
        return Err(Error::InvalidParameter(
            "could not determine keyboard firmware edition via 0x74; refusing to flash".to_owned(),
        ));
    }
    if uf2.edition != device_edition {
        return Err(Error::InvalidParameter(format!(
            "UF2 edition ({:?}) does not match connected keyboard edition ({:?})",
            uf2.edition, device_edition
        )));
    }
    if let Some(product) = device_product {
        let trimmed = product.trim();
        let expected_trimmed = uf2.product_string.trim();
        if !trimmed.is_empty() && trimmed != expected_trimmed {
            return Err(Error::InvalidParameter(format!(
                "connected USB product '{trimmed}' does not match UF2 product '{expected_trimmed}'"
            )));
        }
    }
    if !uf2.known_official && !allow_unknown_hash {
        return Err(Error::InvalidParameter(format!(
            "UF2 SHA-256 {} is not in the verified official hash list (explicit override required because the bootloader does not verify firmware signatures)",
            uf2.sha256
        )));
    }
    Ok(())
}

/// Parses and verifies `INFO_UF2.TXT` from a mounted Rainy 75 RT TinyUF2 bootloader volume.
pub fn parse_info_uf2_txt(text: &str) -> Result<DfuBootloaderInfo, Error> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let bootloader = lines
        .next()
        .ok_or_else(|| Error::InvalidParameter("INFO_UF2.TXT is empty".to_owned()))?
        .to_owned();
    if !bootloader.contains("UF2") {
        return Err(Error::InvalidParameter(format!(
            "unexpected INFO_UF2.TXT header '{bootloader}'"
        )));
    }

    let mut model = None;
    let mut board_id = None;
    let mut date = None;
    for line in lines {
        if let Some((key, val)) = line.split_once(':') {
            let v = val.trim().to_owned();
            match key.trim() {
                "Model" => model = Some(v),
                "Board-ID" => board_id = Some(v),
                "Date" => date = Some(v),
                _ => {}
            }
        }
    }

    let board = board_id
        .ok_or_else(|| Error::InvalidParameter("INFO_UF2.TXT missing Board-ID".to_owned()))?;
    if board != DFU_BOARD_ID {
        return Err(Error::InvalidParameter(format!(
            "DFU volume Board-ID is '{board}', expected Rainy 75 RT '{DFU_BOARD_ID}'"
        )));
    }

    Ok(DfuBootloaderInfo {
        bootloader,
        model: model.unwrap_or_else(|| board.clone()),
        board_id: board,
        date,
        volume_label: None,
    })
}

fn vid_pid_le_bytes(vid: u16, pid: u16) -> [u8; 4] {
    let v = vid.to_le_bytes();
    let p = pid.to_le_bytes();
    [v[0], v[1], p[0], p[1]]
}

fn utf16le_bytes(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|win| win == needle)
}

/// Waits for the Rainy 75 RT TinyUF2 mass-storage volume on Linux, verifies `INFO_UF2.TXT`, writes
/// `uf2_bytes` sequentially, and waits for `36B0:352F` HID re-enumeration.
#[cfg(target_os = "linux")]
pub fn wait_and_flash_linux_dfu(
    uf2_bytes: &[u8],
    filename: &str,
    wait_timeout: Duration,
) -> Result<DfuBootloaderInfo, Error> {
    use std::fs::OpenOptions;
    use std::io::Write as _;
    use std::path::PathBuf;
    use std::process::Command;
    use std::thread;

    use crate::transport::enumerate_devices;

    let safe_name = sanitize_uf2_filename(filename);

    // Wait for the USB removable TinyUF2 block device (label RainyDLD or DLD) to appear.
    let deadline = Instant::now() + wait_timeout;
    let (dev_path, label, existing_mount) = loop {
        if let Some(found) = find_linux_dfu_block_device()? {
            break found;
        }
        if Instant::now() >= deadline {
            return Err(Error::Transport(
                "timed out waiting for RainyDLD / DLD USB UF2 bootloader drive after 0xFC"
                    .to_owned(),
            ));
        }
        thread::sleep(Duration::from_millis(250));
    };

    let (mountpoint, mounted_by_us) = if let Some(mp) = existing_mount {
        (PathBuf::from(mp), false)
    } else {
        let mp = mount_linux_dfu_volume(&dev_path)?;
        (PathBuf::from(mp), true)
    };

    let info_path = mountpoint.join("INFO_UF2.TXT");
    let info_text = std::fs::read_to_string(&info_path).map_err(|err| {
        if mounted_by_us {
            let _ = Command::new("udisksctl")
                .args(["unmount", "-b", &dev_path])
                .output();
        }
        Error::Transport(format!(
            "failed reading {}: {err}",
            info_path.to_string_lossy()
        ))
    })?;
    let mut bootloader = match parse_info_uf2_txt(&info_text) {
        Ok(info) => info,
        Err(err) => {
            if mounted_by_us {
                let _ = Command::new("udisksctl")
                    .args(["unmount", "-b", &dev_path])
                    .output();
            }
            return Err(err);
        }
    };
    bootloader.volume_label = Some(label);

    let dst_path = mountpoint.join(&safe_name);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&dst_path)
        .map_err(|err| {
            Error::Transport(format!(
                "failed opening {} for UF2 write: {err}",
                dst_path.to_string_lossy()
            ))
        })?;

    // TinyUF2 immediately reboots USB upon receiving the final UF2 block, so EIO/ENODEV/EROFS on
    // the last chunk or sync_all is expected and confirmed below via HID re-enumeration.
    const CHUNK_SIZE: usize = 4096;
    let mut written_before = 0usize;
    for chunk in uf2_bytes.chunks(CHUNK_SIZE) {
        match file.write_all(chunk) {
            Ok(()) => {
                written_before += chunk.len();
            }
            Err(err) => {
                let near_end = written_before + CHUNK_SIZE >= uf2_bytes.len();
                if near_end && is_expected_dfu_reboot_io_error(&err) {
                    break;
                }
                return Err(Error::Transport(format!(
                    "UF2 write failed at {written_before}/{} bytes: {err}",
                    uf2_bytes.len()
                )));
            }
        }
    }
    if let Err(err) = file.sync_all()
        && !is_expected_dfu_reboot_io_error(&err)
    {
        return Err(Error::Transport(format!("UF2 sync failed: {err}")));
    }
    drop(file);

    // Wait for Rainy 75 RT (36B0:352F) to boot the new firmware and re-enumerate over USB HID.
    let reenum_deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Ok(devs) = enumerate_devices()
            && !devs.is_empty()
        {
            thread::sleep(Duration::from_millis(700));
            return Ok(bootloader);
        }
        if Instant::now() >= reenum_deadline {
            return Err(Error::Transport(
                "UF2 transfer finished, but Rainy 75 RT (36B0:352F) did not re-enumerate within 20 s; check USB connection"
                    .to_owned(),
            ));
        }
        thread::sleep(Duration::from_millis(300));
    }
}

/// Rejects active DFU flashing on platforms that have not been verified on physical hardware.
#[cfg(not(target_os = "linux"))]
pub fn wait_and_flash_linux_dfu(
    _uf2_bytes: &[u8],
    _filename: &str,
    _wait_timeout: Duration,
) -> Result<DfuBootloaderInfo, Error> {
    Err(Error::InvalidParameter(
        "active DFU flashing is disabled on this OS until verified on physical hardware".to_owned(),
    ))
}

#[cfg(target_os = "linux")]
fn is_expected_dfu_reboot_io_error(err: &std::io::Error) -> bool {
    matches!(err.raw_os_error(), Some(5 | 19 | 30 | 32 | 108))
}

#[cfg(target_os = "linux")]
fn sanitize_uf2_filename(name: &str) -> String {
    let base = std::path::Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("firmware.uf2");
    let cleaned: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if cleaned.ends_with(".uf2") && cleaned.len() > 4 {
        cleaned
    } else {
        "firmware.uf2".to_owned()
    }
}

#[cfg(target_os = "linux")]
fn find_linux_dfu_block_device() -> Result<Option<(String, String, Option<String>)>, Error> {
    use std::process::Command;

    let output = Command::new("lsblk")
        .args([
            "-P",
            "-o",
            "NAME,PATH,RM,FSTYPE,LABEL,TRAN,MODEL,MOUNTPOINT",
        ])
        .output()
        .map_err(|err| Error::Transport(format!("failed running lsblk: {err}")))?;
    if !output.status.success() {
        return Err(Error::Transport(format!(
            "lsblk exited with status {}",
            output.status
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let pairs = parse_lsblk_pairs(line);
        let tran = pairs.get("TRAN").map(String::as_str).unwrap_or("");
        let rm = pairs.get("RM").map(String::as_str).unwrap_or("");
        let fstype = pairs.get("FSTYPE").map(String::as_str).unwrap_or("");
        let label = pairs.get("LABEL").map(String::as_str).unwrap_or("");
        let model = pairs.get("MODEL").map(String::as_str).unwrap_or("");
        let path = pairs.get("PATH").map(String::as_str).unwrap_or("");
        let mp = pairs.get("MOUNTPOINT").filter(|s| !s.is_empty()).cloned();

        let label_ok = DFU_VOLUME_LABELS.contains(&label);
        let model_ok = model.contains("UF2") || model.contains("Bootloader");
        if tran == "usb"
            && rm == "1"
            && fstype == "vfat"
            && label_ok
            && model_ok
            && !path.is_empty()
        {
            return Ok(Some((path.to_owned(), label.to_owned(), mp)));
        }
    }
    Ok(None)
}

#[cfg(target_os = "linux")]
fn parse_lsblk_pairs(line: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let mut rest = line.trim();
    while !rest.is_empty() {
        let Some(eq) = rest.find('=') else {
            break;
        };
        let key = rest[..eq].trim().to_owned();
        rest = &rest[eq + 1..];
        if let Some(after_open) = rest.strip_prefix('"') {
            if let Some(end_quote) = after_open.find('"') {
                let val = after_open[..end_quote].trim().to_owned();
                map.insert(key, val);
                rest = after_open[end_quote + 1..].trim_start();
            } else {
                break;
            }
        } else {
            break;
        }
    }
    map
}

#[cfg(target_os = "linux")]
fn mount_linux_dfu_volume(dev_path: &str) -> Result<String, Error> {
    use std::process::Command;

    let mut out = Command::new("udisksctl")
        .args(["mount", "-b", dev_path, "--options", "sync"])
        .output()
        .map_err(|err| {
            Error::Transport(format!(
                "failed invoking udisksctl to mount {dev_path}: {err}"
            ))
        })?;
    if !out.status.success() {
        out = Command::new("udisksctl")
            .args(["mount", "-b", dev_path])
            .output()
            .map_err(|err| {
                Error::Transport(format!(
                    "failed invoking udisksctl fallback for {dev_path}: {err}"
                ))
            })?;
    }
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(Error::Transport(format!(
            "udisksctl failed mounting {dev_path}: {}",
            stderr.trim()
        )));
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mp = stdout
        .split(" at ")
        .nth(1)
        .map(|s| s.trim().trim_end_matches('.').to_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            Error::Transport(format!(
                "could not parse mountpoint from udisksctl output: {}",
                stdout.trim()
            ))
        })?;
    Ok(mp)
}
