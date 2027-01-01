# Advanced Key Modes — Combo and DKS

## Entry point

The 高级按键 (Advanced Keys) tab has three sub-features for Rainy 75 RT
(`advancedFeatureOpenList = [true, true, true]`):

1. **SOCD** — see [socd.md](socd.md)
2. **组合键 (Combo / Group key, badge `MK`)**
3. **DKS (Dynamic Keystroke, badge `DKS`)**

Mode selection is stored per key in `key_bind_mode` (`0x80081DE0`, 81 bytes):

- `0` = normal
- `1` = combo/group key
- `2` = DKS

Per-key advanced configuration occupies a 48-byte slot at
`bind_key_setting + 48 * keyIndex`, where `bind_key_setting` base is
`0x80080D00`. Slots for indices 0..80 span `0x80080D00`–`0x80081C2F`
(3888 bytes), ending before `key_bind_mode` at `0x80081DE0`.

Reading a key's advanced data (`getCurrentKeyDKSData`) reads 48 bytes at
`0x80080D00 + 48*index`. The live read of slot 0 (mode 0) returned:

```
00*16 | e803 e803 e803 e803 | 6400 b80b 0800 1800 1000 | ff*13 | 01
```

Interpreting it with the documented field layout gives: trigger modes all 0,
four empty keycodes (1000 each), topJourney = 100 (0.1 mm), bottomJourney =
3000 (3.0 mm), singleTime storage 8 (÷8 = 1), delay storage 24 (÷8 = 3),
random storage 16 (÷8 = 2), padding `0xFF` ×13, cover = 1. The slot exists
even when mode is 0; its fields are only used when mode is 1 or 2.

**Confidence:** base address, 48-byte slot layout, Combo (mode 1) and DKS
(mode 2) RAM write/readback sequences are **Confirmed** on firmware v0.0.43;
physical key-press triggering behaviour and exact firmware tick units for DKS
bands/timings remain **Inferred/Unknown**.

## Combo / Group key (`组合键`, mode 1)

### Behaviour

Pressing the bound key can trigger up to four configured keycodes together.
The “当前设置是否触发原本按键值” switch controls whether the original key value
is also produced:

- Switch ON → cover byte = `0`
- Switch OFF → cover byte = `1`

(Readback treats `cover === 0` as “trigger original key”.)

### Parameters

| Field          | Slot offset | Size | Encoding                        | Limits                                                                      |
| -------------- | ----------- | ---- | ------------------------------- | --------------------------------------------------------------------------- |
| Trigger modes  | 0–15        | 16 B | not used for combo (left as-is) | —                                                                           |
| Group keycodes | 16–23       | 8 B  | 4 × `uint16 LE` keycodes        | each keycode from key picker; empty = `1000`; at least 1 non-empty required |
| Cover          | 47          | 1 B  | `0` or `1`                      | see above                                                                   |

UI slots are 4 boxes; clicking an empty box assigns the next keycode; clicking
a box opens the key picker; each slot has a delete control. Confirm requires
a selected key (`提示内容85`) and ≥1 combo key (`提示内容86`).

### Write sequence (`groupKeysSetting`)

1. Write `[1]` to `key_bind_mode + index` (1 byte).
2. Write 8 bytes (4 × keycode u16 LE) to `bind_key_setting + 48*index + 16`.
3. Write `[cover]` (1 byte) to `bind_key_setting + 48*index + 47`.

Right-clicking a combo/DKS key resets mode to `0` via
`keyBindModeSetting(index, 0)`.

## DKS (`Dynamic Keystroke`, mode 2)

### UI behaviour

- 4 action slots, each with a keycode and four trigger-zone bands along key
  travel. Bands can be dragged/resized; each band settles to one of:
  - no band (trigger mode `0`),
  - short band (0.2 rem width, mode `2`),
  - long band (1.4 rem width, mode `1`).
    A single key code can occupy a full-travel band (mode `1` across bands, UI
    width 4.2 rem) or partial bands. Clicking an existing band clears it and
    its trigger mode(s).
- Timing selects:
  - 单次按下时间 (single press time): `1..50`
  - 延迟时间 (delay time): `0..10`
  - 随机延迟时间 (random delay time): `0..10`
- Travel sliders:
  - DKS顶部触发键程 (top trigger travel): `0.1..3.2 mm`, step `0.1 mm`
  - DKS底部触发键程 (bottom trigger travel): `top+0.1..3.3 mm`, step `0.1 mm`
    (if top = 3.2 mm then bottom = 3.3 mm).
- Cover switch “当前设置是否触发原本按键值” same as combo (ON → `0`, OFF → `1`).
- Validation:
  - must have at least one action key set (提示内容84),
  - must have at least one non-zero trigger mode among all actions
    (提示内容83),
  - a key must be selected first (提示内容85).

### 48-byte slot layout

| Offset | Size | Field                                   | Encoding                                                                                                   |
| ------ | ---- | --------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| 0–15   | 16 B | Trigger modes                           | 4 actions × 4 mode bytes (`triggerMode1..4`); each byte `0` off, `1` long band / full band, `2` short band |
| 16–23  | 8 B  | Action keycodes                         | 4 × `uint16 LE`; empty = `1000`                                                                            |
| 24–25  | 2 B  | Top trigger travel (`topJourney`)       | `uint16 LE`, µm = `round(1000 * mm)`; default 1000 (UI default 1.0 mm; live slot read 100)                 |
| 26–27  | 2 B  | Bottom trigger travel (`bottomJourney`) | `uint16 LE`, µm; default 3000 (3.0 mm)                                                                     |
| 28–29  | 2 B  | Single press time                       | `uint16 LE` = `8 * value` (UI value 1..50; read divides by 8)                                              |
| 30–31  | 2 B  | Delay time                              | `uint16 LE` = `8 * value` (UI 0..10)                                                                       |
| 32–33  | 2 B  | Random delay time                       | `uint16 LE` = `8 * value` (UI 0..10)                                                                       |
| 34–46  | 13 B | Padding                                 | `0xFF` (13 bytes) written on confirm                                                                       |
| 47     | 1 B  | Cover                                   | `0` = trigger original key value, `1` = suppress                                                           |

### Write sequence (`DKSKeysSetting`)

The UI builds a 34-byte list: 16 trigger-mode bytes, 8 keycode bytes, 2-byte
top, 2-byte bottom, 2-byte single, 2-byte delay, 2-byte random. Then:

1. Write `[2]` to `key_bind_mode + index`.
2. Write 48 bytes: `[...list(34), 0xFF ×13, cover]` to
   `bind_key_setting + 48*index`.

### Trigger-mode semantics (Inferred/Unknown)

The mode byte values 0/1/2 represent disabled / long band / short band in the
UI. Firmware interpretation of the four bands (how they map to travel regions
between `topJourney` and `bottomJourney`, and whether timing units are 1/8 ms
or another tick) is **Inferred/Unknown**; exact timing units and band
thresholds were not tested on hardware.

## Export/import interaction

- `exportBindKeySettingList` reads 48-byte slots for every key whose
  `key_bind_mode` is `1` or `2` and returns them in order.
- `importAdvancedKeysValueData` writes `key_map_cover` (162 B),
  `key_bind_mode` (81 B), then writes each exported slot to
  `bind_key_setting + 48*keyIndex` for keys with mode 1 or 2. If an imported
  mode array omits slots, defaults are padded (array padded with `1000` for
  cover/mode lists per import code).

## UI notes

- Selecting a key with mode 1 loads its 4 keycodes from slot bytes 16–23 and
  cover from byte 47; mode 2 additionally loads trigger modes, travel and
  timings and reconstructs band widths.
- Selecting a key with mode 0 clears both the combo and DKS UI.
- Mode badges `MK` and `DKS` appear on key boxes in the Advanced tab.

## Limitations

- Physical key-press triggering of Combo/DKS bindings and exact firmware DKS
  band/timing units were not exercised on hardware (RAM write and readback of
  mode 1 and mode 2 slots are Confirmed in Phase 4).
