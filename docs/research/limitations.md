# Limitations and Constraints

## Hardware access limits (controlled safety policy)

Initial Phase 0–2 research ran under a strictly read-only rule. During Phase 3
(with explicit user approval and full 24-region baseline backup), controlled
reversible `0x03` RAM writes and an idempotent `0x02` Save were verified on
the physical Rainy 75 RT (`v0.0.43`).

- **Confirmed on physical hardware**: heartbeat `0x00`, read `0x04` (25
  addresses), write `0x03` (ack `BE 03 05 00 ED`, verified across keymap,
  lighting, Hall-effect, SOCD, Combo/DKS, `key_body`, `auto_calib_enable`,
  `top_value`/`bot_value`, `key_configName`, and `configSwitch3`), idempotent
  save `0x02` (confirmed to emit no HID ack on `v0.0.43`), MCU serial query
  `0x1D` (`BE 1D 15 00 <16B> ED`, 0.36 ms), firmware edition query `0x74`
  (silent on Standard retail firmware -> `0.0.47.uf2`), profile switch `0xC0`
  (echoes `BE C0 06 00 cfg ED` after ~219 ms with no USB disconnect), manual
  calibration stream `0xFE` (`0xFE 01` autonomous ~83.3 Hz 979-byte `0xFD`
  stream, `0xFE 00` immediate stop with 0 stray frames), guarded keyboard
  reboot `0xFF` (no ack, USB drop ~236 ms, re-enumeration ~2.2–2.3 s, 0 diffs
  on saved flash), and wired DFU bootloader entry `0xFC` (`34B7:1001`
  `Wob FIBO_75`, TinyUF2 0.9.0, `RainyDLD` volume, live `v0.0.43 -> v0.0.47`
  upgrade on Linux with 0 diffs across profiles and calibration).
- **Not sent** (so behaviour remains Documented, not Confirmed): reset profile
  `0xEE`, factory recovery `0xEF`, and all wireless firmware-download opcodes
  (`0x80`–`0x83`).
- Consequences:
  - Cold power-cycle persistence of a mutated `0x02` save (vs. unsaved RAM),
    destructive reset (`0xEE`/`0xEF`) effects, and Windows/macOS DFU flashing
    remain untested on physical hardware.
  - `currentConfig` bytes 1–3, 5–7, and 9–11 remain unidentified (always zero
    on live unit), although `0x8008xxxx` per-profile banking vs. `0x8007xxxx`
    global storage is now Confirmed.
  - `0x3530` and `0x3531` product identities and descriptors were not probed;
    only their config/firmware metadata in the bundle is known.
  - No physical key presses were used to test RT actuation/deadzone
    behaviour; only sensor baseline and firmware-configured parameters were
    read. Telemetry heights were near 0 µm at rest, as expected.

## Unexplored / unavailable features

- **WOBHub 2.0.16 (root site)**: only landing/connect, help toast, demo
  devices, configuration/cloud preview, language dropdown, and theme/wallpaper
  dialog were inspected. Its device communication code is not present in the
  downloaded chunks (likely loaded lazily per device page / desktop client);
  WOBHub does not target Rainy 75 RT anyway.
- **Legacy configurator UI while connected**: WebHID device authorization was
  deliberately not granted to the Orca browser, so the connected UI pages
  (key mapping, lighting, performance, calibration, other settings, dialogs)
  were reconstructed from static analysis of the live bundles rather than
  clicked through live. The connect page, language selector and notices were
  observed live.
- **Settings button on WOBHub**: clicking it did not open a visible dialog in
  the Orca browser session; its content is not documented beyond strings found
  in bundles (version, copyright, OPPO Sans font notice).
- **Rainy 75 RT NetBar variant**: confirmed Standard edition on our unit via
  `0x74` (silent within 200–500 ms -> `0.0.47.uf2`); actual NetBar reply bytes
  remain unobserved without NetBar hardware.
- **Macros**: the legacy app contains macro UI (`MacroPage` / `MacroPageNew`)
  for other devices (e.g. standard Rainy 75, Rainy 98), but Rainy 75 RT hides
  the Macro navigation item and has no macro protocol methods. Macro details
  for other devices were not researched.
- **Mac/Linux/Windows-specific browser behaviour**: the app requires Chromium
  WebHID (`navigator.hid`) and, for wired firmware download, the File System
  Access API (`showSaveFilePicker`) to save `.uf2` to the keyboard's mass
  storage disk. Firefox/Safari lack WebHID; the app shows an unsupported
  browser notice.
- **Config import/export**: the export format uses symmetric passphrase-based
  AES (vendor secret redacted). Without the vendor passphrase, third-party
  compatibility with existing exports cannot be tested; the container format
  (OpenSSL-style salted AES via CryptoJS) and JSON field structure are
  documented but importing vendor files would require the secret or user
  cooperation. Clean-room implementation should use its own format unless
  explicitly authorized.

## Firmware version gaps and gates

| Gate                                                                                                               | Observed in live code                                                         | Applies to our keyboard?                                  |
| ------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------- | --------------------------------------------------------- |
| Firmware read `0x800701E8` 4 bytes; display `v{major}.{minor}.{patch}`; `version = major<<16                       | minor<<8                                                                      | patch`; auto-update hint if `< latestFirmwareNumber` (47) | Yes; live v0.0.43 triggers hint |
| RT-Pro initial trigger distance introduced firmware 0.0.38 (changelog)                                             | UI shows RT-Pro because `RTProMode=1`; no version-gated disable in current UI | Supported on 0.0.43                                       |
| TianWang Gaming switch introduced firmware 0.0.33 (changelog); old i18n string “提示内容80” unused in current code | Fixed switch list includes it; no runtime gate observed in bundle             | Supported on 0.0.43                                       |
| Tactile light introduced firmware 0.0.43 (changelog); old string “提示内容93” unused in current code               | UI shows tactile switch because `specialLightSetting.tactileLight=true`       | Supported on 0.0.43                                       |
| Profile 3/4 disable introduced 0.0.42                                                                              | Live flags 0, disabled                                                        | Supported on 0.0.43                                       |
| SOCD priority change requires `firmware.version >= 24` (error “请先升级到最新固件”)                                | Only relevant to SOCD type 1 (Zen 65 RT); RT type 0 hides priority UI         | Not applicable to RT                                      |
| FTL mode requires `firmware.version >= 26`                                                                         | Only under `isHaveAdvancedSwitch` (false for RT)                              | Not applicable to RT                                      |
| Latest RT firmware file `0.0.47` / NetBar `0.0.53-netbar`; RT KR-variant path `0.0.52`                             | 0.0.43 is older than 0.0.47                                                   | Update path documented, not executed                      |

Other legacy i18n firmware-gate strings (`提示内容80`, `82`, `89`, `93`) are
present in translation data but not referenced by current UI code; they appear
to be historical or gated dynamically elsewhere. Feature gating in the current
build is primarily via device capability flags, not runtime version checks.

## OS / WebHID / Orca constraints

- **Linux hidraw**: `/dev/hidraw10` is mode `crw-rw---- root:plugdev`; the
  user is in `plugdev`. Raw access worked with `O_RDWR | O_NONBLOCK`, writing
  1024-byte reports without a report-ID prefix and reading 1024-byte reports.
- **Orca browser**: headless/remote browser has no grantable WebHID permission
  for the physical device; clicking “授权并连接设备” would open a browser device
  chooser and could expose write UI. It was intentionally not used. Browser
  commands used were tab create/switch/close, snapshot, click, eval,
  screenshot, console.
- **Orca CLI shim**: `/home/binido/.config/orca/linux-orca-cli-shim/orca`
  fails with `MODULE_NOT_FOUND`; all Orca CLI/browser/orchestration commands
  must use the Electron invocation documented in the task.
- **hidraw / hidapi write format**: for this unnumbered (Report ID 0) device,
  output writes via Linux `hidraw` and `hidapi` must prepend Report ID `0x00`
  (1025 bytes total); omitting `0x00` causes Linux `hidraw_send_report` to
  treat `0xBE` as the report number and was observed to trigger USB
  disconnect/re-enumeration. Input reads return 1024 bytes without a report-ID
  prefix.
- **Concurrent access**: the vendor interface accepts only one owner at a
  time; the browser and probe scripts cannot hold it simultaneously. Keep
  command queues serialized and wait for each response before sending the next
  report (the vendor transport enforces one in-flight command and retries up
  to 3 times on timeout/invalid response).

## Legal / licensing observations

- The legacy configurator has **no explicit license, copyright or terms-of-use
  statement** in its HTML/JS; the connect page only links to the Chinese ICP
  filing `赣ICP备2024040482号` (`https://beian.miit.gov.cn/`). Contact details
  (phone, email, QQ group) and website `www.woblab.cn` are shown in the help
  drawer as vendor contact info.
- WOBHub's bundle contains a copyright string `© {{year}} WOB 版权所有` and
  mentions OPPO Sans 4.0 font licensing; its cloud/community terms are separate
  from the legacy app.
- The vendor bundles are proprietary, minified web assets. This research
  therefore records only behavioural specifications, protocol facts, and our
  own captured device data, without copying vendor code, CSS, images, firmware
  `.uf2`/`.bin` files, or the export/import encryption passphrase into the
  repository.
- Firmware download URLs point to vendor-hosted `.uf2`/`.bin` files; none were
  downloaded or stored. A clean-room implementation should link to vendor URLs
  or avoid redistributing firmware binaries unless licensing permits.

## Out-of-scope / uncertain items

- Per-profile storage semantics (which settings are per-profile vs. global,
  and address bank offsets if any) are controlled inside firmware and not
  exposed in the protocol map; mark **Unknown**.
- Exact DKS trigger-mode band semantics (values 0/1/2 across 4 trigger zones)
  are only inferable from UI drawing logic; mark **Inferred/Unknown**.
- `key_Rgb_public[2]` (live value `1`) and `key_dynamic` mapping for other
  `lightListType` devices are unidentified; mark **Unknown**.
- `getSerialNumber` (`0x1D`) confirmed on hardware (0.36 ms): returns 21-byte
  `BE 1D 15 00 <16B> ED`, rendered as 32-char lowercase hex
  `d949d444568af4c40b6d603c9cfc7a7d` alongside USB iSerial `20240728`.
- HID interface 1 consumer-control report details beyond the descriptor were
  not exercised; normal keyboard typing/media behavior is out of scope.
