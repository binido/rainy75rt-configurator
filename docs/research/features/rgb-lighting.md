# RGB Lighting — Rainy 75 RT

## Scope

Rainy 75 RT has per-key RGB backlight only:

- `keyLightNavsOpenList = [true, false, false, false]`: **背光灯 (Backlight)**
  only; 边框灯 (border), LOGO灯, 矩阵灯 are hidden.
- `logoLightLength = 0`, `dotLightLength = 0`, layout lists empty; no logo/dot
  light protocol methods in the RT config.
- `specialLightSetting = { lightListType: 0, tactileLight: true,
lightingDir: false, winLockLight: true, FnLight: true, CapsLight: true,
sleepTime: true, colorType: false }`.

**Confidence:** all regions read live and decoded are **Confirmed**; UI
ranges, effect list, write sequence are **Documented** from the live bundle.
Writes were not sent.

## Memory map

| Region             | Address      | Length | Format                                                                                                                                   |
| ------------------ | ------------ | ------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `key_Rgb`          | `0x80080A20` | 255 B  | 85 LEDs × 3 bytes `[R, G, B]`, 0–255 each                                                                                                |
| `key_RgbMode`      | `0x80080B1F` | 85 B   | per-LED mode: `0` = dynamic (`DL` badge), `1` = static                                                                                   |
| `key_Rgb_public`   | `0x80080B80` | 9 B    | `[0]` rgb_enable, `[1]` cap_enable, `[2]` unknown, `[3]` rgb_fn_enable, `[4..7]` light_sleep_time (u32 LE seconds), `[8]` win_lock_state |
| `key_dynamic`      | `0x80080B78` | 5 B    | `[0]` light_mode raw, `[1]` light_h, `[2]` light_s, `[3]` light_v, `[4]` light_speed                                                     |
| `tactile_light`    | `0x80080B8A` | 1 B    | 0/1                                                                                                                                      |
| `rgb_enable`       | `0x80080B80` | 1 B    | alias of public[0]                                                                                                                       |
| `cap_enable`       | `0x80080B81` | 1 B    | alias of public[1]                                                                                                                       |
| `rgb_fn_enable`    | `0x80080B83` | 1 B    | alias of public[3]                                                                                                                       |
| `light_sleep_time` | `0x80080B84` | 4 B    | `uint32 LE` seconds                                                                                                                      |
| `win_lock_state`   | `0x80080B88` | 1 B    | alias of public[8]                                                                                                                       |
| `light_mode`       | `0x80080B78` | 1 B    | alias of dynamic[0]                                                                                                                      |
| `light_h`          | `0x80080B79` | 1 B    | alias of dynamic[1]                                                                                                                      |
| `light_s`          | `0x80080B7A` | 1 B    | alias of dynamic[2]                                                                                                                      |
| `light_v`          | `0x80080B7B` | 1 B    | alias of dynamic[3]                                                                                                                      |
| `light_speed`      | `0x80080B7C` | 1 B    | alias of dynamic[4]                                                                                                                      |

Note: `key_Rgb_public[2]` is live `1`; its meaning is unknown (not decoded by
the app). The 4-byte sleep timer spans bytes 4–7 of the 9-byte public read;
only the first two bytes are used by `getKeyLightData` (`a[4] + 256*a[5]`),
which is sufficient for the 0–1800 s option list.

## LED mapping (81 logical keys → 85 physical LEDs)

`key_Rgb` has 85 RGB entries. The hardware/LED wiring order differs from the
key index order for the first 75 entries. The RT config contains an 81-entry
mapping `h`:

- Logical keys `0..74` map to LED `h[i]` where `h[0..74]` is a serpentine
  permutation of `0..74`: `14..0` (row 0, indices 0–14), `15..29` (row 1,
  indices 15–29), `44..30` (row 2, indices 30–44), `45..58` (row 3, indices
  45–58), `71..59` (row 4, indices 59–71), and `72..74` (row 5 left modifiers,
  indices 72–74).
- Logical key `75` (Space, 6.25u) maps to **five** LEDs `75..79`
  (`h[75] = [75,76,77,78,79]`); all five share the same color/mode; the app
  reads the middle LED (index 77) as the displayed spacebar color.
- Logical keys `76..80` map to LED `80..84`.

`getKeyLightData` builds logical arrays by indexing the LED arrays through
this map; `writeLightData` maps logical arrays back to LED order and writes
the full 255-byte RGB buffer then the full 85-byte mode buffer.

## Global controls (Documented UI + Confirmed reads)

| Control                    | UI                           | Range/options                                    | Default UI     | Live stored | Write command                             |
| -------------------------- | ---------------------------- | ------------------------------------------------ | -------------- | ----------- | ----------------------------------------- |
| Master switch 开启灯光     | switch                       | 0/1                                              | off in UI init | 1 (on)      | `lightSwitchChange flag 8` → `0x80080B80` |
| Brightness 灯光亮度        | slider                       | 0–40 step 1; warning if >10                      | 10             | 30          | flag 3 → `0x80080B7B`                     |
| Fn layer lighting Fn层灯光 | switch                       | 0/1                                              | off init       | 1 (on)      | flag 10 → `0x80080B83`                    |
| Caps Lock light Caps键灯光 | switch                       | 0/1                                              | off init       | 1 (on)      | flag 9 → `0x80080B81`                     |
| Win Lock light Win锁灯光   | switch                       | 0/1                                              | off init       | 1 (on)      | flag 11 → `0x80080B88`                    |
| Light sleep 灯光休眠时间   | select                       | Never 0; 1,2,3,5,10,15,20,25,30 min = 60..1800 s | 0              | 0 (Never)   | flag 12 → `0x80080B84`, 4-byte LE uint32  |
| Reverse direction 反向灯光 | hidden (`lightingDir=false`) | —                                                | —              | —           | flag 5 ignored by RT method               |
| Color type 彩色灯光        | hidden (`colorType=false`)   | —                                                | —              | —           | flag 7 ignored by RT method               |

Brightness warning text: “Brightness higher than 10 might cause instability
when the USB power supply is not powerful enough.” Confirming >10 requires
dialog confirmation.

## Dynamic effect controls (Documented UI + Confirmed reads)

- **灯效选择 (Effect)**: `lightListType = 0` uses a 20-item preset list of
  logical option values:

  | Option value | Label       | Option value | Label       |
  | ------------ | ----------- | ------------ | ----------- |
  | 1            | 冰蓝常亮    | 24           | 星光点点    |
  | 3            | 七彩横光    | 25           | 星罗棋布    |
  | 5            | 冰蓝呼吸    | 29           | 波光粼粼    |
  | 12           | 三色呼吸    | 30           | 钢琴RGB     |
  | 13           | RGB左右翻滚 | 32           | 单色片花    |
  | 14           | RGB上下翻滚 | 33           | RGB片花     |
  | 16           | RGB聚中变化 | 35           | 冰蓝单点亮  |
  | 18           | RGB中心旋转 | 39           | 单点十字亮  |
  | 21           | RGB跑马     | 43           | 单点全局RGB |
  | 23           | 七彩呼吸    | 50           | 单色闪闪    |
  - Write: `lightSwitchChange flag 0` writes raw byte
    `4 * optionValue + 1` to `0x80080B78`.
  - Read: app computes `lightingPattern = (raw - 1) / 4`.
  - Live raw byte = `85` → option 21 = **RGB跑马**.

- **Hue H (灯效H值)**: slider 0–255 step 1; UI default 188; live 144.
  `lightSwitchChange flag 1` → `0x80080B79`.
- **Saturation S (灯效S值)**: slider 0–255 step 1; UI default 255; live 255.
  flag 2 → `0x80080B7A`.
- **Speed (灯光速度)**: slider 0–255 step 1; UI default 50; live 26.
  flag 4 → `0x80080B7C`.
- **Tactile / haptic light (触觉灯光)**: switch; shown because
  `specialLightSetting.tactileLight = true`; flag 13 → `0x80080B8A`; live 0.
  Firmware changelog says tactile light mode added in 0.0.43 (the version
  installed here).
- Info popovers: per-key static/dynamic explanation; effect selection applies
  only to keys in dynamic mode; H/S/speed not supported by some dynamic
  effects.

## Per-key color editing (Documented UI; reads Confirmed)

- Mode buttons: 静态模式 (`value 1`) / 动态模式 (`value 0`). Confirm calls
  `lightChange(true)` → writes selected keys' `rgbColorModeData` and
  `rgbColorData`.
- Color picker (hue slider + box) plus numeric R/G/B inputs 0–255; changes
  apply on color-change/picker input.
- `writeLightData` writes `key_Rgb` (255 B) then `key_RgbMode` (85 B), then
  reads both back and maps them to logical arrays.
- Live: `key_RgbMode` all `0` (dynamic for all keys), `key_Rgb` all
  `255,255,255` (white). With dynamic mode active, static RGB values are not
  used until per-key mode changes to static.

## Persistence

All `lightSwitchChange` and `writeLightData` writes are immediate RAM writes.
The bottom toolbar Save (`0x02`) persists them to flash. Live values reflect
previous device state (H=144/V=30/speed=26/effect 21 etc.).

## Limitations / unknowns

- `key_Rgb_public[2]` and the upper 2 bytes of the 4-byte sleep timer are not
  decoded by the app.
- Global `lightListType 1` mode lists (e.g., 34 option list) and lighting
  direction/group lists exist in the bundle for other devices but are not used
  for RT.
- Logo/board/border lighting is absent on RT; related keycodes (w list) are
  hidden by `isHaveOtherLightChars=false`.
- No lighting read/write command test was permitted; write sequence is from
  source. Brightness warning and confirm dialogs are UI-only.
- Effect option values are non-contiguous; raw byte encoding is
  `4 * option + 1` for RT's `lightListType 0`, verified by the live raw
  byte 85 and decode `(85 - 1) / 4 = 21`.
