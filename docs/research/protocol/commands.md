# Protocol Commands and Memory Map — Rainy 75 RT (`0x352F`)

All commands are sent over HID interface 2 (`0xFF60/0x61`, report ID 0,
1024-byte reports). See [packet-format.md](packet-format.md) for byte layouts
and [checksums.md](checksums.md) for CRC details. “Not sent” means the command
was documented from the live bundle but deliberately not sent to hardware
under the read-only rule.

## Command opcode table

| Opcode | Name / purpose                | Host frame (logical bytes, padded to 1024)                  | Timeout                    | Response / behaviour                                                                                                                                                                                                                  | Live status                  |
| ------ | ----------------------------- | ----------------------------------------------------------- | -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| `0x00` | Heartbeat                     | `BE 00 05 00 ED`                                            | 100 ms                     | Starts/continues `0xFD` telemetry burst (up to 50 frames at ~25.25 Hz, ~2 s); transport resolves with first frame                                                                                                                     | **Confirmed**                |
| `0x02` | Save to flash                 | `BE 02 05 00 ED`                                            | 200 ms                     | No HID ack frame emitted on v0.0.43; legacy `toSave()` ignores `send()` return and returns `true`. Send once, wait ~250 ms settle, verify liveness via `0x04` read                                                                    | **Confirmed** (idempotent)   |
| `0x03` | Write data                    | `BE 03 plenLE addrLE lenBE data CRC16LE ED`                 | 100 ms default             | Returns 5-byte ack `BE 03 05 00 ED` (no CRC, padded to 1024); RAM updates immediately and reads back via `0x04`                                                                                                                       | **Confirmed**                |
| `0x04` | Read data                     | `BE 04 0B 00 addrLE lenBE ED`                               | 100 ms default             | `0x04` response with payload; invalid/empty returns empty array                                                                                                                                                                       | **Confirmed** (25 addresses) |
| `0x1D` | Get serial number             | `BE 1D 05 00 ED`                                            | 100 ms                     | Returns 21-byte frame `BE 1D 15 00 <16 bytes> ED` (no CRC, padded to 1024); bytes `[4..20]` hex-encoded to 32-char MCU serial (`d949d444568af4c40b6d603c9cfc7a7d`)                                                                    | **Confirmed**                |
| `0x74` | Firmware update status check  | `BE 74 05 00 ED`                                            | 200 ms                     | Standard retail firmware emits no reply within 200 ms (`isNetBar = false` -> `0.0.47.uf2`); NetBar firmware replies (`isNetBar = true` -> `0.0.53-netbar.uf2`)                                                                        | **Confirmed** (Standard)     |
| `0xC0` | Switch active config          | `BE C0 06 00 cfg ED` (`cfg` 0–3)                            | 1000 ms (~219 ms observed) | Echoes 6-byte `BE C0 06 00 cfg ED` (no CRC, no USB disconnect) after ~219 ms; `0x8008xxxx` switches banks immediately                                                                                                                 | **Confirmed**                |
| `0xEE` | Reset current configuration   | `BE EE 05 00 ED`                                            | 100 ms                     | Reboots/resets current config; app waits 1 s then page reload                                                                                                                                                                         | Documented, not sent         |
| `0xEF` | Factory recovery              | `BE EF 05 00 ED`                                            | 100 ms                     | Restores factory defaults + restart; app waits 1 s then reload                                                                                                                                                                        | Documented, not sent         |
| `0xFC` | Enter DFU / download mode     | `BE FC 05 00 ED` (wired); wireless models use `BE FC 04 ED` | 100 ms                     | No HID ack on v0.0.43; USB disconnects ~1.5 s and re-enumerates as `34B7:1001` (`Wob FIBO_75`, TinyUF2 0.9.0, 32.1 MiB `vfat` volume label **`RainyDLD`**). Writing validated `.uf2` triggers auto-reboot into new firmware in ~1.6 s | **Confirmed**                |
| `0xFE` | Calibration stream start/stop | `BE FE 06 00 01 ED` start; `BE FE 06 00 00 ED` stop         | 100 ms                     | `0xFE 01` streams autonomous ~83.3 Hz (~12 ms) 979-byte `0xFD` averaged frames (6×81 raw ADC); `0xFE 00` stops immediately with 0 stray frames. Do not send `0x00` while active (cancels `0xFE` stream on v0.0.43)                    | **Confirmed**                |
| `0xFF` | Reboot keyboard               | `BE FF 05 00 ED`                                            | 100 ms                     | No HID ack frame emitted on v0.0.43; MCU disconnects USB after ~236 ms and re-enumerates after ~2.2–2.3 s with flash config preserved                                                                                                 | **Confirmed**                |

### Incoming frame types

| Type   | Meaning                                                             | Status                       |
| ------ | ------------------------------------------------------------------- | ---------------------------- |
| `0x03` | Write acknowledgement (`BE 03 05 00 ED`, 5 bytes, no CRC)           | Confirmed                    |
| `0x04` | Read response (10-byte header + payload + CRC + ED)                 | Confirmed                    |
| `0x1D` | MCU hardware serial (`BE 1D 15 00 <16B> ED`, 21 bytes, no CRC)      | Confirmed                    |
| `0x74` | NetBar firmware status ack (silent on Standard retail firmware)     | Confirmed (Standard silence) |
| `0x01` | Accepted by `readData` parser alongside `0x04`; not observed for RT | Unknown                      |
| `0xFD` | Live telemetry frames (1001 or 979 logical length)                  | Confirmed (1001 & 979)       |
| `0xC0` | Config change notification / switch ack (`BE C0 06 00 cfg ED`)      | Confirmed                    |

### Firmware-download opcodes (not used for RT wired flow)

Other devices (wireless Rainy 98 `.bin`) use app-level packets in `updatePage`:

- `[0x81, 0x00, checkValue_u32_LE, 0x06]` start (2500 ms timeout),
- `[0x80, len, data...]` 62-byte data chunks,
- `[0x82, len, addr_u32_LE, data...]` 56-byte address+data chunks,
- `[0x83, 0x00]` finish.
  Rainy 75 RT uses `0xFC` into USB mass-storage DFU and a browser-saved `.uf2`
  file instead; these opcodes are not invoked in the RT update path.

## Startup read sequence (`getDeviceData`, Documented; all reads executed live)

The legacy app reads in this order (each is a separate `0x04` command):

1. `key_map` (162)
2. `key_map_fn` (162)
3. `key_map_cover` (162)
4. `key_bind_mode` (81)
5. `key_property` (81)
6. `key_normalPress` (162)
7. `key_normalReturn` (162)
8. `key_press` (162)
9. `key_return` (162)
10. `key_topDead` (162)
11. `key_bottomDead` (162)
12. `key_press_pro` (162)
13. `key_body` (162)
14. `auto_calib_enable` (1)
15. `key_RgbMode` (85)
16. `key_Rgb` (255)
17. `key_Rgb_public` (9)
18. `key_dynamic` (5)
19. `tactile_light` (1)
20. `firmwareVersion` (4)
21. `key_configName` (256)
22. `currentConfig` (12)

`getKeyBodyData()` returns `[]` for RT without a read. `getCurrentKeyDKSData(index)`
is read on demand (48 bytes at `bind_key_setting + 48*index`). Calibration
reads `top_value`/`bot_value` on demand.

## Complete Rainy 75 RT memory/address map

All addresses and lengths below are from the live `0x352F` device config; every
row was read successfully from the physical keyboard (except `bind_key_setting`
slots beyond index 0, `key_configName` full read was done). Byte values are
little-endian for multi-byte fields unless noted.

| Region              | Address      | Length                                     | Encoding / fields                                                                                                                 | Live value (2027-01-01)                                                                    |
| ------------------- | ------------ | ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| `key_map`           | `0x80080144` | 162 B                                      | 81 × `uint16 LE` main-layer keycodes; empty `1000`; modifiers negative (`-1..-8` as 0xFFxx)                                       | Factory compact 75% layout (see key-mapping doc)                                           |
| `key_map_fn`        | `0x800801E6` | 162 B                                      | 81 × `uint16 LE` Fn-layer keycodes                                                                                                | Media/light controls on F1–F12, Esc, Del, Backspace, `\`, C, M, arrows, LWin; mostly empty |
| `key_map_cover`     | `0x8008097E` | 162 B                                      | 81 × `uint16 LE` SOCD override keycodes                                                                                           | All `1000` (empty)                                                                         |
| `key_bind_mode`     | `0x80081DE0` | 81 B                                       | 1 byte/key: 0 normal, 1 combo/MK, 2 DKS                                                                                           | All `0`                                                                                    |
| `bind_key_setting`  | `0x80080D00` | 48 B per key (81 slots; base + `48*index`) | Per-key advanced config slot (combo or DKS layout)                                                                                | Slot 0 read: `00×16, e803×4, 6400 b80b 0800 1800 1000, ff×13, 01`                          |
| `key_property`      | `0x80080654` | 81 B                                       | 1 byte/key mode: 0 Normal, 1 RT, 2 RT-Pro                                                                                         | All `0`                                                                                    |
| `key_press`         | `0x80080288` | 162 B                                      | 81 × `uint16 LE` RT trigger distance, µm                                                                                          | All `50` (0.05 mm)                                                                         |
| `key_return`        | `0x8008032A` | 162 B                                      | 81 × `uint16 LE` RT release distance, µm                                                                                          | All `30` (0.03 mm)                                                                         |
| `key_topDead`       | `0x800803CC` | 162 B                                      | 81 × `uint16 LE` RT top dead zone, µm                                                                                             | All `1000` (1.0 mm)                                                                        |
| `key_bottomDead`    | `0x8008046E` | 162 B                                      | 81 × `uint16 LE` RT bottom dead zone, µm                                                                                          | All `0`                                                                                    |
| `key_normalPress`   | `0x80080510` | 162 B                                      | 81 × `uint16 LE` normal trigger, µm                                                                                               | All `1600` (1.6 mm)                                                                        |
| `key_normalReturn`  | `0x800805B2` | 162 B                                      | 81 × `uint16 LE` normal release, µm                                                                                               | All `800` (0.8 mm)                                                                         |
| `key_press_pro`     | `0x80080798` | 162 B                                      | 81 × `uint16 LE` RT-Pro initial trigger distance, µm                                                                              | All `1000` (1.0 mm)                                                                        |
| `key_body`          | `0x80070144` | 162 B                                      | 81 × `uint16 LE` switch type (0..3)                                                                                               | All `1` (万磁王 / TTC KOM, 3.375 mm)                                                       |
| `auto_calib_enable` | `0x80080B89` | 1 B                                        | 0/1 auto-calibration                                                                                                              | `1` (enabled)                                                                              |
| `top_value`         | `0x80070000` | 162 B                                      | 81 × `uint16 LE` unsigned calibration top ADC                                                                                     | ~30293–31407                                                                               |
| `bot_value`         | `0x800700A2` | 162 B                                      | 81 × `uint16 LE` unsigned calibration bottom ADC                                                                                  | ~17405–21188                                                                               |
| `key_RgbMode`       | `0x80080B1F` | 85 B                                       | Per-LED mode (85 LEDs; 0 dynamic, 1 static)                                                                                       | All `0`                                                                                    |
| `key_Rgb`           | `0x80080A20` | 255 B                                      | 85 LEDs × 3 RGB bytes                                                                                                             | All `FF FF FF` (white)                                                                     |
| `key_Rgb_public`    | `0x80080B80` | 9 B                                        | `[0]` rgb_enable, `[1]` cap_enable, `[2]` unknown, `[3]` rgb_fn_enable, `[4..7]` sleep timer u32 LE seconds, `[8]` win_lock_state | `[1,1,1,1,0,0,0,0,1]`                                                                      |
| `key_dynamic`       | `0x80080B78` | 5 B                                        | `[0]` light_mode raw, `[1]` H, `[2]` S, `[3]` V, `[4]` speed                                                                      | `[85,144,255,30,26]`                                                                       |
| `tactile_light`     | `0x80080B8A` | 1 B                                        | 0/1 tactile light                                                                                                                 | `0`                                                                                        |
| `rgb_enable`        | `0x80080B80` | 1 B                                        | Alias of public[0]                                                                                                                | `1`                                                                                        |
| `rgb_fn_enable`     | `0x80080B83` | 1 B                                        | Alias of public[3]                                                                                                                | `1`                                                                                        |
| `win_lock_state`    | `0x80080B88` | 1 B                                        | Alias of public[8]                                                                                                                | `1`                                                                                        |
| `cap_enable`        | `0x80080B81` | 1 B                                        | Alias of public[1]                                                                                                                | `1`                                                                                        |
| `light_v`           | `0x80080B7B` | 1 B                                        | Brightness 0–40                                                                                                                   | `30`                                                                                       |
| `light_h`           | `0x80080B79` | 1 B                                        | Hue 0–255                                                                                                                         | `144`                                                                                      |
| `light_s`           | `0x80080B7A` | 1 B                                        | Saturation 0–255                                                                                                                  | `255`                                                                                      |
| `light_speed`       | `0x80080B7C` | 1 B                                        | Speed 0–255                                                                                                                       | `26`                                                                                       |
| `light_mode`        | `0x80080B78` | 1 B                                        | Raw effect byte = `4*option + 1`; decode `(raw-1)/4`                                                                              | `85` → option 21 (RGB跑马)                                                                 |
| `light_sleep_time`  | `0x80080B84` | 4 B                                        | `uint32 LE` seconds; options 0,60,120,180,300,600,900,1200,1500,1800                                                              | `0`                                                                                        |
| `firmwareVersion`   | `0x800701E8` | 4 B                                        | `[patch, minor, major, 0]`; display `v{major}.{minor}.{patch}`; packed = `(major<<16)\|(minor<<8)\|patch`                         | `[43,0,0,0]` = v0.0.43                                                                     |
| `key_configName`    | `0x80070268` | 256 B                                      | 4 × 64-byte UTF-8 names, zero-padded                                                                                              | `Mac`, `Windows`, `默认配置3`, `默认配置4`                                                 |
| `currentConfig`     | `0x800701F0` | 12 B                                       | `[0]` active index; `[4]` config3 enable; `[8]` config4 enable; other bytes zero/unidentified                                     | `[1,0,0,0,0,0,0,0,0,0,0,0]`                                                                |
| `configSwitch3`     | `0x800701F4` | 1 B                                        | Config 3 enable (overlaps `currentConfig[4]`)                                                                                     | `0`                                                                                        |
| `configSwitch4`     | `0x800701F8` | 1 B                                        | Config 4 enable (overlaps `currentConfig[8]`)                                                                                     | `0`                                                                                        |

### Derived per-key addresses

| Target                                     | Formula                  | Write size                       |
| ------------------------------------------ | ------------------------ | -------------------------------- |
| Main key `i`                               | `0x80080144 + 2*i`       | 2 B                              |
| Fn key `i`                                 | `0x800801E6 + 2*i`       | 2 B                              |
| SOCD override `i`                          | `0x8008097E + 2*i`       | 2 B                              |
| Combo keycodes for key `i`                 | `0x80080D00 + 48*i + 16` | 8 B (4 × u16 LE)                 |
| Combo cover for key `i`                    | `0x80080D00 + 48*i + 47` | 1 B                              |
| DKS full slot for key `i`                  | `0x80080D00 + 48*i`      | 48 B (34 B data + 13×FF + cover) |
| Bind mode for key `i`                      | `0x80081DE0 + i`         | 1 B                              |
| Profile name `n` (0..3)                    | `0x80070268 + 64*n`      | 64 B                             |
| RGB LED mapping logical key → physical LED | see rgb-lighting doc     | —                                |

### DKS 48-byte slot layout

| Offset | Field                        | Encoding                               |
| ------ | ---------------------------- | -------------------------------------- |
| 0–15   | 4 action × 4 trigger modes   | bytes `0`/`1`/`2`                      |
| 16–23  | 4 action keycodes            | `uint16 LE` each (empty `1000`)        |
| 24–25  | Top trigger travel           | `uint16 LE` µm                         |
| 26–27  | Bottom trigger travel        | `uint16 LE` µm                         |
| 28–29  | Single press time            | `uint16 LE` = `8 × value` (UI 1..50)   |
| 30–31  | Delay time                   | `uint16 LE` = `8 × value` (UI 0..10)   |
| 32–33  | Random delay                 | `uint16 LE` = `8 × value` (UI 0..10)   |
| 34–46  | Padding                      | `0xFF` ×13                             |
| 47     | Cover (trigger original key) | `0` = trigger original, `1` = suppress |

### Addresses that exist only on other devices (discrepancy notes)

- `key_body_custom1..4` (`0x80070368`, `0x80070468`, `0x80070568`,
  `0x80070668`, 256 B each) and `key_map_cover_priority` (`0x800806A5`,
  67 B) exist only in Zen 65 RT (`0x343F`). They are **not** in RT's map.
- `0x80070268` is only `key_configName` on RT (not a custom switch slot).
- Standard Rainy 75 (`0x320F:0x5055`) and Rainy 98 use different protocol
  families and have no address map of this kind.

## Command/field encodings by subsystem

### Keycodes (16-bit)

- HID keyboard usages 4–119; modifiers `-8..-1` (stored 2's complement);
  F13–F24 104–115; mouse 251–255; media/system 201–225; special 301–321;
  Fn 401 (402–404 defined globally, not exposed in RT picker); empty 1000.
- Full names/values table from bundle keycode map (219 entries) available in
  scratch `keycode-map.json`; see feature key-mapping doc for families.

### Performance units

- All travel/dead-zone values `uint16 LE` in **0.001 mm (µm)**; UI mm × 1000.
- Note live stored RT defaults (0.05/0.03 mm trigger/release) are below the
  default UI slider minimum (0.1 mm) until the `<0.1 mm` switch is enabled.

### Lighting encoding

- `light_mode` raw byte: for RT `lightListType 0`, `raw = 4 * option + 1`;
  app decodes `(raw - 1) / 4`; live `85` → option 21.
- Brightness V 0–40 (live 30); H/S/speed 0–255.
- `light_sleep_time` seconds as 4-byte little-endian uint32.
- Per-key RGB 85 LEDs × RGB; logical key→LED map as described in
  [../features/rgb-lighting.md](../features/rgb-lighting.md).

### Profile/config encoding

- Profile names: UTF-8, each slot 64 bytes zero-padded; max 10 characters in
  UI.
- Active profile: `currentConfig[0]`; enable flags at `[4]` / `[8]`;
  switch command `0xC0` with 1-byte config index.

### Calibration

- `top_value`/`bot_value` raw 16-bit ADC; direction/threshold/merge logic in
  [../features/calibration-and-switches.md](../features/calibration-and-switches.md).
- `auto_calib_enable` bool byte; writing it immediately followed by Save.

### Firmware version gates (from bundle)

- RT latestFirmwareNumber 47; update hint if packed firmware < 47.
- RT-Pro initial trigger documented since firmware 0.0.38; TianWang switch
  since 0.0.33; tactile light since 0.0.43; profile disable since 0.0.42.
- `priorityChange` gate firmware >= 24 and FTL gate firmware >= 26 apply to
  other models/features, not exposed for RT.

### Telemetry

- `0xFD` 1001-byte frame (Confirmed): arrays of 81 `uint16 LE`; first = raw
  ADC, second = height µm; see diagnostics doc.
- `0xFD` 979-byte frame (Confirmed): 6 × 81 raw ADC values averaged per key,
  streamed autonomously at ~83.3 Hz (~12 ms) while `0xFE 01` calibration mode is
  active.

## Other-device command tables (not applicable to RT)

For clarity, the Rainy 98 command-ID protocol uses a command parameter table
(IDs 2–10 key maps/macros, 48–56 RGB, 67–75 config/version/sleep/macro
storage), and standard Rainy 75 uses packet command sequences over reportId 4.
These must not be confused with Rainy 75 RT's address-based protocol.
