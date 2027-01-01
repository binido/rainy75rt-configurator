# SOCD (Snap Tap / Post-Overlay) — Rainy 75 RT

## Availability and mode

- `SOCDSettingType = 0` for Rainy 75 RT.
- `advancedFeatureOpenList[0] = true` → SOCD tab is visible.
- There is **no** priority/type-1 UI and no `key_map_cover_priority` region
  in the RT config. Those belong to Zen 65 RT (`SOCDSettingType = 1`,
  priority array at `0x800806A5`, 67 bytes).
- No dedicated SOCD indicator setting exists on RT. The SOCD override is
  displayed by the key box overlay text and mentioned in the info popover.

**Confidence:** read and RAM write of `key_map_cover` (including A-D and W-S
opposing-key quick setup) are **Confirmed** on firmware v0.0.43. Physical
key-press cancellation behaviour remains untested.

## Storage

- Region: `key_map_cover` at `0x8008097E`, length 162 bytes = 81 ×
  `uint16 LE` keycode, indexed by physical key index.
- Value semantics: keycode emitted instead of/over the normal mapping for that
  physical key (same keycode space as `key_map`), empty `1000`.
- Writes (`SOCDSetting`): 2 bytes at `0x8008097E + 2 * index`.
- Persistence: RAM write; requires Save (`0x02`) to persist (same as key map).
- Sector size/region is read in startup `getDeviceData`
  (`getKeySOCDMappingData`).

## UI workflow

- 高级按键 → SOCD tab.
- Selecting keys and choosing a keycode from the picker emits
  `advancedKeyReplace`; for RT (`SOCDSettingType 0`) only `SOCDSetting` is
  called (the priority branch requires type 1).
- Right-clicking a key in SOCD tab writes empty `1000`.
- Quick Setup buttons:
  - **A-D一键设置** (`SOCDOneClickSetting(0, false)`):
    `SOCDOneClickSettingIndex = [46, 48, 32, 47]`. Uses indices 0 and 1:
    writes `D` (keycode 7) at index 46 and `A` (4) at index 48
    (i.e. swapping A/D logical output on the physical A/D key sockets).
  - **W-S一键设置** (`SOCDOneClickSetting(1, false)`):
    uses indices 2 and 3: writes `S` (keycode 22) at index 32 (physical W) and
    `W` (keycode 26) at index 47 (physical S) — the same opposing-key swap as
    A-D.
  - With `SOCDSettingType = 0`, the `flag` priority argument is false and no
    priority command is sent.
- Warnings shown in the info popover (提示内容13–15):
  - Post-overlay does not distinguish main layer vs. Fn layer when pressed
    while cancelling a pressed key.
  - Designed for single-player gaming; use caution in multiplayer and check
    anti-cheat policies per game.
  - Right-clicking quickly clears the key's SOCD setting.

## Priority mode (not available on RT, Documented)

For type-1 devices (Zen 65 RT):

- Quick setup buttons offer `后输入优先` (last-input priority: flag true,
  priVal 0), `A优先`/`W优先` (priVal 1), `D优先`/`S优先` (priVal 2).
- Per-key priority low/high via `priorityChange`; blocked when
  `firmware.version < 24` with “Please update to the latest firmware first”.
- Priority array `key_map_cover_priority` (1 byte per key) written via
  `SOCDOneClickSetting`.

None of these controls are rendered on Rainy 75 RT because
`SOCDSettingType === 0` and the priority array is absent.

## Live data (Confirmed)

`key_map_cover` read: all 81 values `1000` (no SOCD bindings active).

## Limitations / unknowns

- Firmware behaviour when both opposing keys are pressed (last-input wins vs.
  cancel) could not be tested without physical key presses.
- Interaction with per-key RT/Normal modes and Fn layer is firmware-defined;
  the UI note explicitly says SOCD does not distinguish main/Fn.
