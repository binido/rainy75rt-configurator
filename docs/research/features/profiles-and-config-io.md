# Profiles and Configuration Import/Export

## Profiles (onboard configurations)

### Overview

Rainy 75 RT has four profile slots (配置1..配置4). The sidebar/bottom bar
shows four config items; one is active, and each has an editable name.

**Confidence:** active profile, names, enable flags, `key_configName` writes,
`configSwitch3` writes, `0xC0` profile switching (`BE C0 06 00 cfg ED`, ~219 ms
echo with no USB disconnect), and `0x8008xxxx` per-profile banking vs.
`0x8007xxxx` device-global storage are all **Confirmed** on firmware v0.0.43.

### Regions

| Region           | Address      | Length | Meaning                                                           |
| ---------------- | ------------ | ------ | ----------------------------------------------------------------- |
| `currentConfig`  | `0x800701F0` | 12 B   | Status block                                                      |
| `configSwitch3`  | `0x800701F4` | 1 B    | Enable flag for profile index 2 (配置3) — also `currentConfig[4]` |
| `configSwitch4`  | `0x800701F8` | 1 B    | Enable flag for profile index 3 (配置4) — also `currentConfig[8]` |
| `key_configName` | `0x80070268` | 256 B  | Four 64-byte name slots (index 0..3)                              |

Observed `currentConfig` layout (live `[1,0,0,0, 0,0,0,0, 0,0,0,0]`):

- `[0]` — active profile index (`0..3`); live `1` (配置2).
- `[1..3]` — zero on live unit; meaning **Unknown**.
- `[4]` — enables profile 3 (0 disabled, 1 enabled); live 0.
- `[5..7]` — zero; meaning **Unknown**.
- `[8]` — enables profile 4; live 0.
- `[9..11]` — zero; meaning **Unknown**.

### Profile names

- Each name slot is 64 bytes UTF-8, zero-padded.
- The app reads the whole 256-byte block and strips zero bytes per 64-byte
  chunk; non-empty chunks become profile names.
- Editing: dialog limits name to 10 JavaScript characters; empty name is
  rejected; on confirm, UTF-8 bytes are padded to 64 bytes with zeros and
  written to `key_configName + 64 * index`; then the app reads 64 bytes back
  and decodes the first `length` bytes.
- Live names:
  - slot 0: `Mac`
  - slot 1: `Windows`
  - slot 2: `默认配置3`
  - slot 3: `默认配置4`

### Enable switches

- Clicking “配置开关” opens a drawer with `开启配置3` and `开启配置4`
  switches.
- `setConfigSwitch({flag})`: `flag=true` writes `[0/1]` to
  `configSwitch3` (`0x800701F4`); `flag=false` writes to `configSwitch4`
  (`0x800701F8`).
- Disabled profiles cannot be selected: toast “This configuration is not
  enabled” (提示内容90).

### Switching profiles

- Clicking a non-active config:
  - If it is config 3/4 and its enable flag is 0, blocked by above toast.
  - Otherwise shows confirm dialog “Please make sure you have saved the
    current profile before switching. Continue?”
  - On confirm: loading overlay “配置切换中”, sends
    `changConfig({configNum})` = `[BE C0 06 00 configNum ED]` (6 bytes,
    padded to 1024), timeout 500 ms.
- Device notification: the global `inputreport` handler checks for
  `[BE C0 06 00 ...]` (for `heartbeatGetType 0`) and compares `t[4]` with the
  currently selected config; if different, shows loading and emits
  `configChange`. The page waits 2 seconds, clears selection, reloads all
  device data (`getDeviceData`).
- The `⚙️1..4` keycodes (values 307–310) are hardware profile-switch keys
  with a 1-second cooldown.
- Profile switch failed string exists (“Profile Switching Failed”) but no
  explicit failure path was observed beyond timeout/no notification.

### Per-profile vs. global settings

**Confirmed on firmware v0.0.43 (Phases 4–5).** Comparing live reads across
Profile #1 (`Mac`) and Profile #2 (`Windows`), and toggling active profile via
`0xC0`, confirmed:

- **`0x8008xxxx` regions are per-profile banked in firmware** (`key_map`,
  `key_map_fn`, `key_map_cover`, `key_bind_mode`, `bind_key_setting`, all 8
  Hall-effect performance regions, RGB lighting regions, `auto_calib_enable`,
  `tactile_light`). Switching via `0xC0` immediately exposes the selected
  profile's bank at the same `0x8008xxxx` addresses.
- **`0x8007xxxx` regions are device-global** (`top_value`, `bot_value`,
  `key_body`, `firmwareVersion`, `currentConfig`, `key_configName`). Only
  profile names (`0x80070268`, 4 × 64 B) and enable flags (`0x800701F4`,
  `0x800701F8`) have fixed multi-profile slots.

## Configuration export / import

Available under 其他设置 (Other Settings) for RT
(`otherSettingOpenStatus.exportConfigContent` all true; import uses same
section names). Import/export UI hides sections not present in the file.

**Confidence:** all Documented from live bundle; no import/export file was
generated on hardware.

### Export

1. User checks any of: 按键映射 (key mapping), 高级按键 (advanced keys),
   性能设置 (performance settings), 灯光设置 (lighting). Must select at least
   one (提示内容91).
2. App builds a JSON object:

   | Field                                                                                                                                            | Content                                                                       |
   | ------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------- |
   | `productId`                                                                                                                                      | device product ID (`13615` for RT)                                            |
   | `firmwareVersion`                                                                                                                                | packed firmware `version` value (e.g. `43`)                                   |
   | `keysStatus`                                                                                                                                     | boolean — key mapping included                                                |
   | `advancedKeysStatus`                                                                                                                             | boolean — advanced keys included                                              |
   | `propertyStatus`                                                                                                                                 | boolean — performance included                                                |
   | `keysLight`                                                                                                                                      | boolean — lighting included                                                   |
   | `keyNameList`                                                                                                                                    | `Array.from(keyValueList)` = 2 arrays (main, Fn) × 81 keycodes                |
   | `rearCoverList`                                                                                                                                  | 81 SOCD override keycodes (`key_map_cover`)                                   |
   | `rearCoverPriorityList`                                                                                                                          | priority array (RT has empty/undefined; present for type-1 devices)           |
   | `keyBindModeList`                                                                                                                                | 81 mode bytes                                                                 |
   | `bindKeySettingList`                                                                                                                             | array of 48-byte arrays for keys with mode 1 or 2                             |
   | `keyModeList`                                                                                                                                    | 81 key mode bytes                                                             |
   | `keyNormPressList`, `keyNormReturnList`, `keyPressList`, `keyReturnList`, `keyPressDeadzoneList`, `keyReturnDeadzoneList`, `keyProtectPressList` | 81-value arrays each                                                          |
   | `light`                                                                                                                                          | `{ rgb: 255 bytes, rgbMode: 85 bytes, rgbSwitch: 9 bytes, dynamic: 5 bytes }` |

3. JSON is encrypted with a symmetric passphrase-based AES (CryptoJS
   compatible; hardcoded vendor passphrase redacted in this research) and the
   resulting Base64 text is saved/downloaded as a `.json` file named
   `WOB_Setting_For_<productName>.json` (e.g. `WOB_Setting_For_Wob Lab Rainy 75
RT.json`). Toast “Export Successful”.

### Import

1. File input accepts `.json` / MIME `application/json` (invalid type shows
   nothing or “Please choose a valid JSON file” for switch-body import
   variant).
2. File text is decrypted with the same redacted passphrase; failure → toast
   “文件解密失败” / parse error handled.
3. Validation:
   - `productId` must equal current device product ID, otherwise error
     “Please import a file compatible with the current device” (提示内容92).
   - `firmwareVersion` must equal current packed firmware version, otherwise
     error “Please ensure that the firmware version of the imported
     configuration file matches the device firmware version” (提示内容106).
4. Checkboxes are shown for sections whose `*Status`/`keysLight` flags are
   true; all existing sections default to selected? (for existing flags set to
   true in `toLeadIntoCheckObj` when present).
5. Confirm import:
   - Keys: `importKeysValueData` pads both layers to 81 with empty `1000`,
     writes 162 bytes each to `key_map` and `key_map_fn`.
   - Advanced: `importAdvancedKeysValueData` writes `key_map_cover` (padded to
     81 with 1000) and `key_bind_mode` (padded with 1000? code fills missing
     with 1000 — note odd for mode array), then writes each `bindKeySettingList`
     item to 48-byte slots for keys with mode 1/2.
   - Performance: `importPropertyData` writes all 8 regions, padding missing
     values with 0.
   - Lighting: `importKeysLightData` writes raw rgb (255), rgbMode padded to
     85? (pads to 81 then writes 85 using original length), rgbSwitch (9),
     dynamic (5).
   - Calls Save (`0x02`) automatically; loading overlay ends at 100%; toast
     “Import successful, the device will reload shortly.” / “请勿触碰键盘 3 秒”
     (提示内容98/99). App reload is indicated in strings; exact reload trigger
     not required for protocol.

### Encryption (redacted)

The export cipher is AES with a hardcoded vendor passphrase (CryptoJS
`AES.encrypt(jsonString, passphrase).toString()` and
`AES.decrypt(cipher, passphrase)`). The passphrase is a vendor secret and is
**not recorded** in this repository. Compatibility with existing vendor
exports would require the secret or a user-supplied passphrase; clean-room
implementation should define its own export format unless advised otherwise.
