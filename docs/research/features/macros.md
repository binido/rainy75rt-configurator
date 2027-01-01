# Macros — Confirmed Absent for Rainy 75 RT

## Verdict

**Macros are not supported for Rainy 75 RT in the live legacy configurator
(WOB驱动 0.2.2).** This corrects the secondary analysis, which listed macros
for RT (e.g. “90 actions”) and a macro keycode category.

## Evidence (Documented from live bundle)

1. **Navigation hidden.** Store `navsList` order is:
   `[按键映射, 高级按键, 灯光设置, 性能设置, 宏(value 5), 其他设置]`, gated by
   `navsOpenList[index]`. RT has
   `navsOpenList = [true, true, true, true, false, true]`, so the 宏 item is
   never shown; `currentNav` can never reach 5 from the sidebar.
2. **Key picker macro category hidden.** RT `charReplaceOpenList =
[true, true, true, false]` where index 3 is 宏按键 (Macro Key). The
   `keysReplace` component only fetches `getMacroSpecialActionsData` and
   renders macro keys when `charReplaceOpenList[3]` is true. Macro keycodes
   M1–M10 (`151..160`) are therefore unreachable.
3. **No RT protocol methods.** The Rainy 75 RT `methods` object contains no
   macro methods (`getMacroData`, `setMacroData`, macro storage areas, etc.).
   By contrast, macro storage addresses/commands exist in other device configs
   and the Rainy 98 command-ID protocol has macro command IDs
   (`cmd_macro_stop_type`, `cmd_macro_req_count`, `cmd_macro_enable`,
   `cmd_macro_length`, `cmd_macro_addr`, `cmd_macro_data_area`). None of these
   are wired for RT.
4. **No RT capability fields.** RT config lacks `isExistMacroActionsList`,
   `isNeedMouseAction`, `macroAllowActionsNum`, `macroDelayMax`,
   `macroMethodsList`, `macroActionsList`, `macroDataProcessType`; those
   fields appear in other device configs.
5. **Shared UI exists but unreachable.** The app bundle contains macro page
   components (`MacroPageNew` for deviceType 0 in `app~648002f7`, `MacroPage`
   lazy chunk) and macro message strings, because the same driver serves
   other WOB devices. `getDeviceData` on RT never returns `macroData`; the
   macro nav and page are unreachable for RT.

## What macro UI implies for other devices (not used by RT)

For context only, visible strings and components describe recording macro
actions (keyboard/mouse actions, delays, stop modes: 正常停止, 释放停止,
按下停止, 释放立即停止, 播放次数后停止 with repeat count 1–255), up to 5
macro keys in some models, and macro key slots M1–M10. These are out of scope
for Rainy 75 RT and were not reverse-engineered in detail.

## Confidence

- **Documented**: capability flags, hidden navigation/key category, absence
  of RT macro protocol methods in the live legacy configurator.
- **Confirmed**: live RT `getDeviceData` reads expose no macro data; all
  reachable RT UI features align with the capability flags (no macro tab
  visible in the flags).
