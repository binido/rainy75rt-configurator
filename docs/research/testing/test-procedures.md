# Test Procedures

## 1. Read-only hardware verification (used for this research)

**Safety constraint:** only commands verified from the live Rainy 75 RT code
and strictly read-only were permitted: heartbeat `0x00` and read `0x04` to
addresses in the `0x352F` memory map. No write/save/reset/calibration/DFU/
reboot/profile-switch/serial/status commands were sent.

### Environment

- Host: Linux, `/dev/hidraw10` (`crw-rw---- root:plugdev`, user in `plugdev`).
- Device: `0003:36B0:352F`, `Wob Lab Rainy 75 RT`, `HID_UNIQ=20240728`,
  `usb-0000:00:14.0-10.3/input2`.
- Scripts (scratch, outside repo):
  - `probe/readonly_probe2.py` — heartbeat + 25 reads, full response capture.
  - `probe/heartbeat_timing.py` — heartbeat-only burst timing/CRC capture.
  - `probe/readonly_probe.py` — initial exploratory probe.
- Scratch root:
  `/home/binido/.config/orca/agy-sessions/ec7a4cd2966bf52ba5f62396df4e731f/brain/bdbe3bde-bf5e-4085-b23d-e1fa91ffb86d/scratch/wobwxe-research/`

### Procedure

1. Enumerate sysfs and USB descriptors:
   ```bash
   lsusb -v -d 36b0:352f
   od -An -tx1 /sys/class/hidraw/hidraw{8,9,10,11}/device/report_descriptor
   ```
2. Open `/dev/hidraw10` with `O_RDWR | O_NONBLOCK`.
3. **Passive listen** for 1.5 s before any transmission — verify no
   unsolicited input reports (expect 0).
4. **Heartbeat test**:
   - Write 1024-byte report `[BE 00 05 00 ED] + 1019 zeros`.
   - Collect input reports for 2.5–3 s with timestamps.
   - Validate each 0xFD frame: `BE FD E9 03`, 1001-length field, CRC-16/MODBUS
     over first 998 bytes equals stored LE at 998–999, byte 1000 = `ED`.
   - Record frame count, interval timing, burst duration.
5. **Read tests** (each address once, in startup order):
   - Write 1024-byte report `[BE 04 0B 00 addrLE lenBE ED] + zeros`.
   - Drain input reports until a type `0x04` frame with `plen = len + 13`,
     valid CRC, and `ED` arrives (up to 0.8 s).
   - Save full 1024-byte response hex, header hex, payload hex, computed and
     stored CRC.
6. **Post-test passive listen** 3–4 s — confirm burst has ended (expect 0).
7. **Second heartbeat** — verify repeatable 50-frame burst and quiet tail.
8. Close fd; write JSON captures (`probe2.json`, `heartbeat-timing.json`).

### CRC self-check

- Compute CRC-16/MODBUS bitwise and table forms; assert
  `crc("123456789") == 0x4B37`, `table[1] == 0xC0C1`.
- Validate every captured frame before trusting payload.

### Decode procedure

- Decode read responses using RT config semantics: u16 LE arrays; signed
  sign-extension for bit-15 keycodes (`Bo`); lighting map `h[81]`; profile
  names zero-stripped UTF-8; calibration/currentConfig fields.
- Decode 0xFD frames: arrays of 81 u16 from offset 4 (raw ADC, height µm,
  additional arrays, trailing metadata).
- Map keycodes to names using the 219-entry RT keycode map extracted from the
  bundle (scratch `keycode-map.json`).

## 2. Read-only verification checklist for future hardware sessions

- [ ] `lsusb -d 36b0:352f -v`; confirm VID/PID/serial/interfaces unchanged.
- [ ] Read `firmwareVersion` (`0x800701E8`, 4 B) — matches expected firmware.
- [ ] Read all 25 startup regions; verify CRC/ED for every response.
- [ ] Verify currentConfig/name/body/performance/lighting matches decoded
      baseline in `hardware-results.md` (or record differences).
- [ ] Heartbeat burst: 50 frames, ~39.6 ms interval, all CRC valid; passive
      idle = 0 frames.
- [ ] Optional key-press test (only if user approves): confirm 0xFD height
      increases and percentage scaling matches `height_max_num`, with raw
      decreasing from top_value toward bot_value.

## 3. Future write/save tests (require explicit user approval — NOT performed)

Design for later authorized testing, in ascending risk order:

1. **Single key remap + readback**: write 2 bytes to `key_map + 2*i` (`0x03`),
   read back key_map; then reconnect/reset without Save to verify RAM-only
   behavior; then Save (`0x02`), power-cycle, read back.
2. **Write ack capture**: inspect the response frame type/length for `0x03`
   (expected ack type unknown), and for `0x02`.
3. **Lighting single switch toggle**: read `key_Rgb_public`, write one flag
   byte, read back, Save, power-cycle, read back.
4. **Profile name change + readback**; profile switch (`0xC0`) only after
   saving and with backup of all regions; verify config notification frame.
5. **Reset/reboot/factory recovery** last, only on a backup-restored unit:
   capture exit behavior, reconnect timing, and whether profile names/
   calibration/lighting reset.
6. **DFU/firmware update**: do not test until `.uf2` and recovery path are
   verified and user explicitly approves; capture exact `0xFC` response and
   USB re-enumeration, DLD disk behavior, and post-update version readback.

## 4. Automated test targets (for implementation phase)

- CRC-16/MODBUS implementation on empirical frames (hardware-results vectors).
- Read request builder (little-endian addr, big-endian len, no CRC, 1024
  padding).
- Write request builder (little-endian plen/addr, big-endian len, CRC LE, ED,
  padding).
- Response parser validation matrix: wrong start, wrong type, bad plen, bad
  CRC, wrong end, zero padding, type 0x01/0x04.
- 0xFD telemetry parser: 1001-byte raw/height arrays, 979-byte 6-sample
  averaging, CRC validation, padding.
- Decoders against captured payload hex from hardware-results (firmware
  v0.0.43, config names, 81-key keymap/Fn map, performance arrays, lighting
  bytes, calibration arrays, key body all 1).
- Profile name encode/decode (UTF-8, 64-byte slot, 10-char UI limit).
- Lighting mode encode/decode (`4*option+1` / `(raw-1)/4`) and LED map h.
- DKS/combo slot encode/decode using slot-0 captured bytes as default vector.
- Heartbeat scheduler semantics (burst vs. 1 Hz loop) mocked in unit tests.
- Error handling: timeout, retry count, invalid response, missing device,
  disconnect/reconnect events.
