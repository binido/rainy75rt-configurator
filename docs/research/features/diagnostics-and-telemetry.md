# Diagnostics, Key Tester, and Live Telemetry — Rainy 75 RT

## How the live travel-depth stream works (Confirmed on hardware)

The legacy app's 测试 (Tester) tab calls 开始测试 (Start Test). In test mode
the main page starts a `setInterval` that sends the heartbeat command every
**1000 ms** (for RT `heartbeatGetType = 0`; for `heartbeatGetType = 1` devices
like Rainy 98 the loop instead waits 40 ms for a heartbeat response carrying
key data).

On the physical Rainy 75 RT, a single heartbeat
`[BE 00 05 00 ED]` (padded to 1024 bytes) triggers a **burst of up to 50
telemetry reports** with type `0xFD`:

- Measured interval between frames: **≈39.6 ms** (min 39.5, max 39.7 over 10
  consecutive intervals) → **≈25.25 Hz**.
- Measured frames per heartbeat: **50 frames** total (e.g. 40 frames in first
  1.6 s + 10 frames in following 1 s; another test 40 + 10 + 10 quiet).
- First frame latency after heartbeat write: ~12–33 ms.
- A second heartbeat 1 s later starts another burst; with the app's 1 Hz
  heartbeat the stream appears continuous while the tester is open.
- No frames were emitted in 1.5 s before the first heartbeat, and none in
  passive windows after the 50-frame burst finished.
- In our read-only session, commands sent after the burst finished received
  clean first-frame `0x04` responses.

All burst frames in the timing capture had type `0xFD`, length field `1001`,
valid CRC-16/MODBUS and `0xED` terminator.

**Confidence:** frame format, timing, burst size, CRC, and decoded values are
**Confirmed** on `/dev/hidraw10`. UI columns/formulas are **Documented** from
the bundle.

## Telemetry frame format

### 1001-byte frame (`0xFD`, observed)

| Bytes      | Field                                                                                    |
| ---------- | ---------------------------------------------------------------------------------------- |
| 0          | `0xBE` start marker                                                                      |
| 1          | `0xFD` type                                                                              |
| 2–3        | `plen` = 1001 = `0x03E9`, **little-endian**                                              |
| 4..997     | 994-byte payload                                                                         |
| 998–999    | CRC-16/IBM (Modbus) over bytes `0..997` (first `plen-3` bytes), stored **little-endian** |
| 1000       | `0xED` end marker                                                                        |
| 1001..1023 | zero padding to 1024-byte report                                                         |

Payload decoding (Confirmed for first arrays; remaining layout observed):

- uint16 LE array #0 (81 values, bytes 4..165): **raw key ADC values** per key
  index (`0..80`). At rest live values ~30,287–31,398.
- uint16 LE array #1 (81 values, bytes 166..327): **key heights in µm**
  (0.001 mm units). At rest live values 0–14 µm (noise).
- Array #2 (81 values, bytes 328..489): copy of array #0 in our sample
  (identical values).
- Array #3 (81 values, bytes 490..651): another raw snapshot, slightly
  different values (≈ −40..−50 counts from array #0 in our sample); purpose
  unknown (probably filtered/pre-scaled sample).
- Array #4, #5 (81 values each): zeros in our sample.
- 11 trailing uint16 values (bytes 976..997): e.g. `(0, 1, 487, 0, 0, 0, 0,
3321, 0, 0, 0)` in one frame and `... 3240 ...` in another; purpose unknown.
- The app uses only arrays #0 (`keyValues`) and #1 (`keyHeights`).

### 979-byte frame (`0xFD`, documented from JS parser; not observed)

The parser also handles a second length:

- `plen = 979` (`0x03D3`) for 81-key devices (or 811 for 67-key devices).
- Same structure: `BE FD lenLE`, payload from offset 4, CRC-16 over first
  `plen-3` bytes, stored LE at `plen-3..plen-2`, `ED` at `plen-1`.
- Payload = 6 × 81 uint16 LE (486 values, 972 bytes).
- App averages the 6 values for each key index:
  `avg[i] = (n[i] + n[i+81] + ... + n[i+5*81]) / 6`, emits `keyValues` with
  `keyHeights = []` (no height array).

## Key Tester UI (Documented)

- Two buttons: 开始测试 (Start) / 结束测试 (End).
- Tip: “After starting the test, press the key until it bottoms out, and use
  the inverted value to verify whether the key's calibration is accurate.”
- When active (`isStartKeyTester`):
  - Key boxes show two values:
    1. raw current value displayed as `heartbeatKeyValues[index] >> 4`.
    2. height percentage from `formatNumber(heartbeatKeyHeights[index], index)`:
       ```text
       height_mm = heartbeatKeyHeights[i]            // already µm / 1000
       scaled = round(1000 * height_mm)              // µm
       height_max_num = switch height in µm (e.g. 3375 for 万磁王)
       if scaled > height_max_num - 3: return 100
       return ceil(scaled / (height_max_num / 100))
       ```
       (i.e. percentage of configured switch travel, capped at 100%).
  - If exactly one key is selected, the UI also emits
    `getHeartbeatKeyHeights` with that key's height.
- End Test clears interval ID, resets `isStartKeyTester`, clears
  `heartbeatKeyValues` / `heartbeatKeyHeights` and `keyBodyHeightList`.
- Tester is disabled when device not allowed? `handleStartTest` requires
  `isAllowedCal = true` (true for RT).
- Switching performance sub-tab away from Tester automatically ends the test.

## Calibration display reuse

During calibration (`isBegin`), the same `keyValues` array is used with
`>> 4` for current/max/min per key (see
[calibration-and-switches.md](calibration-and-switches.md)). The calibration
logic reads raw (unshifted) values for threshold comparisons and writes them
to `top_value`/`bot_value`.

## Live hardware sample

From a captured frame (`telemetry-frame.bin`):

- Header: `BE FD E9 03`
- Raw values at rest (first 10): `30477, 30682, 30707, 30876, 30807, 30561,
30769, 30707, 30853, 30287`
- Heights (first 10 µm): `0, 0, 5, 0, 5, 0, 0, 5, 0, 0`
- CRC calculated over first 998 bytes = `0x45FE`, stored little-endian bytes
  `FE 45`; terminator offset 1000 = `0xED`; remaining bytes zero.

## Other diagnostics notes

- The app's key canvas also displays active switch body name/color during the
  switch settings sub-tab, and calibration max/min during calibration.
- No separate diagnostics log page exists; driver/firmware logs are presented
  as “更新日志”/“更多帮助” readme tabs (static text).
- Hardware-side offline calibration mode (button C on power-up) is documented
  in firmware changelog (see calibration doc).

## Limitations / unknowns

- Meaning of telemetry arrays #2–#5 and 11 trailing values is Unknown (the
  vendor app ignores them).
- 979-byte averaged frame was not observed; only parsed code documents it.
- Height accuracy/units were verified only at rest near zero; no key presses
  were induced to test full-travel scaling (read-only policy).
- Whether telemetry stream starts automatically with `0xFE` or other commands
  (aside from heartbeat) is unverified; only heartbeat-triggered burst was
  tested.
