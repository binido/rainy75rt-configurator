# Hall-Effect Performance (Rainy 75 RT)

## Concept

Every key has a mode (`key_property`, 1 byte):

- `0` — **普通模式 (Normal)**: fixed actuation and release points (like a
  mechanical switch).
- `1` — **RT模式 (RT)**: dynamic Rapid Trigger; actuation/release positions
  move continuously with key travel; dead zones bound the active region.
- `2` — **RT-Pro模式 (RT-Pro)**: RT plus an **initial trigger distance**
  (`key_press_pro`), which must be crossed before RT behavior begins.

RT-Pro is available on Rainy 75 RT (`RTProMode = 1`). The initial trigger
distance was added in firmware 0.0.38 (changelog); the connected keyboard runs
0.0.43.

**Confidence:** all 8 stored regions, units, current live values, mode-only
`key_property` writes, and full 8-region write/readback round-trips are
**Confirmed** on firmware v0.0.43. UI slider ranges/defaults are **Documented**
from the live bundle.

## Memory map (all values `uint16 LE`, unit = 0.001 mm = 1 µm)

| Field              | Address      | Length    | Meaning                                |
| ------------------ | ------------ | --------- | -------------------------------------- |
| `key_property`     | `0x80080654` | 81 bytes  | Per-key mode: 0 Normal, 1 RT, 2 RT-Pro |
| `key_normalPress`  | `0x80080510` | 162 bytes | Normal trigger / actuation point       |
| `key_normalReturn` | `0x800805B2` | 162 bytes | Normal release point                   |
| `key_press`        | `0x80080288` | 162 bytes | RT trigger distance (RT / RT-Pro)      |
| `key_return`       | `0x8008032A` | 162 bytes | RT release distance                    |
| `key_topDead`      | `0x800803CC` | 162 bytes | RT top dead zone                       |
| `key_bottomDead`   | `0x8008046E` | 162 bytes | RT bottom dead zone                    |
| `key_press_pro`    | `0x80080798` | 162 bytes | RT-Pro initial trigger distance        |

Units: stored value `V` corresponds to `V / 1000` mm (e.g. `1600 = 1.6 mm`).
UI display divides by 1000 and shows 3 decimals.

## UI parameters (Documented from live bundle)

### Normal mode

| Parameter          | UI label               | Range        | Step    | Default (live/UI)  |
| ------------------ | ---------------------- | ------------ | ------- | ------------------ |
| `key_normalPress`  | 触发值 (Trigger Value) | 0.1 – 3.3 mm | 0.01 mm | 1.6 mm (live 1600) |
| `key_normalReturn` | 回弹值 (Release Value) | 0.1 – 3.3 mm | 0.01 mm | 0.8 mm (live 800)  |

- Ordering rule: release point must remain below trigger by ≥ 0.1 mm unless
  the “allow approach/equal” switch (`isEqual`) is enabled. If trigger is
  dragged below 0.15 mm, `isEqual` is forced on and release = trigger.
- Out-of-order correction toast: “ERROR Reset point value must be smaller
  than actuation point value”.
- Mode switch labelled “Allow actuation to approach or equal reset”.

### RT mode

| Parameter        | UI label                                                  | Range                 | Step                  | Default (UI/live)                    |
| ---------------- | --------------------------------------------------------- | --------------------- | --------------------- | ------------------------------------ |
| `key_press`      | RT灵敏度 / RT触发距离 (RT Sensitivity / Trigger Distance) | 0.01 or 0.1 – 1.00 mm | 0.005 mm (or 0.01 mm) | UI 0.5 mm; live stored 0.05 mm (50)  |
| `key_return`     | RT回弹距离 (RT Release Distance)                          | 0.01 – 1.00 mm        | 0.005 mm (or 0.01 mm) | UI 0.5 mm; live stored 0.03 mm (30)  |
| `key_topDead`    | RT顶部死区 (RT Top Dead Zone)                             | 0 – 1.00 mm           | 0.005 mm (or 0.01 mm) | UI 0.1 mm; live stored 1.0 mm (1000) |
| `key_bottomDead` | RT底部死区 (RT Bottom Dead Zone)                          | 0 – 1.00 mm           | 0.005 mm (or 0.01 mm) | UI 0.1 mm; live stored 0 mm (0)      |

- `lessThan` switch (“Allow RT sensitivity and trigger distance < 0.1”):
  changes trigger/sensitivity minimum from 0.1 mm to 0.01 mm. When reading a
  key whose stored trigger is < 0.1 mm (live default 50 = 0.05 mm), the UI
  enables this switch automatically.
- `smallerSteps` switch (“Enable higher step accuracy (0.005mm)”): enables
  0.005 mm step; otherwise 0.01 mm. Default on in the UI data.
- `RTPrecision` slider sets both RT trigger and RT release to the same value
  when moved; numeric inputs can then set them independently.
- Warning toast when trigger or release ≤ 0.1 mm: setting thresholds too
  small may be unstable.
- The `showRT` switch toggles individual RT trigger/release distance controls
  vs. the combined RT sensitivity slider.

### RT-Pro mode

Adds:

| Parameter       | UI label                                | Range        | Step    | Default (live) |
| --------------- | --------------------------------------- | ------------ | ------- | -------------- |
| `key_press_pro` | 初始触发行程 (Initial Trigger Distance) | 0.1 – 3.3 mm | 0.01 mm | 1.0 mm (1000)  |

In RT-Pro mode the Rt sliders (sensitivity, trigger, release, top/bottom dead
zones) remain active; the Normal trigger/release sliders (`itinerary`,
`resilience`) are disabled (`disabledStatus = perRadio !== 0` when
`RTProMode === 1`). The semantics described by the in-app tip: after the
actuation point is triggered for the first time, trigger/reset positions are
dynamically adjusted during pressing, ending after lifting to the reset point.

## Write / readback protocol (Confirmed in Phase 4)

- Changing mode only: `writePerformanceModeData` writes `key_property`
  (81 bytes) then reads it back and checks equality.
- Any other parameter change: `writePerformanceData` writes **all eight**
  regions in order: `key_property`, `key_normalPress`, `key_normalReturn`,
  `key_press`, `key_return`, `key_topDead`, `key_bottomDead`,
  `key_press_pro`, then reads all eight back and compares each array. If any
  write fails or readback differs, returns failure → UI toast “Modification
  Failed” (提示内容51) and refreshes values from readback.
- Writes use full region lengths (81 or 162 bytes) via opcode `0x03`. No
  automatic save is issued; the user must press Save (`0x02`).
- Values sent are `mm * 1000` as integers (JavaScript `Math.round`/toFixed
  via slider quantization).

## Game key presets (Documented)

The 性能模式 tab has a 按键预设 drawer with five presets whose full 81-key
parameter arrays ship in the RT config:

1. 无畏契约 (Valorant) — includes optional `SOCD（A-D）` checkbox
2. CS — includes optional `SOCD（A-D）` checkbox
3. 英雄联盟 (League of Legends)
4. PUBG
5. 三角洲行动 (Delta Force)

Applying a preset (`keyPresetSet`) writes the preset's `keyModeDate`,
`keyNormPressDate`, `keyNormReturnDate`, `keyPressDate`, `keyReturnsDate`,
`topPressDeadDate`, `bottomPressDeadDate`, `protectPressDate`, and writes
`key_map_cover` (162 bytes) to the preset's SOCD-A-D map (checked vs unchecked
variants). The preset arrays are vendor configuration data and are not copied
into this document.

## Live values on the connected keyboard (Confirmed)

Read from `0x80080144`-era configuration on 2027-01-01 (all 81 keys uniform):

| Region             | Live value | Interpreted |
| ------------------ | ---------- | ----------- |
| `key_property`     | 0 (all)    | Normal mode |
| `key_normalPress`  | 1600 (all) | 1.600 mm    |
| `key_normalReturn` | 800 (all)  | 0.800 mm    |
| `key_press`        | 50 (all)   | 0.050 mm    |
| `key_return`       | 30 (all)   | 0.030 mm    |
| `key_topDead`      | 1000 (all) | 1.000 mm    |
| `key_bottomDead`   | 0 (all)    | 0.000 mm    |
| `key_press_pro`    | 1000 (all) | 1.000 mm    |

No per-key deviations were present on this unit.

## Display on key canvas (Documented)

- Normal mode: two lines `normalPress/1000` and `normalReturn/1000` (3
  decimals).
- RT mode: four lines `press/1000`, `return/1000`, `topDead/1000`,
  `bottomDead/1000`.
- RT-Pro mode: one line `protectPress/1000` plus RT four-line block (when
  `RTProMode === 1`).
- Icons/badges distinguish RT and RT-Pro modes; values reflect the
  lowest-selected-key representative rule in the UI when multiple keys are
  selected.

## Limitations / unknowns

- Exact hardware algorithm for dead zones and RT filtering is firmware-side.
- No live RT actuation test was performed (read-only; no key presses); only
  stored configuration and rest telemetry were verified.
- The UI defaults shown before selecting a key (e.g. 0.5 mm triggers) differ
  from factory-stored RT values (0.05/0.03 mm); the app updates from readback
  when a key is selected.
