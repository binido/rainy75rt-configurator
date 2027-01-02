# Switch Bodies and Calibration — Rainy 75 RT

## Switch body configuration

### Fixed switch list (Confirmed live + Documented UI)

Rainy 75 RT uses `switchSettingType = 0`: a fixed list of four switch types,
selected per key in 轴体设置. `isHaveAdvancedSwitch = false` and there are no
custom switch profiles or body-import features.

| Value | Chinese label | English (vendor naming)    | Travel (`height_max_num` µm) | Color RGB       |
| ----- | ------------- | -------------------------- | ---------------------------- | --------------- |
| 0     | RGB万磁王     | RGB Magneto / TTC KOM(RGB) | 3375 (3.375 mm)              | (189, 70, 70)   |
| 1     | 万磁王        | Magneto / TTC KOM          | 3375 (3.375 mm)              | (255, 150, 150) |
| 2     | 磁玉Pro       | CiYu Pro                   | 3355 (3.355 mm)              | (102, 210, 206) |
| 3     | 天王轴电竞版  | TianWang Gaming            | 3344 (3.344 mm)              | (255, 69, 0)    |

- Storage: `key_body` at `0x80070144`, length 162 bytes = 81 × `uint16 LE`
  values `0..3`.
- Live read: all 81 keys = value **1** (万磁王).
- UI selects keys (multi-select), chooses one of the four switch types, then
  confirms. If the selected result would contain >4 distinct switch values,
  toast “Supports 4 different switch types at the same time” (irrelevant with
  4 fixed values, but the guard exists).
- Confirm dialog warns to recalibrate after replacing switches, check switch
  seating, and recommends disconnecting USB before physically changing
  switches.
- Write: `writeKeyBodyData` encodes 81 uint16 values (162 bytes), writes to
  `0x80070144`, then reads 162 bytes back and verifies equality (**Confirmed**
  on firmware v0.0.43 in Phase 6). Toast success “修改成功” or failure
  “Modification Failed”. Persistence: RAM until Save.
- Switches are used for:
  - `height_max_num` in Key Tester percentage display (F-DIAG-02),
  - factory calibration/height conversion in firmware.

### Custom switch bodies (absent)

The bundle's global switch catalog (13 types including POM万磁王, 磁玉, 磁玉
Gaming, 兵王磁轴, 白蛇磁轴, 泰山磁轴, 磁神轴, 八宝轴粉, 獠牙轴) and custom
switch slots are used by other models (Zen 65 RT has
`key_body_custom1..4` at `0x80070368..0x80070668` and a body-import UI). Rainy
75 RT does **not** expose these: no custom slot addresses, no
`writeReplaceKeyBodyData`, `keysBodyImportOpenStatus = false`.

## Calibration

### Regions

| Region              | Address      | Length | Encoding                                               |
| ------------------- | ------------ | ------ | ------------------------------------------------------ |
| `top_value`         | `0x80070000` | 162 B  | 81 × `uint16 LE` (unsigned) calibration top ADC values |
| `bot_value`         | `0x800700A2` | 162 B  | 81 × `uint16 LE` calibration bottom ADC values         |
| `auto_calib_enable` | `0x80080B89` | 1 B    | 0/1 auto-calibration flag                              |

Live reads (Confirmed):

- `auto_calib_enable = 1` (enabled).
- `top_value` range ~30,293–31,407 raw counts; `bot_value` range ~17,405–21,188.
- Live telemetry at rest gave raw ADC values ~30,287–31,398, close to
  `top_value`, and heights 0–14 µm; so rest = high raw count (top), pressed
  bottom = lower raw count (bottom) on this unit.

### Manual per-key calibration flow (Confirmed on firmware v0.0.43)

1. **Start (`0xFE 01`)**: send `[BE FE 06 00 01 ED]` padded to 1024 bytes.
   Firmware `v0.0.43` immediately streams autonomous **979-byte** (`BE FD D3 03`)
   averaged `0xFD` frames at **~83.3 Hz (~12.0 ms interval)** containing
   `6 × 81` `uint16 LE` raw ADC samples averaged per key (exact CRC-16/MODBUS
   LE, `nonzero_tail = 0`).
   - **Firmware v0.0.43 exclusion rule (Confirmed live)**: sending `0x00`
     heartbeat while `0xFE 01` is active cancels/suppresses the 979-byte stream
     until `0xFE 00` is sent. Key Tester (`0x00`) and manual calibration (`0xFE`)
     must therefore be strictly mutually exclusive, and if no frame arrives
     within ~250 ms after unrelated HID traffic, send `0xFE 01` once more.
2. **Direction detection**: on the first calibration frame, each key's polarity
   is set to rising-on-press (`"0"`) if resting raw > 32768, else
   falling-on-press (`"1"`). On the tested Rainy 75 RT unit, all 81 keys rest
   around 30,287–31,434 (`<= 32768`, falling-on-press).
3. **Min/max tracking & resting lock**: for each frame:
   - Rising-on-press: update `max` when `raw > max`; update `min` when
     `raw < min` and resting is unlocked.
   - Falling-on-press: update `max` when `raw > max` and resting is unlocked;
     update `min` when `raw < min`.
   - Once a key moves more than `3000` raw ADC counts (`max - min > 3000`), its
     resting endpoint locks to prevent release rebound overshoot. (The vendor
     app uses one global `calFlag` across all keys; our clean-room
     `CalibrationAccumulator` tracks resting lock per key so pressing one key
     does not prematurely freeze untouched keys.)
   - A key passes calibration once `max - min > 7000` raw ADC counts; Finish is
     enabled once at least one key passes.
4. **Cancel (`0xFE 00`)**: send `[BE FE 06 00 00 ED]` padded to 1024 bytes.
   Firmware immediately halts the 979-byte stream with 0 stray frames and 0 USB
   disconnects; no bounds are written.
5. **Finish & write calibrated bounds (Confirmed on firmware v0.0.43)**:
   - Send `[BE FE 06 00 00 ED]` and drain any in-flight `0xFD` frames.
   - Read current `top_value` (`0x80070000`, 162 B) and `bot_value`
     (`0x800700A2`, 162 B) via `0x04`.
   - Merge **only** keys that passed `> 7000` span (leaving untouched keys
     unchanged):
     - rising-on-press: `top[key] = min`, `bot[key] = max`
     - falling-on-press: `top[key] = max`, `bot[key] = min`
   - Encode both arrays as 81 × `uint16 LE` (162 B each), write `top_value`
     (`0x80070000`) and `bot_value` (`0x800700A2`) via `0x03` (both confirmed
     to return `BE 03 05 00 ED`), verify bit-for-bit via `0x04` readback, and
     optionally commit to flash with `0x02` Save.

### Auto-calibration

- Toggle 自动校准 in the calibration tab.
- Calls `openAutoCalibration({value})`: writes `[1]` or `[0]` to
  `auto_calib_enable` (`0x80080B89`, **Confirmed** on firmware v0.0.43 in
  Phase 6), waits 100 ms, then immediately calls Save (`0x02`). Toggle
  debounced 500 ms. Success toast “设置成功”.
- Tip text: firmware continuously optimizes calibration during use, but manual
  calibration is still required.
- Live device has it enabled.

### Calibration UI displays (Confirmed telemetry + Documented UI)

- Each key shows three numbers while calibrating: current raw `>> 4`,
  `max >> 4`, `min >> 4`.
- Keys become marked selected (check overlay) as they satisfy threshold.
- Key body/switch mismatch warning: ensure configured switch types match
  installed switches before calibrating; otherwise adjust on switch page.
- Calibration page disallows save? Actually Save warns if calibration in
  progress; import/export switches to key mapping tab with notice.

### Offline calibration (firmware-only, Documented from changelog)

Firmware 0.0.33 added full-key offline calibration:

- Hold key **C** while powering on → enter calibration mode (light turns red).
- Press keys; successfully calibrated key lights green.
- Press **F + N + S** to save and exit.
  This mode is independent of the web app; not exercised on hardware.

### Raw/scale details

- Telemetry raw values are 16-bit unsigned (ADC counts ~30k at rest).
- Calibration `top_value`/`bot_value` store raw ADC counts directly (not
  shifted), matching the telemetry raw array.
- Tester/calibration UI shifts raw by 4 bits (`>> 4`) for display and uses
  height in µm (0.001 mm) from telemetry second array.

## Limitations / unknowns

- Exact calibration curve mapping from ADC to mm lives in firmware; the app's
  switch calibration point tables are static data not needed for the protocol.
- Full physical 81-key bottom-out + `0x02` flash save persistence across a cold
  USB power cycle has not been automated (reversible `+1` ADC RAM-only writes
  and exact readback restores were verified instead).
