# Key Mapping (Rainy 75 RT)

## Overview

The legacy configurator exposes key mapping on the 按键映射 tab. The keyboard
has 81 physical keys and two remappable layers:

- **主层 (Main layer, layer 0)** — `key_map` at `0x80080144`, 162 bytes
  (81 × `uint16 LE`).
- **FN层 (Fn layer, layer 1)** — `key_map_fn` at `0x800801E6`, 162 bytes
  (81 × `uint16 LE`).

The Fn layer is activated by the Fn key (key code `401` at index 76 in the
factory map). Layer buttons are shown in the Key Mapping tab only; changing
the active tab resets the UI to the main layer.

`keyReplace` writes 2 bytes (`uint16 LE`) at `base + 2 * index` where base is
`0x80080144` for layer 0 and `0x800801E6` for layer 1. Writes go directly to
the keyboard's working memory; the user must press 保存 (`0x02`) to persist.
Right-clicking a key writes the empty code `1000` (`0x03E8`).

**Confidence:** layout, values, and live configuration are **Confirmed** by
reading both regions from the physical keyboard. Write offsets and UI
behaviours are **Documented** from the live legacy bundle (write commands were
not sent).

## Key encoding

- Each key slot is a **16-bit little-endian value** stored directly (not the
  3-byte `[flags, hi, lo]` encoding used for some other WOB devices).
- Modifier-only keys use negative numbers, stored as 16-bit two's complement:
  `LCtrl = -8 (0xFFF8)`, `LShift = -7`, `LAlt = -6`, `LWin = -5`,
  `RCtrl = -4`, `RShift = -3`, `RAlt = -2`, `RWin = -1`.
- The browser decoder sign-extends values with bit 15 set; the encoder adds
  65536 to negative values before splitting into two bytes.
- Empty / disabled slot: `1000` (0x03E8).
- Standard HID keyboard usages: `4..119`; extended F-keys `F13..F24`:
  `104..115`; mouse keys `251..255`; system/media `201..225`; special
  functions `301..321`; Fn keys `401..404` (RT base key list exposes `401`
  Fn).

### Keycode families visible for Rainy 75 RT

`charReplaceOpenList = [true, true, true, false]`:

1. **基本字符 (Basic chars)** — full 87-key base keyboard catalog plus the
   14-key numpad and 3 numpad operators (HID usages 4–119, modifiers,
   `Print`, `ScrLock`, `Pause`, `Insert/Home/PgUp/Del/End/PgDn`, arrows,
   `NumLock`, `Menu`, etc.).
2. **扩展字符 (Extended chars)** — `F13..F24` (104–115) and five mouse
   buttons: `MouseL=251`, `MouseR=252`, `MouseM=253`, `Mouse4=254`,
   `Mouse5=255`.
3. **功能字符 (Functional chars)** — three sub-groups:
   - **系统 (System)** — `201 🔊+`, `202 🔊-`, `203 🔇`, `204 ⏯️`, `205 ⏹️`,
     `206 ⏮️`, `207 ⏭️`, `208 🧮`, `209 📧`, `210 Explorer`, `211 Search`,
     `212 HOME`, `213 Back`, `214 Stop`, `215 Forward`, `216 Refresh`,
     `217 Bookmarks`, `218 ControlPanel`, `219 MediaPlayer`, `220 ☀️+`,
     `221 ☀️-`, `222 MAC_LAU`, `223 MAC_MIS`, `224 MAC_ASS`, `225 VK_PERIOD`.
   - **键盘 (Keyboard)** — `305 InitSet`, `306 ~ESC`, `307–310 ⚙️1..4`
     (profile switch, 1 s cooldown), `311/312 💡+/💡-`, `313/314
Next💡/Prev💡`, `315 💡SW`, `316 Win🔒`, `317/318 💡Spd+/💡Spd-`,
     `320 wasd🔁arr`, `321 🌐`, `401 Fn`, `1000` empty/blank.
   - **其他 (Other, shown because `isHaveRTKeyChars = true`)** —
     `301 BootLoader`, `302 Reboot`, `303 DisableEx`, `304 EnableEx`.
4. **宏按键 (Macro keys)** — **hidden** (`charReplaceOpenList[3] = false`);
   macro keys M1–M10 (`151..160`) and the entire Macro tab are unavailable on
   Rainy 75 RT.

Two other key features in the shared store — `长按键` (long-press key) and
`组合按键` (mapping combo) — are gated off by `featureOpenList =
[true, false, false]`, and the current 0.2.2 UI renders no selector for them.
They are considered **Documented absent/not exposed** for RT.

## Fixed Fn keys

`FnFixedKeys` for Rainy 75 RT: **`[0, 13, 28, 43, 62, 71, 73, 78, 79, 80]`**.
Attempting to change any of these on the Fn layer shows “Fixed keys cannot be
remapped” (提示内容55). Main-layer remapping of these keys is still allowed.

Live Fn-layer factory values at those indices:

| Index | Main key  | Fn mapping        | Keycode  |
| ----- | --------- | ----------------- | -------- |
| 0     | Esc       | `5s_Reset`        | 319      |
| 13    | Del       | `wasd🔁arr`       | 320      |
| 28    | Backspace | `💡SW`            | 315      |
| 43    | `\        | `                 | `Next💡` | 313 |
| 62    | C         | `⚙️1` (Profile 1) | 307      |
| 71    | ↑         | `💡+`             | 311      |
| 73    | LWin      | `Win🔒`           | 316      |
| 78    | ←         | `💡Spd-`          | 318      |
| 79    | ↓         | `💡-`             | 312      |
| 80    | →         | `💡Spd+`          | 317      |

## Live physical key order (Confirmed)

Reading `key_map` at `0x80080144` from the physical keyboard with factory
mapping identifies the 81-key compact 75% layout index order:

- 0–14: `Esc, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, Del, Home`
- 15–29: `` ` ~, 1 !, 2 @, 3 #, 4 $, 5 %, 6 ^, 7 &, 8 *, 9 (, 0 ), - _, = +, Backspace, End ``
- 30–44: `Tab, Q, W, E, R, T, Y, U, I, O, P, [ {, } ], \ |, PgUp`
- 45–58: `Caps, A, S, D, F, G, H, J, K, L, ; :, ' ", Enter, PgDn`
- 59–71: `LShift, Z, X, C, V, B, N, M, , <, . >, / ?, RShift, ↑`
- 72–76: `LCtrl, LWin, LAlt, Space, Fn`
- 77–80: `RCtrl, ←, ↓, →`

Live Fn layer has media/brightness/light controls on F1–F12 and other fixed
keys as listed above; all other Fn slots are `1000` (empty).

## UI flow and selection helpers

- Key picker categories are driven by `charReplaceOpenList`; selecting a key
  then a char emits `keyReplace` and writes immediately.
- Multi-select via click/drag; toolbar fast-select offers All / WASD / number
  row / main-key set / None / Invert (`getFastSelectList` lists:
  `[32,46,47,48]`, `[16..25]`, `[31..40,46..54,60..66]`).
- Key boxes show a red/selected overlay; right-click clears the key.
- No write readback comparison is done for key remapping (unlike performance
  and switch-body writes).
- **Persistence:** immediate RAM write; explicit Save (`0x02`) required.
  Config/profile switch prompts the user to save first.

## Limitations / unknowns

- Write-acknowledgement frame type is unverified (no writes sent).
- Profile/global scope of layer data is firmware-controlled and not
  established (see [../features/profiles-and-config-io.md](profiles-and-config-io.md)).
- The exact keycode catalog is 219 entries in the bundle's keycode map; this
  document lists families and values relevant to RT-visible pickers. Values
  for `Fn2..Fn4` (402–404) are defined globally but not exposed in the RT
  key picker.
