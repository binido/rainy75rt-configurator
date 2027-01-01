# Key Findings

## Evidence basis

- REA v7.2.0 `analyze-javascript-application --detail summary` on the
  downloaded legacy tree: summary Evidence
  `ev_d1e07ad9307ad5bb83239604259036acd83259c8e755f51b38e6e3cb03e6aa17`,
  parent application Evidence
  `ev_dd5e10bd339fbee101975c3db8ea62a69c8715af094a57de5bfa7bc863802823`
  (artifact SHA-256 `680fc2f6bd4831533c9f6676e64c58f43e02d110cc8ae971a398a1099be3187c`).
- REA v7.2.0 `analyze-javascript-application --detail summary` on the
  downloaded live WOBHub tree: summary Evidence
  `ev_c9a0610005ad75431d04b8cb1851d38cd6d79a75ed53976d4399ebc1af175836`,
  parent application Evidence
  `ev_d99f4540fe705fa60906049441b54638718dff3e219e6588e4ca34b5cea79807`
  (artifact SHA-256 `53ba7dbcd63384e449f0093a83acc100a7da0e428b98c991f26c67d9a9128678`).
- Detailed bundle inspection, browser UI observation, and the read-only
  `/dev/hidraw10` probe are documented in [sources.md](sources.md) and
  [testing/hardware-results.md](testing/hardware-results.md).

## Site and configurator version

- **Confirmed** (live HTTP/browser): `https://wobwxe.com/` now serves
  **WOBHub 2.0.16**, a Next.js application (`title: WOBHub`) whose
  `site-config.js?v=2.0.16-20261227` declares offline downloads version
  `2.0.16` and `legacyWebsiteUrl: "./legacy/index.html"`. Its connect screen,
  help toast, demo devices (Rainy75 V2, Wob Mouse), configuration/cloud page,
  language menu and theme/wallpaper dialog were observed in the Orca browser.
  Rainy 75 RT is not offered in WOBHub.
- **Documented** (legacy bundle + live browser): the Rainy 75 RT configurator
  is the legacy **WOB驱动** app at `/legacy/index.html`, version constant
  **`0.2.2`** (changelog head `0.2.2 (2025-12-28)`; the secondary document's
  “0.2.1” / 2026-01-01 snapshot is outdated). Its UI exposes
  `授权并连接设备`, a language selector, and ICP notice at the connect screen.
- **Confirmed** (bundle structure): legacy asset filenames/hashes changed
  (e.g. `app~5c551db8.a4721159.js` vs. the secondary document's
  `app_5c551db8.69eed780.js` pattern) and it now loads six lazy chunks
  (`12`, `458`, `550`, `827`, `916`, `953`) including the main device page
  (`550`) that holds event handlers, heartbeat test loop, and export/import
  logic.

## Hardware and protocol discoveries

- **Confirmed**: physical keyboard is `0x36B0:0x352F`, `Wob Lab Rainy 75 RT`,
  serial `20240728`, firmware **v0.0.43** (`[43,0,0,0]` at `0x800701E8`),
  latest published RT firmware `0.0.47` (NetBar `0.0.53-netbar`). The app's
  “update available” flag evaluates true on this keyboard.
- **Confirmed**: vendor HID interface is interface 2 (`/dev/hidraw10`), Usage
  Page `0xFF60`, Usage `0x61`, Report ID 0, 1024-byte IN/OUT reports; input
  usage page `0xFF62`, output usage page `0xFF63`. Endpoint `bInterval = 1`
  at high speed.
- **Confirmed**: all 25 read commands (`0x04`) to the addresses defined for
  Rainy 75 RT succeeded with valid CRC and `0xED` terminator. Every read
  response header mirrors `[BE 04 plenLo plenHi addrLE_4 lenHi lenLo]`,
  payload starts at offset 10, `plen = 13 + len`, CRC covers bytes
  `0..plen-4`, and CRC is stored little-endian at `plen-3..plen-2`.
- **Confirmed — exact checksum**: CRC-16/IBM (Modbus), reflected polynomial
  `0xA001`, init `0xFFFF`, no final XOR, check value `0x4B37` for
  `"123456789"`. The vendor's JS table implementation (`table[o]`,
  `crc = (crc >> 8) ^ table[o]`) is byte-for-byte equivalent to this
  algorithm. **Outgoing read/control frames carry no CRC**; outgoing write
  frames carry the same CRC, stored LE before `0xED`.
- **Confirmed — heartbeat**: heartbeat `[BE 00 05 00 ED]` (padded to 1024)
  starts a burst of **up to 50 telemetry frames** at **~25.25 Hz**
  (~39.6 ms period), lasting ~2 s; sending heartbeats every 1 s (as the Key
  Tester does) keeps the stream continuous. Each frame is type `0xFD`, length
  field `1001` (`LE`), CRC-16/MODBUS over first 998 bytes, one 1024-byte
  report.
- **Confirmed — live travel-depth format**: `0xFD` 1001-byte frame has a
  4-byte header `[BE FD E9 03]`, payload from offset 4: first 81 `uint16 LE`
  are raw ADC values (~30.2k–31.4k at rest on this board), next 81 `uint16 LE`
  are key heights in 0.001 mm (µm) units (0–14 µm at rest), followed by 4 more
  81-entry `uint16` arrays (two duplicate/alternate raw snapshots and zeros in
  our capture) and 11 trailing `uint16` values. The legacy app uses only the
  first two arrays: key display raw value = `raw >> 4`, height display =
  `ceil(raw_height / (height_max_num / 100))` percent.
- **Confirmed**: `0xFD` frames are NOT emitted before the first heartbeat in
  an idle connection (0 frames in 1.5 s passive listen). Reads issued after a
  heartbeat burst had ended returned clean first-frame `0x04` responses.
- **Documented (not sent)**: write (`0x03`), save (`0x02`), reboot (`0xFF`),
  reset current profile (`0xEE`), factory recovery (`0xEF`), DFU (`0xFC`),
  calibration start/stop (`0xFE`), serial (`0x1D`), firmware status (`0x74`),
  profile switch (`0xC0`). Exact frame layouts are in
  [protocol/commands.md](protocol/commands.md).

## Discrepancies corrected from `wob-driver-analysis.md`

| #   | Secondary claim                                                                                                 | Observed live evidence                                                                                                                                                                                                                                                                                 | Severity   |
| --- | --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------- |
| 1   | Live app is WOB驱动 0.2.1 (2026-01-01), Vue SPA at the root                                                     | Root is now **WOBHub 2.0.16** (Next.js); WOB驱动 **0.2.2** lives at `/legacy/index.html`                                                                                                                                                                                                               | Major      |
| 2   | Rainy 75 RT supports macros (90 actions), macro keys category available                                         | RT `navsOpenList` index for 宏 is `false`; `charReplaceOpenList[3] = false`; RT methods contain no macro storage commands; `MacroPageNew` is not reachable                                                                                                                                             | Major      |
| 3   | Rainy 75 RT supports custom switch bodies (`key_body_custom1..4`, `key_body_custom2` overlaps `key_configName`) | RT config has **no** `key_body_custom*` addresses and `switchSettingType 0`, `isHaveAdvancedSwitch false`; `0x80070268` is only `key_configName`. Custom slots (`0x80070368`, `0x80070468`, `0x80070568`, `0x80070668`) and `key_map_cover_priority 0x800806A5` exist only in the **Zen 65 RT** config | Major      |
| 4   | Rainy 75 RT switch catalog = 12/13 types incl. POM, 磁玉, 天王轴电竞版 etc.; four custom profiles               | RT `fixedSwitchList` has exactly **4** fixed entries: 0 RGB万磁王 (3.375 mm), 1 万磁王 (3.375 mm), 2 磁玉Pro (3.355 mm), 3 天王轴电竞版 (3.344 mm); UI enforces max 4 distinct types; no custom slots/import                                                                                           | Major      |
| 5   | `0xEE` is factory reset                                                                                         | In RT code: `0xFF` = `toReset` (reboot keyboard), `0xEE` = `toResetConfig` (reset current configuration), `0xEF` = `factoryRecovery` (restore factory defaults)                                                                                                                                        | Major      |
| 6   | `0x80070268` is both `key_body_custom2` and `key_configName`                                                    | Only `key_configName` (4×64-byte profile names) on RT; verified live (`Mac`, `Windows`, ...)                                                                                                                                                                                                           | Major      |
| 7   | FnFixedKeys = `[15,31,46,47,60,65,76,79,83,84,85,86,87,89,92]`                                                  | That list belongs to a different device; RT `FnFixedKeys = [0,13,28,43,62,71,73,78,79,80]` (Esc, Del, Backspace, `\`, C, ↑, LWin, ←, ↓, →)                                                                                                                                                             | Major      |
| 8   | Default keymap layout shown as ISO-style 81-key with rows Esc/F1-F4... etc.                                     | Live RT `key_map` shows a compact 81-key 75% ANSI layout: row0 `Esc F1..F12 Del Home`, row1 `` ` 1..0 - = Backspace End ``, row2 `Tab Q..P [ ] \ PgUp`, row3 `Caps A..L ; ' Enter PgDn`, row4 `LShift Z..M , . / RShift ↑`, row5 `LCtrl LWin LAlt Space Fn`, row6 `RCtrl ← ↓ →`                        | Major      |
| 9   | 0x3530 = “Rainy 75 RT KR”, 0x3531 = “variant 3”                                                                 | Live firmware paths: 0x3530 → `firmware/J75rt/master/0.0.47.uf2`; 0x3531 → `firmware/rainy75rtkr/master/0.0.52.uf2` (likely the KR unit; hardware identity unverified)                                                                                                                                 | Moderate   |
| 10  | 0x320F is a Chinese/CIDOO platform and Rainy 75 standard features listed as “ours”                              | Not our device; standard `0x5055` is `deviceType 1` packet protocol on `0xFF1C/0x92`, `reportId 4`, `reportSize 0`, 81 keys, firmware UI disabled. Retained only as a separate device entry                                                                                                            | Moderate   |
| 11  | Keycode encoding described as 3 bytes `[flags, hi, lo]` in default keymap                                       | RT stores **2-byte little-endian uint16** code per key (`keyReplace` encodes with 2-byte helper, `readData` decodes with `Bo` which sign-extends bit 15); live `key_map` is 162 bytes = 81×2. The 3-byte encoding belongs to a different device's keymap/UI representation                             | Moderate   |
| 12  | Changelog lists driver 0.2.1 (2026-01-01), firmware 0.0.47 (2025-05-19)                                         | Live driver changelog head is `0.2.2 (2025-12-28)`; firmware readme matches 0.0.47 (2025-5-19); latest RT firmware 0.0.47 / NetBar 0.0.53                                                                                                                                                              | Minor      |
| 13  | Per-key RGB / light parameters described as brightness 0–4, speed 0–4 (from old lightScheme)                    | Live RT UI sliders: brightness V **0–40** (warning >10), H 0–255, S 0–255, speed 0–255; RT config has no `lightScheme` block                                                                                                                                                                           | Moderate   |
| 14  | SOCD “type 0-1”, indicator, priority                                                                            | RT `SOCDSettingType = 0`: per-key override layer + A-D/W-S quick setup only; priority UI and `key_map_cover_priority` exist only for type 1 (Zen 65 RT)                                                                                                                                                | Moderate   |
| 15  | Macros, long-press keycodes, active profile selection, etc. table mixed features across models                  | RT is gated by `navsOpenList [true,true,true,true,false,true]`, `featureOpenList [true,false,false]`, `advancedFeatureOpenList [true,true,true]`, `keyLightNavsOpenList [true,false,false,false]`                                                                                                      | Moderate   |
| 16  | `isAllowedCal: true`, calibration allowed                                                                       | Confirmed: RT `isAllowedCal true`, auto-calibration supported and enabled on our device; `readCalibrationData` uses `0xFE` start/stop                                                                                                                                                                  | Consistent |
| 17  | `getKeyLightData` described RGB 255/85/9/5 etc.                                                                 | Confirmed addresses/lengths and decoding; plus live values and exact LED-to-key mapping (81 logical keys → 85 LEDs, spacebar 5 LEDs)                                                                                                                                                                   | Consistent |

## Important verified data points (live keyboard)

- Firmware `v0.0.43`; active config index 1; names `Mac`, `Windows`,
  `默认配置3`, `默认配置4`; configs 3/4 disabled.
- All keys switch body value 1 (万磁王); all keys Normal mode; key values:
  `key_normalPress=1600` (1.6 mm), `key_normalReturn=800` (0.8 mm),
  `key_press=50` (0.05 mm), `key_return=30` (0.03 mm), `key_topDead=1000`
  (1.0 mm), `key_bottomDead=0`, `key_press_pro=1000` (1.0 mm).
- `auto_calib_enable=1`; calibration top/bottom arrays populated and matching
  live rest ADC readings (~30k top vs ~17–21k bottom).
- Lighting: effect option 21 (`RGB跑马`), raw mode byte `85`, H=144, S=255,
  V=30, speed=26; all per-key modes dynamic; RGB all white; Caps/Fn/WinLock
  indicators on; sleep timeout 0; tactile light off.
- `key_map_cover` empty (1000) on every key; `key_bind_mode` all 0.
- Fn layer populated: Esc→`5s_Reset`, F1→`☀️-`, F2→`☀️+`, F7–F12 media
  transport/volume, Del→`wasd🔁arr`, Backspace→`💡SW`, `\`→`Next💡`,
  C/M→`⚙️1`, ↑→`💡+`, LWin→`Win🔒`, ←→`💡Spd-`, ↓→`💡-`, →→`💡Spd+`.

## Verified vs. unverified summary

| Area                                                              | Status                                                                    |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------- |
| USB/HID descriptors, report sizes, endpoints                      | Confirmed                                                                 |
| Read command/response framing, CRC, address map for RT            | Confirmed (all 25 addresses read live)                                    |
| Heartbeat, 0xFD telemetry frame, 25 Hz burst behaviour            | Confirmed                                                                 |
| Live decoded keyboard configuration                               | Confirmed                                                                 |
| Write/save/reset/DFU/calibration/profile-switch command behaviour | Documented from JS only (not sent; read-only constraint)                  |
| Config export/import encryption details (format, validation)      | Documented; passphrase redacted                                           |
| Profile banking internals (global vs. per-profile addresses)      | Unknown                                                                   |
| Exact write acknowledgement frame (`0x01` vs. `0x04` vs. other)   | Unknown                                                                   |
| 979-byte telemetry variant (averaged 6 samples)                   | Documented from JS; not observed                                          |
| 0x3530 / 0x3531 physical product identity                         | Unknown / Documented from firmware paths                                  |
| Polling rate actual Hz                                            | Inferred from endpoint `bInterval=1` (high speed); no UI/protocol setting |
