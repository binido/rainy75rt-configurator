# Hardware Verification Results — Physical Rainy 75 RT

Executed 2027-01-01 UTC against `/dev/hidraw10`
(`0003:36B0:352F`, `Wob Lab Rainy 75 RT`, serial `20240728`).

**Safety attestation:** all transmitted frames were either heartbeat
`[BE 00 05 00 ED]` or read commands `[BE 04 0B 00 addrLE lenBE ED]` to the 25
addresses verified from the live Rainy 75 RT config. Zero write, save, reset,
calibration, DFU, reboot, profile-switch, serial, or status-query commands were
sent.

## Probe summary

| Check                                                | Result                                                                       |
| ---------------------------------------------------- | ---------------------------------------------------------------------------- |
| Passive listen 1.5 s before TX                       | 0 input reports                                                              |
| Heartbeat write length                               | 1024 bytes (direct hidraw write, no report-ID prefix)                        |
| Heartbeat response                                   | 50 `0xFD` telemetry frames (burst), all CRC valid                            |
| Telemetry frame interval                             | 39.5–39.7 ms (avg 39.6 ms ≈ 25.25 Hz)                                        |
| Burst duration/count                                 | ~2 s / 50 frames per heartbeat; 1 Hz heartbeat keeps stream continuous       |
| Passive listen after burst                           | 0 frames                                                                     |
| Read commands sent                                   | 25                                                                           |
| Read responses matched                               | 25/25 (type `0x04`, exact plen, CRC valid, `0xED` valid)                     |
| Trailing non-zero bytes after `plen` in any response | 0                                                                            |
| Total RX frames (probe2)                             | 50 heartbeat telemetry + 25 read responses (+ telemetry during timing tests) |

Probe scripts/raw data: scratch `probe/readonly_probe2.py`,
`probe/probe2.json`, `probe/heartbeat_timing.py`,
`probe/heartbeat-timing.json`, `probe/telemetry-frame.bin`.

## All 25 live read responses (header + payload + CRC)

Every row: response header is 10 bytes `be 04 plenLo plenHi addr0 addr1 addr2
addr3 lenHi lenLo`; payload at offset 10; CRC-16/Modbus over bytes `0..plen-4`
stored LE at `plen-3..plen-2`; `ed` at `plen-1`. All CRC values matched.

| #   | Region              | Address      | Requested len | Resp plen | CRC calc / stored  | Result summary                                      |
| --- | ------------------- | ------------ | ------------- | --------- | ------------------ | --------------------------------------------------- |
| 1   | `firmwareVersion`   | `0x800701E8` | 4             | 17        | `0x2197` / `97 21` | `[43,0,0,0]` → v0.0.43                              |
| 2   | `currentConfig`     | `0x800701F0` | 12            | 25        | `0x8998` / `98 89` | `[1,0,0,0,0,0,0,0,0,0,0,0]`                         |
| 3   | `key_body`          | `0x80070144` | 162           | 175       | `0x157F` / `7F 15` | all 81 u16 = `1`                                    |
| 4   | `key_configName`    | `0x80070268` | 256           | 269       | `0x34D5` / `D5 34` | 4 names: `Mac`, `Windows`, `默认配置3`, `默认配置4` |
| 5   | `top_value`         | `0x80070000` | 162           | 175       | `0x3261` / `61 32` | 81 u16 range 30293–31407                            |
| 6   | `bot_value`         | `0x800700A2` | 162           | 175       | `0x08EC` / `EC 08` | 81 u16 range 17405–21188                            |
| 7   | `key_map`           | `0x80080144` | 162           | 175       | `0x872A` / `2A 87` | 81 keycodes (see table below)                       |
| 8   | `key_map_fn`        | `0x800801E6` | 162           | 175       | `0x3F96` / `96 3F` | Fn layer map                                        |
| 9   | `key_map_cover`     | `0x8008097E` | 162           | 175       | `0x2DC3` / `C3 2D` | all 1000 (empty)                                    |
| 10  | `key_bind_mode`     | `0x80081DE0` | 81            | 94        | `0xD88D` / `8D D8` | all 0 (normal)                                      |
| 11  | `bind_key_setting`  | `0x80080D00` | 48            | 61        | `0xF8A7` / `A7 F8` | slot0 hex below                                     |
| 12  | `key_property`      | `0x80080654` | 81            | 94        | `0xFD8A` / `8A FD` | all 0 (Normal mode)                                 |
| 13  | `key_press`         | `0x80080288` | 162           | 175       | `0x14E7` / `E7 14` | all 50 (0.05 mm)                                    |
| 14  | `key_return`        | `0x8008032A` | 162           | 175       | `0x7170` / `70 71` | all 30 (0.03 mm)                                    |
| 15  | `key_topDead`       | `0x800803CC` | 162           | 175       | `0x6936` / `36 69` | all 1000 (1.0 mm)                                   |
| 16  | `key_bottomDead`    | `0x8008046E` | 162           | 175       | `0x7D8D` / `8D 7D` | all 0                                               |
| 17  | `key_normalPress`   | `0x80080510` | 162           | 175       | `0x836D` / `6D 83` | all 1600 (1.6 mm)                                   |
| 18  | `key_normalReturn`  | `0x800805B2` | 162           | 175       | `0xD58B` / `8B D5` | all 800 (0.8 mm)                                    |
| 19  | `key_press_pro`     | `0x80080798` | 162           | 175       | `0xB0FD` / `FD B0` | all 1000 (1.0 mm)                                   |
| 20  | `auto_calib_enable` | `0x80080B89` | 1             | 14        | `0x9978` / `78 99` | `[1]` enabled                                       |
| 21  | `key_RgbMode`       | `0x80080B1F` | 85            | 98        | `0xD651` / `51 D6` | all 0 (dynamic)                                     |
| 22  | `key_Rgb`           | `0x80080A20` | 255           | 268       | `0x7D52` / `52 7D` | all `ff` → all white                                |
| 23  | `key_Rgb_public`    | `0x80080B80` | 9             | 22        | `0x7DDC` / `DC 7D` | `[1,1,1,1,0,0,0,0,1]`                               |
| 24  | `key_dynamic`       | `0x80080B78` | 5             | 18        | `0x3F45` / `45 3F` | `[85,144,255,30,26]`                                |
| 25  | `tactile_light`     | `0x80080B8A` | 1             | 14        | `0x598A` / `8A 59` | `[0]` off                                           |

Note: in the first exploratory run (`probe-results.json`), `0xFD` frames
interleaved with the first few reads after the heartbeat burst; in
`probe2.json` (after the burst drained) every read returned its type-4
response as the first frame. Full per-row 1024-byte hex is in `probe2.json`;
selected vectors are reproduced in [../protocol/checksums.md](../protocol/checksums.md). Key vector
hex:

```
firmwareVersion (plen 17):
be041100e801078000042b0000009721ed

currentConfig (plen 25):
be041900f0010780000c0100000000000000000000009889ed

tactile_light (plen 14):
be040e008a0b08800001008a59ed

key_dynamic (plen 18):
be041200780b088000055590ff1e1a453fed

key_Rgb_public (plen 22):
be041600800b08800009010101010000000001dc7ded
```

`bind_key_setting` slot 0 (48 bytes, hex):

```
00000000000000000000000000000000e803e803e803e8036400b80b080018001000ffffffffffffffffffffffffff01
```

Interpreted via the documented DKS slot layout: trigger modes all 0; four empty
keycodes (1000 each); topJourney 100 (0.1 mm); bottomJourney 3000 (3.0 mm);
singleTime storage 8; delay storage 24; random storage 16; 13×`FF` padding;
cover 1. (All keys are mode 0, so this slot is inactive placeholder/default
data.)

## Telemetry sample and timing

One full 1024-byte telemetry frame (`probe/telemetry-frame.bin`):

```
header : be fd e9 03                      (plen = 1001 LE)
payload: bytes 4..997 (994 bytes)
crc    : fe 45                            (0x45FE LE)
end    : ed at byte 1000
padding: bytes 1001..1023 = 00
```

Payload uint16 LE groups (grouped 81 values each):

| Array           | Range/values in sample                                                                                              |
| --------------- | ------------------------------------------------------------------------------------------------------------------- |
| #0 raw ADC      | min 30287, max 31398; first 10: 30477, 30682, 30707, 30876, 30807, 30561, 30769, 30707, 30853, 30287                |
| #1 height (µm)  | min 0, max 5; first 10: 0,0,5,0,5,0,0,5,0,0                                                                         |
| #2              | identical copy of #0                                                                                                |
| #3              | alternate raw snapshot, slightly lower (e.g. first 10: 30431,30648,30661,30823,30760,30510,30700,30671,30772,30259) |
| #4              | all 0                                                                                                               |
| #5              | all 0                                                                                                               |
| trailing 11 u16 | `(0, 1, 487, 0, 0, 0, 0, 3321, 0, 0, 0)` in this frame; `(0,1,487,0,0,0,0,3240,0,0,0)` in another                   |

Heartbeat timing capture (`heartbeat-timing.json`):

- Burst 1: 40 frames in first 1.6 s at 39.6 ms interval (min 39.5, max 39.7
  over first 10 intervals); 10 more frames in following 1.0 s → 50 total;
  then quiet (10 frames accumulated over the quiet window, no further after
  reaching 50).
- Burst 2 (1 s later): 40 frames in 1.6 s + 10 in following 1.5 s; quiet after.
- Burst 3: 41 frames in 1.6 s due to timing boundary; same ~39.6 ms cadence.
- All frames CRC valid (`crc_ok: true`), plen 1001, type 0xFD.

## Live decoded per-key table (Confirmed)

Legend: `i` = physical key index; Main/Fn = decoded keycode names (empty =
1000 / `(empty)`); `fixed` = member of FnFixedKeys; `body` = switch type
(all 1 = 万磁王); mode all 0; `bind` all 0. Performance values uniform (see
above); top/bottom are calibration ADC values.

| i | Main | Fn | fixed | top | bot |
|---:|---|---|---||---:|---:|
| 0 | Esc | 5s_Reset | Y | 30356 | 18149 |
| 1 | F1 | ☀️- | | 30567 | 18449 |
| 2 | F2 | ☀️+ | | 30475 | 17405 |
| 3 | F3 | (empty) | | 30926 | 19149 |
| 4 | F4 | (empty) | | 30823 | 19546 |
| 5 | F5 | (empty) | | 30625 | 19133 |
| 6 | F6 | (empty) | | 30715 | 18891 |
| 7 | F7 | ⏮️ | | 30804 | 19902 |
| 8 | F8 | ⏯️ | | 30847 | 19480 |
| 9 | F9 | ⏭️ | | 30427 | 19000 |
| 10 | F10 | 🔇 | | 30473 | 18460 |
| 11 | F11 | 🔊- | | 30749 | 19332 |
| 12 | F12 | 🔊+ | | 30374 | 18279 |
| 13 | Del | wasd🔁arr | Y | 30313 | 18834 |
| 14 | Home | (empty) | | 30545 | 18790 |
| 15 | ` ~ | (empty) | | 30897 | 19644 |
| 16 | 1 ! | (empty) | | 31008 | 19001 |
| 17 | 2 @ | (empty) | | 30721 | 19195 |
| 18 | 3 # | (empty) | | 31090 | 20649 |
| 19 | 4 $ | (empty) | | 31034 | 18878 |
| 20 | 5 % | (empty) | | 30805 | 20121 |
| 21 | 6 ^ | (empty) | | 30761 | 18953 |
| 22 | 7 & | (empty) | | 30877 | 20249 |
| 23 | 8 * | (empty) | | 30830 | 18976 |
| 24 | 9 ( | (empty) | | 31064 | 19895 |
| 25 | 0 ) | (empty) | | 30809 | 18925 |
| 26 | - _ | (empty) | | 30477 | 19339 |
| 27 | = + | (empty) | | 30359 | 18796 |
| 28 | Backspace | 💡SW | Y | 30636 | 19081 |
| 29 | End | (empty) | | 30615 | 19403 |
| 30 | Tab | (empty) | | 30539 | 18687 |
| 31 | Q | (empty) | | 30651 | 19557 |
| 32 | W | (empty) | | 30525 | 18306 |
| 33 | E | (empty) | | 30699 | 18617 |
| 34 | R | (empty) | | 30894 | 19533 |
| 35 | T | (empty) | | 30557 | 18898 |
| 36 | Y | (empty) | | 30887 | 18702 |
| 37 | U | (empty) | | 30891 | 19934 |
| 38 | I | (empty) | | 31194 | 19789 |
| 39 | O | (empty) | | 31029 | 19968 |
| 40 | P | (empty) | | 30688 | 20206 |
| 41 | [ { | (empty) | | 30803 | 19519 |
| 42 | } ] | (empty) | | 30564 | 19253 |
| 43 | \ | | Next💡 | Y | 30293 | 18615 |
| 44 | PgUp | (empty) | | 30699 | 19162 |
| 45 | Caps | (empty) | | 30597 | 19320 |
| 46 | A | (empty) | | 30732 | 19151 |
| 47 | S | (empty) | | 30623 | 18692 |
| 48 | D | (empty) | | 30753 | 18846 |
| 49 | F | (empty) | | 30765 | 19069 |
| 50 | G | (empty) | | 30830 | 19722 |
| 51 | H | (empty) | | 30843 | 19227 |
| 52 | J | (empty) | | 30965 | 19208 |
| 53 | K | (empty) | | 30851 | 19070 |
| 54 | L | (empty) | | 31132 | 19449 |
| 55 | ; : | (empty) | | 30788 | 18753 |
| 56 | ' " | (empty) | | 30738 | 18763 |
| 57 | Enter | (empty) | | 30996 | 21111 |
| 58 | PgDn | (empty) | | 30424 | 18499 |
| 59 | LShift | (empty) | | 31021 | 20011 |
| 60 | Z | (empty) | | 30665 | 20306 |
| 61 | X | (empty) | | 31156 | 20631 |
| 62 | C | ⚙️1 | Y | 31003 | 20692 |
| 63 | V | (empty) | | 30607 | 19606 |
| 64 | B | (empty) | | 30534 | 19567 |
| 65 | N | (empty) | | 31407 | 21188 |
| 66 | M | ⚙️1 | | 31154 | 20021 |
| 67 | , < | (empty) | | 30777 | 18955 |
| 68 | . > | (empty) | | 30839 | 18727 |
| 69 | / ? | (empty) | | 30830 | 19480 |
| 70 | RShift | RShift | | 30543 | 18283 |
| 71 | ↑ | 💡+ | Y | 30844 | 19231 |
| 72 | LCtrl | LCtrl | | 30381 | 18362 |
| 73 | LWin | Win🔒 | Y | 30527 | 19250 |
| 74 | LAlt | LAlt | | 30512 | 19400 |
| 75 | Space | (empty) | | 30845 | 19557 |
| 76 | Fn | (empty) | | 30652 | 18913 |
| 77 | RCtrl | RCtrl | | 30699 | 18739 |
| 78 | ← | 💡Spd- | Y | 30878 | 18080 |
| 79 | ↓ | 💡- | Y | 31274 | 20405 |
| 80 | → | 💡Spd+ | Y | 30728 | 18193 |

Raw main-layer keycodes for all 81 indices (decimal, signed per decoder; 1000
empty; negative modifier values shown):

```
[41,58,59,60,61,62,63,64,65,66,67,68,69,76,74,53,30,31,32,33,34,35,36,37,38,39,45,46,42,77,
 43,20,26,8,21,23,28,24,12,18,19,47,48,49,75,57,4,22,7,9,10,11,13,14,15,51,52,40,78,-7,
 29,27,6,25,5,17,16,54,55,56,-3,82,-8,-5,-6,44,401,-4,80,81,79]
```

Raw Fn-layer keycodes:

```
[319,221,220,1000,1000,1000,1000,206,204,207,203,202,201,320,1000,1000,1000,1000,1000,
 1000,1000,1000,1000,1000,1000,1000,1000,1000,315,1000,1000,1000,1000,1000,1000,1000,
 1000,1000,1000,1000,1000,1000,1000,313,1000,1000,1000,1000,1000,1000,1000,1000,1000,
 1000,1000,1000,1000,1000,1000,1000,307,1000,1000,1000,307,1000,1000,1000,-3,311,-8,
 316,-6,1000,1000,-4,318,312,317]
```

## Other decoded live values

- **Firmware:** v0.0.43; `latestFirmwareNumber=47` → update hint true.
- **Active profile:** index 1 (`Windows`); other slots `Mac` (0),
  `默认配置3` (2), `默认配置4` (3); configs 3/4 disabled.
- **Switch bodies:** all 81 keys = 1 (万磁王, height_max_num 3375 µm).
- **Performance:** all Normal mode; uniform defaults as tabulated above.
- **Lighting:**
  - `key_dynamic = [85,144,255,30,26]`:
    - effect raw 85 → `(85-1)/4 = 21` → option 21 = **RGB跑马**
    - hue 144, saturation 255, brightness 30 (UI warns >10), speed 26
  - `key_RgbMode`: 85 bytes all 0 (dynamic for all LEDs)
  - `key_Rgb`: 255 bytes all `0xFF` (white; inactive while dynamic)
  - `key_Rgb_public = [1,1,1,1,0,0,0,0,1]`: master on, Caps indicator on,
    unknown byte 1, Fn indicator on, sleep timer 0 s (Never), WinLock
    indicator on
  - `tactile_light = 0` (off; supported since firmware 0.0.43)
- **Calibration:** `auto_calib_enable = 1`; top/bottom arrays populated as
  in per-key table; at rest telemetry raw ~30.3k–31.4k close to `top_value`,
  heights 0–14 µm. Direction logic resolves to `"1"` (raw < 32768 at rest) so
  top = max, bot = min.
- **Advanced modes:** `key_bind_mode` all 0; `key_map_cover` all 1000; slot0
  raw hex above.

## Checksum verification summary

- All 25 read responses: CRC valid, end marker valid.
- All captured telemetry frames (multiple bursts, 120+ frames): CRC valid.
- Known-answer test: CRC-16/MODBUS("123456789") = `0x4B37` matched by both
  bitwise and table implementations (table[1] = `0xC0C1`).
- No framing/padding anomalies: all reports exactly 1024 bytes; all bytes after
  `plen` zero.

## Items intentionally not verified on hardware

See [../limitations.md](../limitations.md). Summary: all write/save/reset/
calibration-start/DFU/profile-switch/serial/status-query commands; physical
key-press RT behavior; firmware update; second/third variant devices.

## Independent coordinator verification (2027-01-01)

After USB re-enumeration shifted the vendor interface from `/dev/hidraw10` to
`/dev/hidraw4` (`usb-0000:00:14.0-10.3/input2`), the coordinator independently
verified read-only protocol framing using dynamic sysfs discovery and standard
1025-byte Report-ID-0 writes (`[0x00]` + 1024-byte report):

- All 9 spot-checked regions (`firmwareVersion`, `currentConfig`,
  `key_configName`, `key_dynamic`, `key_Rgb_public`, `auto_calib_enable`,
  `tactile_light`, `key_body`, `key_map`) and later all 24 regions via
  `rainy75rt-core` / `rainy75rt-cli` (Rust `hidapi` 2.x, 1025-byte Report-ID-0
  writes) returned exact matching payloads and identical CRC-16/MODBUS
  checksums (`0x2197`, `0x8998`, `0x34D5`, `0x3F45`, `0x7DDC`, `0x9978`,
  `0x598A`, `0x157F`, `0x872A`) in ~90–125 ms per full snapshot.
- Observed a repeatable firmware v0.0.43 + Linux `hidraw` post-close quirk:
  closing the last open descriptor on `/dev/hidraw*` (interface 2) triggers a
  brief USB disconnect/re-enumeration (`usb 1-10.3` device number bump) within
  ~0.5–1 s after `close()`. Keeping one open session in the desktop app avoids
  repeated reconnects, and `EPROTO`/`ENODEV` errors are mapped to
  `DeviceDisconnected`.

## Phase 3 controlled write & save verification (2027-01-01)

With explicit user approval to advance to Phase 3, controlled, reversible
write and save tests were executed on the physical Rainy 75 RT (firmware
v0.0.43, Linux x86_64) after taking a full 24-region baseline backup outside
the repository (`scratch/phase3-backup-2027-01-01.json`):

1. **Initial `0x03` / `0x02` wire probe (`scratch/phase3-write-probe.json`)**:
   - Sent 1-byte RAM write `0x03` to `light_h` (`0x80080B79`): `144 -> 145`
     (`be 03 0e 00 79 0b 08 80 00 01 91 39 20 ed`).
   - Received exact 5-byte ack `be 03 05 00 ed` (zero-padded to 1024, no CRC,
     `nonzero_tail_count = 0`).
   - Readback of `key_dynamic` confirmed `[85, 145, 255, 30, 26]`.
   - Restored `light_h` `145 -> 144`
     (`be 03 0e 00 79 0b 08 80 00 01 90 f8 e0 ed`), received `be 03 05 00 ed`,
     and confirmed readback `[85, 144, 255, 30, 26]`.
   - Sent idempotent Save `0x02` (`be 02 05 00 ed`) after restoring `144`: no
     HID ack arrived within 500 ms (matching legacy `toSave()` ignoring the
     transport return value). Full 24-region readback showed **0 diffs** vs.
     the pre-test baseline.
2. **Rust `rainy75rt-core` opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`)**:
   - Exported full pre-test `ConfigBackup` and `DeviceSnapshot`.
   - Executed reversible RAM-only writes (no `0x02` flash save) inside one
     session:
     - Global lighting write (`light_h` `orig -> orig + 1`) + readback verify.
     - Single-key Main-layer remap (`key_map` index 0 `Esc -> F1`) + readback
       verify, plus local `FnFixedKeys` guard rejecting Fn remap on index 0.
     - Per-key RGB write across serpentine index 0 (`LED 14`) and Spacebar
       index 75 (5-LED fan-out `LEDs 75..=79`, `Static #123456`) with full
       255-byte `key_Rgb` and 85-byte `key_RgbMode` readback verification.
   - Restored both keymap and lighting from the in-memory `ConfigBackup` and
     verified bit-for-bit equality with `orig_snapshot.keymap` and
     `orig_snapshot.lighting`.
   - Sampled `0x00 -> 0xFD` heartbeat telemetry (observed that the first `0x00`
     immediately after a multi-region restore can time out at 500 ms while the
     second attempt after 50 ms succeeds immediately; retry logic added to
     `Rainy75RtClient::sample_telemetry`).
   - Result: **1 passed, 0 failed** in 0.55 s.
3. **CLI live verification (`rainy75rt-cli backup`)**:
   - Exported schema v1 backup JSON from the connected keyboard after tests and
     diffed all 7 writable regions (`keyMap`, `keyMapFn`, `keyRgb`,
     `keyRgbMode`, `keyRgbPublic`, `keyDynamic`, `tactileLight`) against the
     pre-Phase-3 baseline: **0 diffs**.

Cold power-cycle persistence verification of a non-default `0x02` save remains
untested (not unplugging/power-cycling hardware automatically).

## Phase 4 reversible Hall-effect, SOCD, Combo & DKS verification (2027-01-01)

Extended the opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`) to exercise all Phase 4 write paths in RAM (no `0x02` flash save) inside a single HID session backed up with schema v2 (`BackupRegions` including all 8 performance regions and advanced regions):

1. **Hall-effect performance (`key_property` + all 8 regions)**:
   - Mode-only write (`key_property` 81 B) set key 32 (`W`) to `RapidTrigger`
     and verified exact readback.
   - Full 8-region write (`key_property`, `key_normalPress`, `key_normalReturn`,
     `key_press`, `key_return`, `key_topDead`, `key_bottomDead`,
     `key_press_pro`) set key 32 (`W`) to `RapidTriggerPro` (`800 um` initial,
     `150/150 um` RT, `100/100 um` dead zones) and verified exact readback on
     all 8 regions.
2. **SOCD (`key_map_cover`)**:
   - A-D quick setup wrote `D` (`7`) to index 46 and `A` (`4`) to index 48 with
     readback verification.
   - W-S quick setup wrote `S` (`22`) to index 32 and `W` (`26`) to index 47
     with readback verification.
3. **Combo (mode 1) & DKS (mode 2) 48-byte slot (`key_bind_mode` + `bind_key_setting`)**:
   - Wrote Combo binding `[-8, 6, 1000, 1000]` (`LCtrl + C`, `trigger_original = true`,
     `cover = 0`) on key 1 (`F1`), read back mode `1`, 8-byte keycodes, and cover `0`.
   - Wrote DKS 48-byte slot on key 1 (`F1`, action 0 `W` Long band 0, action 1
     `LShift` Short band 1, `top = 800 um`, `bottom = 2800 um`, `single = 5`,
     `delay = 2`, `random = 1`, `0xFF x 13` padding, `cover = 1`), read back
     all fields identically.
4. **Full schema v2 restore & telemetry**:
   - Restored keymap, lighting, performance (8 regions), and advanced
     (`key_map_cover` + `key_bind_mode`) from the pre-test backup and asserted
     bit-for-bit equality with `orig_snapshot.keymap`,
     `orig_snapshot.performance`, and `orig_snapshot.lighting`.
   - Sampled `0x00 -> 0xFD` heartbeat telemetry cleanly.
   - Result: **1 passed, 0 failed** in 0.66 s.
5. **CLI schema v2 backup & profile-banking observation**:
   - `rainy75rt-cli backup` exported a valid schema v2 JSON (`active slots: 0`)
     and `rainy75rt-cli read-config` confirmed the active profile was
     untouched (`Normal=81`, `SOCD=0`).
   - Because the keyboard was switched on-device from Profile #2 (`Windows`) to
     Profile #1 (`Mac`) during the session, comparing both readbacks also
     confirmed firmware profile banking: `0x8008xxxx` settings (`key_map_fn`,
     `key_dynamic`: RGB Horizontal Wave H=131/V=20/Spd=39 vs. RGB Marquee
     H=144/V=30/Spd=26, Normal actuation 1.500/0.750 mm vs. 1.600/0.800 mm)
     vary per profile, while `0x8007xxxx` (`top_value`, `bot_value`,
     `key_body`, `firmwareVersion`) remain device-global.

## Phase 5 profile switch, rename, enable & selective export verification (2027-01-01)

1. **Direct `0xC0` / `0x8007xxxx` wire probe (`scratch/phase5-profile-probe.json`)**:
   - `configSwitch3` (`0x800701F4`, 1 B): toggled `0 -> 1 -> 0`, both returned
     ack `be 03 05 00 ed`, verified `currentConfig[4]` updated and restored
     identically (`exact_restore: true`).
   - `key_configName` slot 2 (`0x800702E8`, 64 B): wrote zero-padded UTF-8
     `"TestP3"`, ack `be 03 05 00 ed`, read back `"TestP3"`, restored original
     64 bytes `"默认配置3"` (`exact_restore: true`).
   - Profile switch `0xC0` (`be c0 06 00 01 ed` then `be c0 06 00 00 ed`):
     - Device stayed connected on USB with zero disconnect/re-enumeration.
     - Exact 6-byte ack `be c0 06 00 01 ed` arrived at `219.0 ms` (`nonzero_tail = 0`, no CRC), switching `currentConfig[0]` to `1` and `key_dynamic` to `[85, 144, 255, 30, 26]` (Windows).
     - Returning via `be c0 06 00 00 ed` echoed `be c0 06 00 00 ed` at `218.9 ms`, restoring `currentConfig[0] = 0` and `key_dynamic = [53, 131, 255, 20, 39]` (Mac, `exact_restore: true`).
2. **Rust `rainy75rt-core` opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`)**:
   - Extended to test `set_profile_name(2, "TestP3")`, `set_profile_enabled(2, !orig)`,
     `switch_profile(alt)` + `switch_profile(orig)`, selective lighting-only
     `export_backup_sections`, full restore of slot 2 name & enable flag, and
     heartbeat telemetry in one session alongside all Phase 3 & Phase 4 probes.
   - Result: **1 passed, 0 failed** in `1.73 s`.

## Phase 6 Key Tester streaming, switch bodies & auto-calibration verification (2027-01-01)

1. **Rust `rainy75rt-core` opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`)**:
   - Verified reversible `set_switch_bodies(&[0], CiYuPro)` (162-byte write to
     `0x80070144` + readback verify) and exact restore back to `Magneto`.
   - Verified reversible RAM-only `set_auto_calibration(!orig, false)` (1-byte
     write to `0x80080B89` + readback verify) and exact restore back to `On`.
   - Verified continuous Key Tester polling (`sample_telemetry` +
     `poll_telemetry_frame` receiving >= 5 consecutive validated 1001-byte
     `0xFD` frames from one heartbeat burst).
   - Graceful disconnect settle/drain (`close_settle_delay = 80 ms`,
     `telemetry_drain_idle = 120 ms`) drained the remaining 50-frame `0xFD`
     burst cleanly before closing `hidraw` with **0 kernel USB disconnects**.
   - Result: **1 passed, 0 failed** in `3.78 s`.
2. **CLI back-to-back stress check (`check` x3 + `telemetry --frames 5` x3)**:
   - Executed 6 consecutive CLI invocations (`3x check` + `3x telemetry --frames 5`)
     with zero delay between processes: 6/6 succeeded, streamed 5 consecutive
     `0xFD` frames per telemetry run with live travel mm/percent and `raw >> 4`
     readouts, and triggered **0 USB disconnect/re-enumeration events** in
     kernel logs (`journalctl -k`).
3. **Intentionally deferred per safety policy**:
   - Manual calibration opcodes (`0xFE` start/stop) and writing `top_value` /
     `bot_value` remain unexecuted pending explicit separate user consent.

## Phase 7 read-only system queries (`0x1D` & `0x74`) and UI verification (2027-01-01)

1. **Direct read-only wire probe (`scratch/phase7-readonly-probe.json`)**:
   - `0x1D` (`BE 1D 05 00 ED`): responded in `0.36 ms` with exact 21-byte frame
     `be 1d 15 00 d9 49 d4 44 56 8a f4 c4 0b 6d 60 3c 9c fc 7a 7d ed` (no CRC,
     zero-padded to 1024), decoding to 32-char MCU serial
     `d949d444568af4c40b6d603c9cfc7a7d`.
   - `0x74` (`BE 74 05 00 ED`): emitted no HID reply within `500 ms` on retail
     firmware `v0.0.43`, confirming Standard edition routing (`0.0.47.uf2`).
2. **Rust `rainy75rt-core` opt-in hardware suite + CLI (`info`, `serial`, `fw-status`)**:
   - Full reversible RAM suite passed (`1 passed, 0 failed` in `3.72 s`),
     followed immediately by `rainy75rt-cli info`, `serial`, and `fw-status`
     confirming `MCU Serial: d949d444568af4c40b6d603c9cfc7a7d` and
     `Edition (0x74): Standard (0.0.47.uf2)` with **0 USB disconnects** in
     kernel logs (`journalctl -k`).
3. **Rendered UI inspection (Orca embedded browser)**:
   - Verified rendered desktop shell in Light and Dark themes, Release Notes
     drawer, and Help & Setup drawer via `vite preview` + Orca browser
     screenshots; caught and fixed horizontal `<pre>` overflow on the Linux
     `udev` snippet and cleaned user-facing release note labels.
4. **Confirmed `0xFF` guarded reboot verification (2027-01-02, user-consented)**:
   - Direct wire probe (`scratch/phase7-reboot-probe.json`) sent
     `BE FF 05 00 ED` (1025 B with Report ID `0x00`) after exporting a full
     schema v2 baseline backup: firmware `v0.0.43` emitted no HID ack, dropped
     USB at `236 ms` (`hidraw` `EIO` at `326.7 ms`), and completed full MCU
     reboot + USB re-enumeration in `2.27 s` (`/dev/hidraw10` -> `/dev/hidraw4`).
     Post-reboot full schema v2 backup had **0 diffs** vs. baseline.
   - Verified `rainy75rt-cli reboot` rejects execution without `--yes`, and ran
     `rainy75rt-cli reboot --yes --backup ...` end-to-end: clean MCU reboot
     (`2.24 s`), immediate `rainy75rt-cli check` pass (`57 ms`), and **0 diffs**
     between pre- and post-reboot backups.
5. **Confirmed `0xFE` manual calibration & `top_value`/`bot_value` verification (2027-01-02, user-consented)**:
   - Captured full pre-probe calibration baseline (`scratch/phase7-calib-pre-backup.json`: `top[0]=30356`, `bot[0]=18149`).
   - Direct wire probe (`scratch/phase7-calib-probe.json`, `scratch/phase7-calib-979-sample.json`):
     - `0xFE 01` (`BE FE 06 00 01 ED`) streamed autonomous **979-byte**
       (`BE FD D3 03 ...`) averaged `0xFD` frames at **~83.3 Hz (~12.0 ms)**
       carrying `6 × 81` raw ADC samples per frame (`key0 = [30493..30501]`,
       avg `30496`, exact CRC-16/MODBUS `0xBED8`, `nonzero_tail = 0`).
     - Sending `0x00` heartbeat while `0xFE 01` is active cancelled/suppressed
       the 979-byte stream on firmware `v0.0.43` until `0xFE 00` stopped it.
     - `0xFE 00` (`BE FE 06 00 00 ED`) immediately halted the stream with 0
       stray frames and 0 USB disconnects.
     - Reversible `+1` ADC `0x03` RAM writes to `top_value` (`0x80070000`,
       162 B) and `bot_value` (`0x800700A2`, 162 B) returned exact
       `BE 03 05 00 ED` acks, read back identically via `0x04`, and restored
       bit-for-bit (`0` diffs).
   - Rust opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`, step 11): **1 passed, 0 failed** in `4.29 s`, verifying live `0xFE 01` 979-byte streaming, `0xFE 00` stop, and reversible `+1` ADC RAM-only `write_calibration_bounds` + exact restore.
   - CLI live dry-run (`rainy75rt-cli calibrate --duration 2` and `--json`):
     received **168 frames in 2 s (~84 Hz)**, decoded all 81 keys
     (`direction: "fallingOnPress"`, resting noise span `11–28` counts),
     stopped cleanly via `0xFE 00`, and triggered **0 USB disconnects** in
     kernel logs (`journalctl -k`).
6. **Intentionally gated per safety policy**:
   - Destructive/DFU opcodes (`0xEE`, `0xEF`, `0xFC`) remain unexecuted and
     disabled pending explicit separate user consent.

## Phase 8 Linux release bundle & CLI verification (2027-01-02)

1. **Automated checks & cross-platform error classifier tests**:
   - `pnpm check`, `pnpm lint`, `cargo clippy -p rainy75rt-core --features hardware-tests --all-targets -- -D warnings`, `pnpm test`, and `pnpm format:check` passed with **44 automated tests** (33 Rust + 11 Vitest, 0 errors, 0 warnings), covering Linux, Windows, and macOS HID error classification.
2. **Linux installer bundles & SHA-256 verification**:
   - Built `deb` (`3.51 MiB`), `rpm` (`3.52 MiB`), `pacman` (`3.51 MiB` + `PKGBUILD`), and release `rainy75rt-cli` (`1.9 MiB`) cleanly via `pnpm tauri build --bundles deb,rpm,pacman` and `cargo build --release -p rainy75rt-cli`.
   - Verified bundle archives include `rainy75rt-configurator`, desktop entry, multi-resolution icons (`32x32`, `128x128`, `256x256@2`), license, and `99-rainy75rt.rules` (`/lib/udev/rules.d/` for `.deb`, `/usr/lib/udev/rules.d/` for `.rpm` / `pacman`).
3. **Physical hardware verification on Linux x86_64**:
   - `cargo test -p rainy75rt-core --features hardware-tests --test hardware`: **1 passed, 0 failed** in `4.31 s`.
   - Release binary `target/release/rainy75rt-cli diagnose --telemetry`: `[PASS]` on `enumerate`, `connect`, `read_snapshot` (24 regions, `v0.0.43`, active profile `Windows`), `telemetry` (`0xFD` 81 keys), and `disconnect`, with **0 USB disconnects** in kernel logs (`journalctl -k`).
4. **Pending physical verification (not claimed)**:
   - Windows x86_64 and macOS ARM64/x86_64 builds are validated via GitHub Actions CI only; physical hardware testing on Windows and macOS remains pending. Secondary PIDs (`0x3530`, `0x3531`) remain untested and unsupported.

## Confirmed `0xFC` DFU firmware update (`v0.0.43 -> v0.0.47`) verification (2027-01-02, user-consented)

1. **Full pre-flash backup**:
   - Captured full snapshots and schema v2 backups for both enabled profiles
     (`Mac` #1 and `Windows` #2), plus all 81 `top_value`/`bot_value` ADC
     calibration bounds, 81 switch bodies, profile names/flags, and
     `auto_calib_enable` (`scratch/pre-fw47-*.json`).
2. **Dry-run `0xFC` DFU inspection (read-only)**:
   - Sent `BE FC 05 00 ED` (1025-byte Report-ID-0 write) to `/dev/hidraw4`:
     no HID ack emitted; USB disconnected at ~1.5 s and re-enumerated as
     `34B7:1001` (`Manufacturer: Wob`, `Product: FIBO_75`,
     `SerialNumber: 48504D6963726F2053656D6920534800` = `"HPMicro Semi SH\0"`).
   - Block device `/dev/sdc`: 32.1 MiB removable USB `vfat`, volume label
     **`RainyDLD`** (not `DLD`), `MODEL=UF2 Bootloader`, mounted read-only via
     `udisksctl` without root.
   - `INFO_UF2.TXT`: `TinyUF2 Bootloader 0.9.0` / `Model: FIBO_75` /
     `Board-ID: FIBO_75` / `Date: Aug 19 2024`. (`CURRENT.UF2` = 1,835,008 zero
     bytes, readout-protected.)
3. **Live `0.0.47.uf2` flash & post-flash verification**:
   - Validated official `0.0.47.uf2` (`153,088` B, 299 blocks, family
     `0x0B4D5075`, flash `0x80040000..0x80052B00`, embedded `36B0:352F` +
     UTF-16LE `"Rainy 75 RT "`, SHA-256
     `a11ac0d62e105702ccea5704461754636a2a86569e3883d4f5b8b41ea5a783a5`).
   - Wrote sequentially in 4096-byte chunks to `RainyDLD` mounted with `sync`:
     on the final chunk (`151552..153088`), TinyUF2 immediately triggered USB
     auto-reboot (producing expected `errno 5 / EIO` on the final write) and
     re-enumerated cleanly as `36B0:352F` in `1.61 s`.
   - Post-flash readback confirmed **`v0.0.47`** (`packed: 47`,
     `updateAvailable: false`) with **0 diffs** across `calibration`, `keymap`,
     `lighting`, `performance`, `profiles`, `switches`, and both `Mac` &
     `Windows` profiles.
   - Verified `rainy75rt-cli verify-uf2`, `rainy75rt-cli full-backup`,
     `rainy75rt-cli diagnose --telemetry`, `rainy75rt-cli calibrate --duration 2`
     (151 frames in 2 s), and the full 11-step `tests/hardware.rs` suite on
     `v0.0.47` with **0 kernel USB disconnects**.
