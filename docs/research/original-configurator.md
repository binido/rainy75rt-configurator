# Original Configurator (`https://wobwxe.com/`)

## 1. What is live at the root

**WOBHub 2.0.16** (Next.js SPA; title `WOBHub`; build query
`site-config.js?v=2.0.16-20261227`; last modified 2026-12-27).

- **Confirmed live UI**: Connect screen “请连接您的设备”,
  “支持通过有线、2.4G 接收器链接，不支持蓝牙连接”, help link “找不到设备?点击查看帮助”
  (opens toast: “设备连接帮助 / 请使用 USB 有线或 2.4G 接收器连接设备，暂不支持蓝牙连接。”),
  buttons “演示模式”, “配置方案”, language menu (中文/English/한국어/日本語),
  “主题与壁纸”, “体验评分”, “设置”, window controls, “Rainy75 V2 升级 / 恢复”.
- **Demo mode** lists two devices: `Rainy75 V2` and `Wob Mouse`, each with
  battery 90%, profile selector `配置1`, and lighting quick action. No Rainy 75
  RT, Rainy S1 or GL68 card in demo. Switching to configuration solutions opens
  cloud community/本地资源/我的云盘 views with Rainy75 V2 lighting presets.
- **Documented from bundles**: products referenced include Rainy75 V2, Wob
  Mouse, Rainy S1, GL68; cloud account/community, screen/GIF editor, AI
  lighting, dynamic lighting library, firmware package `20261215-1beta1`
  (main v0.90, receiver v0.69) for Rainy75 V2. `site-config.js` exposes
  offline Windows installer 2.0.16 and `legacyWebsiteUrl: "./legacy/index.html"`.
- **Scope note**: WOBHub is not the Rainy 75 RT configurator. Its UI and
  communication layer are out of scope except to record that the legacy entry
  remains at `/legacy/index.html`.

## 2. Legacy configurator: WOB驱动 0.2.2

Served at `https://wobwxe.com/legacy/index.html` (HTTP 200, 10419 bytes,
last modified 2026-11-14). Vue 2 SPA with a service worker; 30 initial chunks

- 6 lazy chunks.

### Version and identity (Documented)

- App version constant in bundle: **`0.2.2`**.
- Changelog at “更新日志” drawer (latest first):
  - **0.2.2 (2025-12-28)** — fix slider limit value bug
  - 0.2.1 (2025-09-28) — known bug fixes
  - 0.2.0 (2025-08-30) — lighting/performance/page logic/style/driver performance improvements
  - 0.1.9 (2025-06-16) — driver optimization, fixes
  - 0.1.8 (2025-06-10) — driver optimization, fixes
  - 0.1.7 (2025-05-17) — fix DKS bottom trigger precision
  - 0.1.6 (2025-04-25) — Zen 65 RT support, game key presets
  - 0.1.5 (2025-03-15) — driver optimization
  - 0.1.4 (2024-12-27) — tactile light switch, firmware prompt improvements
  - 0.1.3 (2024-12-24) — config export/import, guide button
  - 0.1.2 (2024-12-20) — combo/DKS logic fixes
  - 0.1.1 (2024-12-12) — combo/DKS optimizations, disable some configs, key mapping fixes
  - 0.1.0 (2024-11-20) — mouse keys, drag-select, combo/DKS, initial trigger distance (firmware >= 0.0.38)
  - 0.0.13 (2024-10-31) — SOCD optimization
  - 0.0.12 (2024-10-21) — fixes
  - 0.0.11 (2024-10-20) — auto-apply sliders (still need save), static light preset colors, calibration tips
  - 0.0.10 (2024-10-18) — selection UI
  - 0.0.9 (2024-10-14) — TianWang Gaming switch
  - 0.0.8 (2024-10-12) — SOCD key marker, reverse display, RGB Magneto rename
  - 0.0.7 (2024-10-12) — calibration logic
  - 0.0.6 (2024-10-08) — driver optimization
  - 0.0.1 (2024-08-08) — initial driver
- Firmware changelog for Rainy 75 RT (readme module):
  - **0.0.47 (2025-05-19)** — fix system function key defect
  - 0.0.46 (2025-04-29) — BIOS fixes, auto-calibration optimization
  - 0.0.43 (2024-12-27) — tactile light mode, fixes
  - 0.0.42 (2024-12-12) — profile disable feature, combo/DKS optimization
  - 0.0.40 (2024-12-07) — sleep fix
  - 0.0.39 (2024-12-01) — fixes, auto-calibration parameter optimization
  - 0.0.38 (2024-11-20) — sleep fix, initial trigger distance
  - 0.0.34 (2024-10-18) — key ghosting fix
  - 0.0.33 (2024-10-14) — TianWang (Gaming) switch; full-key offline calibration mode (hold C while powering on; red light; calibrated keys green; F+N+S saves and exits)
  - 0.0.32 (2024-10-07) — firmware optimization
  - 0.0.26 (2024-09-28) — initial firmware
- Footer/help: ICP `赣ICP备2024040482号` → beian.miit.gov.cn; contact
  phone/email/QQ group and `www.woblab.cn` in help drawer.

### Connect screen (Confirmed live)

- Button “授权并连接设备” (authorize & connect device) → `navigator.hid.requestDevice`.
- Language dropdown (`中文` / English / 日本語 / 한국어) persisted in
  `localStorage["language"]`.
- ICP link. No theme toggle on connect page; theme button appears in device
  sidebar.
- Browser capability check: if `navigator.hid` missing, shows unsupported
  browser prompt page (提示内容2/3); QQ Browser / MQQBrowser goes to that prompt
  page without connection.

### Device page structure (Documented from live bundles)

Home (`currentPage 0`) → connect/select device → loading “数据读取中” →
Main page (`currentPage 1`) with sidebar and bottom toolbar:

- **Sidebar** (`SidebarPage`): logo, product name, vertical nav list from
  store `navsList`, gated by device `navsOpenList[index]`: 0. 按键映射 (Key Mapping, value 0)
  1. 高级按键 (Advanced Key, value 1)
  2. 灯光设置 (Lighting Settings, value 2)
  3. 性能设置 (Performance Settings, value 3)
  4. 宏 (Macro, value 5)
  5. 其他设置 (Other Settings, value 4)
- Sidebar right: settings/help drawer button (shows serial number via
  `0x1D`; tabs 更新日志 / 更多帮助), theme toggle (light/dark stored in
  `localStorage["data-theme"]`), language dropdown.
- **Bottom toolbar**:
  - 保存 (Save, shown when device `isNeedSave` true; sends `0x02`; success
    toast “保存成功”; disabled during calibration/test; warns while
    calibrating)
  - 重启 (Restart, sends `0xFF`; confirm “Are you sure you want to reboot the
    device?”; success toast “重启成功”)
  - 重置 (Reset current configuration, sends `0xEE`, toast “重置配置成功，即将重启”)
  - 退出 (Exit: closes HID, returns home)
  - Config box: 4 config items (配置1..4) with edit button (rename dialog,
    max 10 chars) and “配置开关” drawer with switches 开启配置3/开启配置4.
- **Keyboard canvas**: 81 key boxes; click/drag select keys; right-click
  clears mapping (context menu prevented); selection overlay checkmark; text
  render per tab:
  - Key Mapping: main/Fn keycode; layer selector 层/主层/FN层.
  - Advanced Keys: feature tabs `SOCD`, `组合键`, `DKS` (all gated true for
    RT); key boxes show override/mode badges (`MK` for combo, `DKS` for DKS).
  - Lighting: per-key color swatches; `DL` badge when per-key mode is
    dynamic.
  - Performance: per-key RT/Normal/RT-Pro badges and numeric values
    (normal: trigger/release 3 decimals; RT: trigger/release/top dead/bottom
    dead; RT-Pro: initial trigger + RT values).
  - Calibration: raw value >>4 and max/min per key.
  - Key Tester: raw value >>4 and height percentage per key.
- **Automatic config change detection**: global input report listener sees
  config-change notification (`[BE C0 06 00 ...]` for RT) and reloads data
  after 2 s with loading “配置切换中”; hardware config-change shortcut keys
  (`⚙️1..4`) exist in keycode catalog.
- **Disconnect**: `navigator.hid` disconnected event triggers full page reload
  when on home or `isReload` is true.

### Tabs / functions for Rainy 75 RT (Documented)

Rainy 75 RT capability flags (`0x352F`):

| Flag                             | Value                                                            | Effect                                                                                      |
| -------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `navsOpenList`                   | `[true,true,true,true,false,true]`                               | Key mapping, Advanced keys, Lighting, Performance, **Macro hidden**, Other settings visible |
| `featureOpenList`                | `[true,false,false]`                                             | Normal key mapping only; Long-press and mapping-combo hidden (no UI control rendered)       |
| `advancedFeatureOpenList`        | `[true,true,true]`                                               | SOCD, Combo, DKS visible                                                                    |
| `performanceSettingNavsOpenList` | `[true,true,true,true]`                                          | 性能模式 / 轴体设置 / 按键校准 / 测试                                                       |
| `keyLightNavsOpenList`           | `[true,false,false,false]`                                       | 背光灯 only; 边框灯/LOGO灯/矩阵灯 hidden                                                    |
| `firmwareOpenStatus`             | `[true,false,false]`                                             | Main firmware update button shown; other two hidden                                         |
| `charReplaceOpenList`            | `[true,true,true,false]`                                         | Basic, extended, functional key chars; macro keys hidden                                    |
| `otherSettingOpenStatus`         | keysBodyImport hidden, sleep hidden, export sections all enabled | Reset keyboard, import/export, firmware info only                                           |
| `SOCDSettingType`                | `0`                                                              | Per-key SOCD + quick setup; no priority UI                                                  |
| `RTProMode`                      | `1`                                                              | RT-Pro mode available                                                                       |
| `isHaveAdvancedSwitch`           | `false`                                                          | FTL/anti-disconnect/power-up auto-calibration hidden                                        |
| `switchSettingType`              | `0`                                                              | Fixed switch list (4)                                                                       |
| `heartbeatGetType`               | `0`                                                              | Key test heartbeat 1 Hz; calibration single request                                         |
| `deviceUpdateMethod`             | `0`                                                              | Wired DFU/UF2 flow                                                                          |
| `isNeedSave`                     | `true`                                                           | Save button visible                                                                         |
| `isHaveRTKeyChars`               | `true`                                                           | “Other” key char category shown (BootLoader/Reboot/DisableEx/EnableEx)                      |
| `isHaveOtherLightChars`          | `false`                                                          | Board/logo light key chars hidden                                                           |
| `isAllowedCal`                   | `true`                                                           | Calibration tab allowed                                                                     |
| `FnFixedKeys`                    | `[0,13,28,43,62,71,73,78,79,80]`                                 | Fixed Fn-layer keys                                                                         |

### Sub-pages and dialogs

- **Key Mapping (按键映射)**:
  - layer selector 主层 / FN层
  - category buttons: 基本字符 / 扩展字符 / 功能字符 (宏按键 hidden)
  - clicking a selected key opens the key picker on the right (keyboard 87-key
    catalog + numpad; F13–F24 + 5 mouse buttons; System media/launcher,
    keyboard special functions, Other RT keys). Clicking a char emits
    `keyReplace` → immediate `0x03` write to `key_map` (layer 0) or
    `key_map_fn` (layer 1).
  - Right-click key → writes empty code `1000`.
  - Toast if trying to remap a fixed Fn key on Fn layer: “Fixed keys cannot
    be remapped”.
  - `getFastSelectList` supports select all / WASD / number row / main key
    group / none / invert (toolbar fast-select component).
- **Advanced Keys (高级按键)**:
  - **SOCD** tab: key picker for override code; quick setup buttons
    `A-D一键设置`, `W-S一键设置`; right-click clears SOCD key. Info popover:
    SOCD does not distinguish main/Fn layers; caution for multiplayer games;
    right-click clears.
  - **组合键 (Combo)** tab: switch “当前设置是否触发原本按键值”; 4 key slots
    (empty 1000); Clear/Confirm. At least one combo key required
    (提示内容86); select key first (提示内容85). Saves mode byte 1, 4 keycodes
    in slot +16..23, cover byte at +47.
  - **DKS** tab: switch “当前设置是否触发原本按键值”; timing selects single
    press time (1–50), delay (0–10), random delay (0–10); 4 action slots, each
    with keycode and 4 draggable/resizable trigger bands (top trigger travel,
    bottom trigger travel); travel dialogs sliders 0.1–3.2 mm top and
    top+0.1–3.3 mm bottom (step 0.1). Validation: at least one trigger mode
    (提示内容83) and at least one key (提示内容84); select key first
    (提示内容85). Saves mode byte 2 and 48-byte slot.
- **Lighting (灯光设置)**:
  - 背光灯 only for RT.
  - Per-key mode: 静态模式 (value 1) / 动态模式 (value 0) with color picker
    - R/G/B numeric inputs (0–255) and Confirm.
  - Dynamic settings: effect select (20 presets for `lightListType 0`),
    H slider 0–255, S slider 0–255, Speed slider 0–255, tactile light toggle
    (shown), reverse-direction/color-type toggles hidden for RT.
  - Right column: brightness slider 0–40 (confirm warning above 10), lighting
    master switch, Fn layer lighting switch, WinLock light switch, Caps light
    switch, light sleep timeout select (Never, 1,2,3,5,10,15,20,25,30 min).
  - Info popovers: per-key color/dynamic notes, effect only applies to dynamic
    mode keys, H/S/speed unsupported by some effects.
- **Performance (性能设置)**:
  - **性能模式**: 按键预设 button (5 presets drawer); mode radio
    普通模式/RT模式/RT-Pro模式; toggles: 单独设置触发行程与回弹距离
    (RT modes), 允许灵敏度和触发距离 < 0.1 (RT modes), 启用更高步进精度
    0.005mm (RT modes), 触发行程与回弹距离可相等 (Normal mode, `isEqual`);
    sliders as specified in [features/hall-effect-performance.md](features/hall-effect-performance.md).
    Info tips explain Normal/RT/RT-Pro behavior and warnings.
  - **轴体设置**: fixed switch selection (4 options shown for RT) with
    multi-select; confirm prompts to recalibrate after switch replacement and
    disconnect USB before changing switches; max 4 switch types at once.
  - **按键校准**: 开始校准 / 放弃校准 / 完成校准 buttons; 自动校准 switch;
    five-step tips (verify installed switches, don't press keys for first few
    seconds, press keys to bottom out, cancel discards, finish records, keep
    hands off while auto-saving).
  - **测试**: 开始测试 / 结束测试; tip “After starting the test, press the
    key until it bottoms out, and use the inverted value to verify whether the
    key's calibration is accurate.”
- **其他设置 (Other Settings)**:
  - 重置键盘 section: 恢复出厂设置 button (confirm? description warns resets
    all settings; implementation sends `0xEF`, waits 1 s, reloads; toast
    “恢复出厂完成，即将重启”). Note: unlike reboot/reset, no confirm dialog
    code in this handler (observed code path).
  - 导入配置: 选择配置文件, 导入所选配置, section checkboxes for keys/advanced/
    performance/lighting present in file; accepts `.json`.
  - 导出配置: checkboxes for key mapping, advanced keys, performance settings,
    lighting; 导出所选配置 button. Must select ≥1 (提示内容91).
  - 固件信息: shows 固件版本 `vX.Y.Z` and 更新 button for RT.
  - Import/export/other settings hidden sections for RT: 轴体导入, 休眠设置.
  - Firmware update dialog (3-step stepper): 开始更新 → device switches to
    download/flash mode (mass storage “DLD”) → 下载固件 (select edition
    Stable, downloads `.uf2` to chosen path via File System Access API) →
    completion / restart.
- **Drawer**: 更新日志 (driver changelog), 更多帮助 (Readme with firmware
  changelog, contact info, website), serial number via `0x1D`.

### Toast / error messages observed in bundles (translated)

- Connection: “请先连接键盘”, “设备休眠或信息错误”, “设备初始化失败，请重新插拔设备
  后再试”, “仅USB接收器连接，设备休眠或未开启”, “请连接键盘后导入”.
- Save/calibration: “保存成功”, “校准进行中，请先完成或取消校准再保存”,
  “Success”, “Modification Failed”.
- Key mapping: “Fixed keys cannot be remapped”, “宏按键只可绑定普通按键”.
- Advanced: “Please set at least one trigger method for a DKS key”, “Please
  set at least one DKS key”, “Please select the key you want to bind”, “Please
  set at least one combination key”, “Please update to the latest firmware
  first”.
- Profiles: “Please make sure you have saved the current profile before
  switching. Continue?”, “This configuration is not enabled”, “Profile Name
  must be less than 10 letters”, “Profile Name must not be empty”, “Switching
  configurations...”, “Profile Switching Failed”.
- Lighting: “WARNING Brightness higher than 10 might cause instability when
  the USB power supply is not powerful enough.”, “请选择你需要修改的按键”.
- Import/export: “Please choose a valid JSON file”, “Please select at least
  one setting to export”, “Please import a file compatible with the current
  device”, “Please ensure that the firmware version of the imported
  configuration file matches the device firmware version”, “Import
  successful, the device will reload shortly.”, “After the configuration is
  successfully imported, it will be automatically saved to the keyboard.”,
  “Please do not touch the keyboard within 3 seconds”.
- Firmware: “New firmware has been detected. Please update promptly.”,
  “Click to start update. When keyboard is in flash mode, it will be
  recognized as USB storage device.”, “Select Version”, “File System Access
  API is not supported by your browser”, “Firmware Download Failed”, “Firmware
  Update Success”, “Please Select the Firmware Version First.”.
- Config switch notification: “Switching configurations...”; on switch data
  reload failure not surfaced.

### Network / storage

- `localStorage`: `language` (zh/en/jpn/ko), `data-theme` (light/dark).
- Firmware assets are fetched from same-origin relative paths under
  `./firmware/...` (not downloaded into the repository).
- No cloud account or external API usage in the legacy app observed; WOBHub
  root has cloud features only.
