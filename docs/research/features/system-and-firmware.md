# System Commands, Firmware, and Other Settings — Rainy 75 RT

## Persistence and system control commands

| Action                | UI                                                    | Command (padded to 1024 by transport) | Timeout                            | Result / toast                                               | Confidence             |
| --------------------- | ----------------------------------------------------- | ------------------------------------- | ---------------------------------- | ------------------------------------------------------------ | ---------------------- |
| Save to flash         | Bottom toolbar 保存 (shown because `isNeedSave=true`) | `[BE 02 05 00 ED]`                    | 200 ms                             | No HID ack on v0.0.43; single TX + settle + liveness read    | Confirmed (idempotent) |
| Reboot keyboard       | Bottom toolbar 重启 + confirm                         | `[BE FF 05 00 ED]`                    | 100 ms                             | No HID ack on v0.0.43; USB disconnects ~236 ms, boots ~2.3 s | Confirmed              |
| Reset current profile | Bottom toolbar 重置                                   | `[BE EE 05 00 ED]`                    | 100 ms; waits 1 s then page reload | “重置配置成功，即将重启”                                     | Documented (not sent)  |
| Factory recovery      | Other Settings → 恢复出厂设置                         | `[BE EF 05 00 ED]`                    | 100 ms; waits 1 s then page reload | “恢复出厂完成，即将重启”                                     | Documented (not sent)  |

Note: the secondary analysis called `0xEE` factory reset; live code uses
`0xEE` for resetting the current configuration, `0xEF` for full factory
recovery, and `0xFF` for reboot.

**Guard:** save/reboot/reset buttons are disabled during calibration or key
tester; save while calibrating shows warning “Calibration in progress”.

## Firmware version and update reminder

- Address: `firmwareVersion` `0x800701E8`, length 4.
- Encoding: `[patch, minor, major, reserved]`; display
  `"v" + e[2] + "." + e[1] + "." + e[0]`; packed `version = (e[2]<<16) +
(e[1]<<8) + e[0]`.
- Live read: `2b 00 00 00` → **v0.0.43**, packed `43`.
- Latest known for RT: `latestFirmwareNumber = 47` → `isNeedUpdateTip = version
< 47` → true on our keyboard. On startup `getDeviceData` shows a persistent
  notification “New firmware has been detected. Please update promptly.”
- Device firmware file records:
  - `NewFile` / `OldFile`: `0.0.47.uf2` →
    `./firmware/rainy75rt/master/0.0.47.uf2`
  - `NewFile_NetBar`: `0.0.53-netbar.uf2` →
    `./firmware/rainy75rt/master/0.0.53-netbar.uf2`
- Other RT variants: `0x3530` uses `./firmware/J75rt/master/0.0.47.uf2`
  (latest 47); `0x3531` uses
  `./firmware/rainy75rtkr/master/0.0.52.uf2` (latest 52).
- `getUpdateFirmwareStatus`: sends `[BE 74 05 00 ED]`, timeout 200 ms,
  returns `!response`. `updateFirmware` sets `isNetBar = !data`, so no reply
  routes to standard retail (`0.0.47.uf2`) while a reply routes to NetBar
  (`0.0.53-netbar.uf2`). **Confirmed** on physical standard retail Rainy 75 RT
  (`v0.0.43`): `0x74` emits no reply within 500 ms (`Standard` edition).
- Firmware update notification also shows “新固件已检测到，请及时升级” style
  prompt; `提示内容95` asks whether to continue updating if already latest.

## Wired firmware update workflow (RT, `deviceUpdateMethod 0`)

From 其他设置 → 固件信息 → 更新 (shown because `firmwareOpenStatus[0]=true`):

1. App queries firmware update status (`0x74`) to determine NetBar variant.
2. Opens “固件更新” dialog with a 3-step vertical stepper:
   - 开始更新 (Start Update) — description “键盘将切换到下载模式”
   - 下载固件 (Download Firmware) — “点击下载固件到指定路径”
   - 完成更新 (Complete Update) — “将重新启动键盘和驱动程序”
   - Warning: do not disconnect keyboard during firmware upgrade/rollback.
3. Clicking 开始更新 sends DFU command via raw transport:
   `[BE FC 05 00 ED]` (0xFC; 5 bytes padded to 1024), sets `isReload = false`,
   marks disconnected, advances to step 1.
4. The keyboard re-enumerates as a USB flash/mass-storage device (prompt
   text: “When keyboard is in flash mode, it will be recognized as USB storage
   device”; disk name “DLD”; “Do not disconnect the keyboard once flashing
   starts”).
5. The app waits/polls `navigator.hid.getDevices()` for a device with
   `vendorId = 14000` and the same product ID; when detected shows warning
   “Keyboard disconnected. Driver will restart.” and reloads after 2 s.
6. User selects edition (stable only in current UI), clicks 固件下载: app
   fetches the `.uf2` from vendor URL, requires `showSaveFilePicker` (File
   System Access API), and writes the `.uf2` blob to the user-selected path
   (the keyboard's mass-storage drive). It then waits 3 s, checks HID presence
   and shows success or failure messages, reloads after 1 s.
7. No HID `0x80`–`0x83` firmware transfer is used for Rainy 75 RT; those
   opcodes belong to the wireless Rainy 98 `updatePage` flow
   (`[0x81,0,lenCheck4LE,0x06]`, 62-byte `0x80` data chunks, 56-byte `0x82`
   address chunks, `0x83,0` finish; not applicable to RT).

**Confidence:** **Confirmed** live on Linux x86_64 (upgraded physical Rainy 75 RT
`v0.0.43 -> v0.0.47` on 2027-01-02):

- `0xFC` (`BE FC 05 00 ED`, 1025-byte Report-ID-0 write) emits no HID ack and
  re-enumerates USB after ~1.5 s as **`34B7:1001`** (`Manufacturer: Wob`,
  `Product: FIBO_75`, `SerialNumber: 48504D6963726F2053656D6920534800` =
  `"HPMicro Semi SH\0"`).
- Block device: 32.1 MiB removable USB `vfat` volume labeled **`RainyDLD`**
  (not `DLD` as claimed in vendor i18n text), `MODEL=UF2 Bootloader`.
- `INFO_UF2.TXT` verbatim:
  `TinyUF2 Bootloader 0.9.0` / `Model: FIBO_75` / `Board-ID: FIBO_75` /
  `Date: Aug 19 2024`. (`CURRENT.UF2` is 1,835,008 zero bytes, read-protected.)
- Official `0.0.47.uf2` (153,088 B, 299 blocks, SHA-256
  `a11ac0d62e105702ccea5704461754636a2a86569e3883d4f5b8b41ea5a783a5`):
  - UF2 family ID `0x0B4D5075` (shared by `0x352F`, `0x3530`, `0x3531`; Zen 65 RT
    uses `0x0B4D5465`), app flash range `0x80040000..0x80052B00` (strictly below
    `0x80070000` config/calibration).
  - Embeds USB VID:PID `0x36B0:0x352F` and UTF-16LE product string
    `"Rainy 75 RT "` (Standard) vs `"Rainy-75 RT "` (NetBar `0.0.53-netbar.uf2`).
- **Why vendor `wobwxe.com` fails on Linux/macOS**: vendor JS calls
  `a = await i.createWritable(); await a.write(e)` **without** `await a.close()`,
  leaving Chromium's `.crswap` file uncommitted, and Linux does not always
  auto-mount `RainyDLD`.
- **Linux auto-reboot `EIO` behavior**: on receiving the final UF2 block (#298),
  TinyUF2 immediately reboots USB (`~1.61 s` to `36B0:352F`), causing the final
  `write()`/`fsync()` call to return `EIO` (`errno 5`); post-reboot `0x04` readback
  confirmed `v0.0.47` (`packed 47`, `updateAvailable: false`) with **zero loss**
  across all calibration bounds, switches, lighting, keymaps, and both profiles
  (`Mac` and `Windows`).

## Device serial number

- UI: System & Firmware panel shows both USB descriptor serial (`20240728`) and
  MCU hardware serial (`0x1D`).
- Command: `getSerialNumber` sends `[BE 1D 05 00 ED]`, timeout 100 ms.
- **Confirmed** live response on `v0.0.43` (0.36 ms): 21-byte frame
  `BE 1D 15 00 <16 raw bytes> ED` (no CRC, zero-padded to 1024). Bytes `[4..20]`
  hex-encode to a 32-character lowercase string
  (`d949d444568af4c40b6d603c9cfc7a7d`). USB descriptor `iSerial` and Linux
  `HID_UNIQ` remain `20240728`.

## Other Settings availability for RT

`otherSettingOpenStatus` for RT:

```text
keysBodyImportOpenStatus: false
sleepTimeOpenStatus: false
exportConfigContent: { keysReplace: true, advancedKeys: true, property: true, keysLight: true }
```

So the RT “其他设置” page contains:

- 重置键盘 (Reset Keyboard) → 恢复出厂设置 (`0xEF`) with warning description.
- 导入配置 (Import Settings) — see [profiles-and-config-io.md](profiles-and-config-io.md).
- 导出配置 (Export Settings) — see above doc.
- 固件信息 (Firmware Information) — current version and 更新 button.

Hidden for RT:

- **休眠设置** (shallow/deep sleep window times) — `sleepTimeOpenStatus=false`;
  uses `sleepTimeChange` method for models that support it. RT's only sleep
  setting is light sleep timeout in Lighting (F-RGB-13).
- **轴体导入** (custom switch body import) — `keysBodyImportOpenStatus=false`;
  method `sendKeyBodyData` exists only on custom-switch devices.
- **Advanced switches** on Performance page (`isHaveAdvancedSwitch=false`):
  - 超光速模式 (FTL Mode) — sends `lightSpeedModeChange`; disabled if
    firmware < 26; disables lighting (提示内容107).
  - 防断触模式 (anti-disconnect / prevent mis-touch) — sends
    `preventDisconnectChange`.
  - 上电自校准 (Auto-Calibration on Power-Up) — sends
    `automaticCalibrationChange`.
    None of these methods exist in RT's method table.
- **settingSwitch** (swapKey/noConflict/WinLock) and Win/Mac mode + USB report
  rate toggles — belong to `otherSetting1` used by `deviceType 1` devices
  (standard Rainy 75), not RT.

## Notices/error states

- RT `getDeviceStatus` always returns true, so “设备休眠或信息错误” is not
  reachable through the RT path.
- `getDeviceData` destructures `isInSleep` and `handshakeStartFailure`; RT
  method does not return them, so “仅USB接收器连接，设备休眠或未开启” and “设备
  初始化失败，请重新插拔设备后再试” are also not produced for RT.
- Firmware update reminder toast is shown when `version < latestFirmwareNumber`.

## Limitations / unknowns

- Reset/factory behaviour (`0xEE`/`0xEF`) was not executed (safety gate
  pending separate explicit consent). Whether `0xEF` clears profile names,
  calibration, and all flash regions beyond settings is firmware-defined and
  not verified. (`0xFF` reboot and `0xFC` DFU + `v0.0.43 -> v0.0.47` upgrade
  are Confirmed on Linux with 0 diffs across saved flash regions.)
- Exact `0x74` NetBar response payload on a NetBar unit is not observed (our
  retail unit returns silence as expected for Standard edition).
- Active `0xFC` DFU flashing has been hardware-verified on Linux x86_64 only;
  Windows and macOS DFU behavior remains unverified and disabled in builds.
