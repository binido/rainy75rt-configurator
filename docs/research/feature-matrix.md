# Feature Matrix — Rainy 75 RT

Research status: `Confirmed`, `Documented`, `Inferred`, or `Unknown` (see
[README.md](README.md)). Protocol status uses the same labels where a
protocol is involved, `Not applicable` for pure UI/static features, or
`Documented (absent)` for features confirmed not to exist for this model.

Implementation and test columns reflect the verified state after Phase 7
(non-destructive scope) on Linux: HID transport (with graceful close settle and
telemetry burst drain eliminating Linux USB disconnects), protocol codec,
confirmed `0x03` writes with readback verification, `0x02` Save, `0x1D` MCU
serial query, `0x74` firmware edition query, `0xC0` profile switching with
unsaved-changes guard, profile rename and 3/4 toggles, selective schema v2 JSON
export and firmware-checked import with auto pre-import backup, Main/Fn keymap
editing, global + per-key RGB editing, full 8-region Hall-effect performance
editing with clean-room presets, SOCD/Combo/DKS editing, live ~25 Hz Key Tester
streaming (1001-byte + 979-byte decoder), fixed 4-switch body editing,
auto-calibration toggle, confirmed manual per-key Hall-effect calibration
(`0xFE` ~83 Hz 979-byte stream, per-key resting lock, `top_value`/`bot_value`
readback-verified write/save, one-click Undo), ADC calibration bounds
inspector, offline calibration guide, confirmed guarded keyboard reboot (`0xFF`), confirmed Linux guarded DFU
firmware update (`0xFC` + `RainyDLD` TinyUF2 0.9.0 + local `.uf2` SHA-256
validator + full schema v3 pre-flash backup), and redesigned desktop UI
(sidebar shell, drag-select 81-key canvas, System/Light/Dark theme switcher,
URL tab sync, Key Tester & calibration Save/Reboot guards, Release Notes and
Help/udev drawers). Destructive reset commands (`0xEE` profile reset, `0xEF`
factory recovery) remain intentionally gated until separately authorized.

| Feature ID | Feature                                                    | Research status | Protocol status     | Implementation status                    | Test status                    |
| ---------- | ---------------------------------------------------------- | --------------- | ------------------- | ---------------------------------------- | ------------------------------ |
| F-CONN-01  | Device discovery & HID filtering                           | Documented      | Confirmed           | Implemented (native HID)                 | Tested (Linux hardware)        |
| F-CONN-02  | HID open & report parameters (ID 0, size 1024)             | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-CONN-03  | Device status check & sleep/error notice                   | Documented      | Not applicable      | Not applicable                           | Not applicable                 |
| F-CONN-04  | Heartbeat keepalive & telemetry trigger                    | Confirmed       | Confirmed           | Implemented (1 Hz keepalive stream)      | Tested (mock + Linux hardware) |
| F-CONN-05  | Disconnect / reconnect handling                            | Documented      | Confirmed           | Implemented (disconnect detection)       | Tested (mock)                  |
| F-CONN-06  | Command queue, timeout, retry                              | Documented      | Confirmed           | Implemented (serialized + demux)         | Tested (mock)                  |
| F-CONN-07  | Exit device / close HID                                    | Documented      | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-DEV-01   | Device identity display (product name, serial)             | Confirmed       | Confirmed           | Implemented (USB + `0x1D` MCU serial)    | Tested (mock + Linux hardware) |
| F-DEV-02   | Firmware version read & update hint                        | Confirmed       | Confirmed           | Implemented (version + `0x74` guide)     | Tested (mock + Linux hardware) |
| F-DEV-03   | Per-model capability gating                                | Documented      | Not applicable      | Implemented (RT-only scope)              | Not applicable                 |
| F-DEV-04   | Driver version & changelog drawer                          | Confirmed       | Not applicable      | Implemented (Release Notes drawer)       | Verified (browser + build)     |
| F-DEV-05   | Browser compatibility prompt                               | Documented      | Not applicable      | Implemented (desktop runtime guard)      | Not tested                     |
| F-KEY-01   | Main layer key remap                                       | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-KEY-02   | Fn layer key remap                                         | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-KEY-03   | Layer selector UI                                          | Documented      | Not applicable      | Implemented                              | Verified (svelte-check/build)  |
| F-KEY-04   | Fixed Fn keys restriction                                  | Confirmed       | Confirmed           | Implemented (enforced in core + UI)      | Tested (mock + Linux hardware) |
| F-KEY-05   | Clear key mapping via right-click                          | Documented      | Confirmed           | Implemented (UI right-click + CLI)       | Tested (mock)                  |
| F-KEY-06   | Basic keyboard keycodes & modifiers                        | Documented      | Confirmed           | Implemented (catalog + write/decode)     | Tested (mock + Linux hardware) |
| F-KEY-07   | Extended keycodes (F13–F24, mouse buttons)                 | Documented      | Documented          | Implemented (catalog + write/decode)     | Tested (mock)                  |
| F-KEY-08   | Media/system/launcher keycodes                             | Documented      | Documented          | Implemented (catalog + write/decode)     | Tested (mock)                  |
| F-KEY-09   | Special keyboard function keycodes                         | Documented      | Confirmed           | Implemented (catalog + write/decode)     | Tested (mock + Linux hardware) |
| F-KEY-10   | RT “Other” keycodes (BootLoader/Reboot/DisableEx/EnableEx) | Documented      | Documented          | Implemented (catalog + write/decode)     | Tested (mock)                  |
| F-KEY-11   | Macro keycodes M1–M10                                      | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-KEY-12   | Long-press / mapping-combo key features                    | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-KEY-13   | RAM write + explicit Save                                  | Confirmed       | Confirmed           | Implemented (`0x03` + `0x02`)            | Tested (mock + Linux hardware) |
| F-KEY-14   | Fast key selection sets                                    | Documented      | Not applicable      | Implemented (All/WASD/Num/Alpha/Inv)     | Tested (Vitest)                |
| F-KEY-15   | Keymap startup readback                                    | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-ADV-01   | Advanced keys tab / mode selector                          | Documented      | Not applicable      | Implemented (SOCD / Combo / DKS)         | Verified (svelte-check/build)  |
| F-SOCD-01  | SOCD per-key override layer                                | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-SOCD-02  | SOCD quick setup A-D / W-S                                 | Confirmed       | Confirmed           | Implemented (A-D & W-S opposing)         | Tested (mock + Linux hardware) |
| F-SOCD-03  | SOCD priority modes                                        | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-SOCD-04  | SOCD info/warnings                                         | Documented      | Not applicable      | Implemented (UI notice banner)           | Verified (svelte-check/build)  |
| F-ADV-02   | Combo / group key (up to 4 keys, cover flag)               | Confirmed       | Confirmed           | Implemented (core, CLI, IPC, UI)         | Tested (mock + Linux hardware) |
| F-ADV-03   | DKS (4 actions, trigger bands, travels, timings, cover)    | Confirmed       | Confirmed           | Implemented (core, CLI, IPC, UI)         | Tested (mock + Linux hardware) |
| F-ADV-04   | Advanced key slot storage layout (48-byte slots)           | Confirmed       | Confirmed           | Implemented (codec + read/write)         | Tested (mock + Linux hardware) |
| F-ADV-05   | Priority change firmware gate                              | Documented      | Not applicable      | Not applicable (absent on RT)            | Not applicable                 |
| F-ADV-06   | Game key presets                                           | Documented      | Confirmed           | Implemented (4 clean-room presets)       | Tested (mock)                  |
| F-ADV-07   | Multi-key selection & editing                              | Documented      | Not applicable      | Implemented (drag marquee + presets)     | Tested (Vitest)                |
| F-HE-01    | Per-key key mode (Normal/RT/RT-Pro)                        | Confirmed       | Confirmed           | Implemented (mode-only + full write)     | Tested (mock + Linux hardware) |
| F-HE-02    | Normal actuation point                                     | Confirmed       | Confirmed           | Implemented (0.10–3.30 mm)               | Tested (mock + Linux hardware) |
| F-HE-03    | Normal release point                                       | Confirmed       | Confirmed           | Implemented (0.10–3.30 mm)               | Tested (mock + Linux hardware) |
| F-HE-04    | Normal ordering & equal toggle                             | Documented      | Confirmed           | Implemented (core + UI auto <0.15mm)     | Tested (mock)                  |
| F-HE-05    | RT trigger sensitivity                                     | Confirmed       | Confirmed           | Implemented (0.01–1.00 mm)               | Tested (mock + Linux hardware) |
| F-HE-06    | RT release sensitivity                                     | Confirmed       | Confirmed           | Implemented (0.01–1.00 mm)               | Tested (mock + Linux hardware) |
| F-HE-07    | RT top dead zone                                           | Confirmed       | Confirmed           | Implemented (0.00–1.00 mm)               | Tested (mock + Linux hardware) |
| F-HE-08    | RT bottom dead zone                                        | Confirmed       | Confirmed           | Implemented (0.00–1.00 mm)               | Tested (mock + Linux hardware) |
| F-HE-09    | RT <0.1 mm allowance & fine-step toggles                   | Documented      | Not applicable      | Implemented (0.005/0.010 mm + <0.1)      | Verified (svelte-check/build)  |
| F-HE-10    | RT linked sensitivity slider                               | Documented      | Not applicable      | Implemented (linked/split toggle)        | Verified (svelte-check/build)  |
| F-HE-11    | RT-Pro initial trigger distance                            | Confirmed       | Confirmed           | Implemented (0.10–3.30 mm)               | Tested (mock + Linux hardware) |
| F-HE-12    | Low-threshold warning                                      | Documented      | Not applicable      | Implemented (UI banner + CLI warn)       | Verified (svelte-check/build)  |
| F-HE-13    | Performance write/readback verification                    | Confirmed       | Confirmed           | Implemented (mandatory 8-region)         | Tested (mock + Linux hardware) |
| F-HE-14    | Per-key performance overlays                               | Documented      | Not applicable      | Implemented (N/RT/PRO canvas badges)     | Verified (svelte-check/build)  |
| F-HE-15    | Multi-key performance editing                              | Documented      | Not applicable      | Implemented (multi-select + presets)     | Tested (mock + Linux hardware) |
| F-SW-01    | Fixed switch body per-key selection                        | Confirmed       | Confirmed           | Implemented (4 fixed switches, 162 B)    | Tested (mock + Linux hardware) |
| F-SW-02    | Max 4 switch types limit                                   | Documented      | Confirmed           | Implemented (enforced in core)           | Tested (mock)                  |
| F-SW-03    | Switch replacement warnings                                | Documented      | Not applicable      | Implemented (UI confirmation + CLI)      | Verified (svelte-check/build)  |
| F-SW-04    | Custom switch profiles & body import                       | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-CAL-01   | Manual per-key calibration                                 | Confirmed       | Confirmed           | Implemented (`0xFE` + UI + CLI)          | Tested (mock + Linux hardware) |
| F-CAL-02   | Calibration top/bottom values storage                      | Confirmed       | Confirmed           | Implemented (read/write + verify)        | Tested (mock + Linux hardware) |
| F-CAL-03   | Calibration direction/threshold algorithm                  | Confirmed       | Confirmed           | Implemented (per-key resting lock)       | Tested (mock + Linux hardware) |
| F-CAL-04   | Calibration save flow                                      | Confirmed       | Confirmed           | Implemented (`0x03` + verify + undo)     | Tested (mock + Linux hardware) |
| F-CAL-05   | Auto-calibration toggle                                    | Confirmed       | Confirmed           | Implemented (`0x80080B89` + opt save)    | Tested (mock + Linux hardware) |
| F-CAL-06   | Calibration UI workflow & tips                             | Confirmed       | Not applicable      | Implemented (live grid, progress, undo)  | Verified (svelte-check/build)  |
| F-CAL-07   | Offline calibration mode                                   | Documented      | Documented          | Documented in-app guide (`C`/`F+N+S`)    | Verified (svelte-check/build)  |
| F-CAL-08   | Calibration raw display                                    | Confirmed       | Confirmed           | Implemented (81-key ADC & span table)    | Tested (Linux hardware)        |
| F-DIAG-01  | Key tester mode                                            | Confirmed       | Confirmed           | Implemented (live ~25 Hz Tauri + CLI)    | Tested (mock + Linux hardware) |
| F-DIAG-02  | Live key travel depth display                              | Confirmed       | Confirmed           | Implemented (bar, mm, %, raw >> 4)       | Tested (mock + Linux hardware) |
| F-DIAG-03  | Raw ADC telemetry stream (0xFD 1001)                       | Confirmed       | Confirmed           | Implemented (continuous stream)          | Tested (mock + Linux hardware) |
| F-DIAG-04  | Averaged telemetry frames (0xFD 979)                       | Confirmed       | Confirmed           | Implemented (6-sample average decode)    | Tested (mock + Linux hardware) |
| F-DIAG-05  | Selected-key height event                                  | Documented      | Not applicable      | Implemented (selected key readout)       | Verified (svelte-check/build)  |
| F-RGB-01   | Master lighting switch                                     | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-02   | Brightness (V)                                             | Confirmed       | Confirmed           | Implemented (0–40 bounds)                | Tested (mock + Linux hardware) |
| F-RGB-03   | Dynamic effect selection                                   | Confirmed       | Confirmed           | Implemented (20 RT presets)              | Tested (mock + Linux hardware) |
| F-RGB-04   | Effect hue (H)                                             | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-05   | Effect saturation (S)                                      | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-06   | Effect speed                                               | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-07   | Tactile / haptic light                                     | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-08   | Per-key lighting mode                                      | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-09   | Per-key RGB color editor                                   | Confirmed       | Confirmed           | Implemented (81->85 + Space 5-LED)       | Tested (mock + Linux hardware) |
| F-RGB-10   | Caps Lock indicator lighting                               | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-11   | Fn layer lighting indicator                                | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-12   | Win Lock indicator lighting                                | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-RGB-13   | Light sleep timeout                                        | Confirmed       | Confirmed           | Implemented (10 allowed options)         | Tested (mock + Linux hardware) |
| F-RGB-14   | Brightness >10 warning                                     | Documented      | Not applicable      | Implemented (UI confirmation + CLI)      | Verified (svelte-check/build)  |
| F-RGB-15   | Reverse lighting direction                                 | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-RGB-16   | Color-type toggle                                          | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-RGB-17   | LOGO / border / matrix lighting                            | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-RGB-18   | Lighting write/readback                                    | Confirmed       | Confirmed           | Implemented (mandatory readback)         | Tested (mock + Linux hardware) |
| F-RGB-19   | Lighting tab navigation                                    | Documented      | Not applicable      | Implemented                              | Verified (svelte-check/build)  |
| F-PRF-01   | Four onboard profiles UI                                   | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-PRF-02   | Active profile readback                                    | Confirmed       | Confirmed           | Implemented                              | Tested (mock + Linux hardware) |
| F-PRF-03   | Profile 3/4 enable switches                                | Confirmed       | Confirmed           | Implemented (active-profile guard)       | Tested (mock + Linux hardware) |
| F-PRF-04   | Profile name editing                                       | Confirmed       | Confirmed           | Implemented (UTF-8, max 10 chars)        | Tested (mock + Linux hardware) |
| F-PRF-05   | Profile switch & notification                              | Confirmed       | Confirmed           | Implemented (`0xC0` + auto reload)       | Tested (mock + Linux hardware) |
| F-PRF-06   | Unsaved-change confirmation                                | Documented      | Not applicable      | Implemented (save/discard prompt)        | Verified (svelte-check/build)  |
| F-IO-01    | Config export                                              | Confirmed       | Confirmed           | Implemented (selective schema v2)        | Tested (mock + Linux hardware) |
| F-IO-02    | Config import                                              | Confirmed       | Confirmed           | Implemented (selective + pre-backup)     | Tested (mock + Linux hardware) |
| F-IO-03    | Export encryption & validation                             | Documented      | Documented          | Implemented (open JSON; PID + FW chk)    | Tested (mock)                  |
| F-SYS-01   | Save to flash                                              | Confirmed       | Confirmed           | Implemented (single TX + liveness)       | Tested (mock + idempotent HW)  |
| F-SYS-02   | Reboot keyboard                                            | Confirmed       | Confirmed           | Implemented (guarded `0xFF` reboot)      | Tested (mock + Linux hardware) |
| F-SYS-03   | Reset current profile                                      | Documented      | Documented          | Gated (awaiting `0xEE` consent)          | Not tested                     |
| F-SYS-04   | Factory recovery                                           | Documented      | Documented          | Gated (awaiting `0xEF` consent)          | Not tested                     |
| F-SYS-05   | Enter DFU / firmware update launcher                       | Confirmed       | Confirmed           | Implemented (Linux DFU; Win/macOS guide) | Tested (mock + Linux hardware) |
| F-SYS-06   | Wired UF2 firmware download workflow                       | Confirmed       | Confirmed           | Implemented (local .uf2 + SHA-256 + DFU) | Tested (mock + Linux hardware) |
| F-SYS-07   | Firmware update status query / NetBar detection            | Confirmed       | Confirmed           | Implemented (`0x74` Standard/NetBar)     | Tested (mock + Linux hardware) |
| F-SYS-08   | Serial number query                                        | Confirmed       | Confirmed           | Implemented (`0x1D` 16-byte serial)      | Tested (mock + Linux hardware) |
| F-SYS-09   | Sleep configuration in Other Settings                      | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-SYS-10   | FTL / anti-disconnect / power-up auto-calibration switches | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-SYS-11   | Sleep / init error notices                                 | Documented      | Not applicable      | Not applicable (unreachable on RT)       | Not applicable                 |
| F-SYS-12   | Key body import in Other Settings                          | Documented      | Documented (absent) | Not applicable (absent on RT)            | Not applicable                 |
| F-APP-01   | Language selection                                         | Documented      | Not applicable      | Implemented (en/ru)                      | Tested (Vitest)                |
| F-APP-02   | Theme selection                                            | Documented      | Not applicable      | Implemented (System/Light/Dark)          | Tested (Vitest + browser)      |
| F-APP-03   | Update log drawer                                          | Confirmed       | Not applicable      | Implemented (Release Notes drawer)       | Verified (browser + build)     |
| F-APP-04   | Help/contact/ICP drawer                                    | Confirmed       | Not applicable      | Implemented (Help, udev, offline cal)    | Verified (browser + build)     |
| F-APP-05   | Save/calibration/test guard notices                        | Documented      | Not applicable      | Implemented (tester/calib/save guard)    | Verified (svelte-check/build)  |

## Known research/protocol gaps (must be closed before or during implementation)

1. **Write acknowledgement frame (Resolved in Phase 3)** — confirmed on
   physical hardware (`v0.0.43`): `0x03` writes return the 5-byte ack
   `BE 03 05 00 ED` (no CRC, padded to 1024), and `0x02` Save emits no HID
   reply (single TX + settle + liveness readback).
2. **Persistence semantics (Partially open)** — `0x03` RAM updates take effect
   immediately and read back via `0x04`, and idempotent `0x02` Save succeeded
   with 0 diffs, but cold power-cycle persistence of a mutated save (and
   whether auto-calibration/import require explicit Save) has not been
   physically power-cycled yet.
3. **Profile banking (Resolved in Phases 4–5)** — confirmed via live `0xC0`
   switching (`BE C0 06 00 cfg ED`, ~219 ms echo, no USB disconnect):
   `0x8008xxxx` regions are per-profile banked in firmware while `0x8007xxxx`
   (`top_value`, `bot_value`, `key_body`, `firmwareVersion`, `currentConfig`,
   `key_configName`) remain device-global. Only `currentConfig` reserved bytes
   1–3/5–7/9–11 (all zero on live unit) remain unidentified.
4. **Calibration stream (Resolved in Phase 7)** — confirmed live on `v0.0.43`:
   `0xFE 01` streams autonomous ~83.3 Hz (~12 ms) 979-byte `0xFD` (`BE FD D3 03`)
   averaged frames (6 × 81 raw ADC samples, exact CRC-16/MODBUS LE); `0xFE 00`
   halts immediately with 0 stray frames and 0 USB disconnects; sending `0x00`
   while `0xFE 01` is active suppresses the 979-byte stream, so Key Tester and
   manual calibration are strictly mutually exclusive. `top_value`/`bot_value`
   162-byte `0x03` writes return `BE 03 05 00 ED` and verify bit-for-bit.
5. **DKS trigger-band semantics** — exact firmware meaning of trigger modes
   0/1/2 per band and timing units (`×8` stored values likely 1/8 ms or 1/8 s).
6. **`0x74` NetBar status payload (Resolved for Standard)** — confirmed on
   retail `v0.0.43`: `BE 74 05 00 ED` receives no reply within 200–500 ms
   (`Standard` edition -> `0.0.47.uf2`). NetBar unit response bytes remain
   unobserved without NetBar hardware.
7. **`0x1D` serial response (Resolved in Phase 7)** — confirmed live on
   `v0.0.43` (0.36 ms): 21-byte frame `BE 1D 15 00 <16 bytes> ED` (no CRC,
   padded to 1024), decoding to 32-char lowercase hex MCU serial.
8. **`key_Rgb_public[2]`** — live `1`, purpose unknown (preserved in core model
   as `unknown_public_byte_2`).
9. **`lightListType` other devices / full effect catalogs** — irrelevant for
   RT beyond the 20-preset list used here.
10. **Polling rate** — fixed or 8 kHz via high-speed endpoint; no setting
    found. Measure actual report rate if needed.
11. **Variant identity** — `0x3530` vs `0x3531` commercial names and whether
    their methods/behaviour differ beyond firmware path/latest firmware.
12. **Import/export encryption compatibility** — vendor passphrase is
    redacted; only format/validation are documented.
13. **WOBHub 2.0.16 root app** — landing/demo/cloud inspected only; not a
    Rainy 75 RT target.
14. **Long-press/combination key mapping feature (`featureOpenList`)** — no UI
    rendered in 0.2.2; confirm whether upstream plans or older drivers exposed
    it for RT.
15. **Linux `hidraw` post-close USB re-enumeration (Resolved in Phase 6/7)** —
    root cause confirmed on firmware `v0.0.43` (closing `hidraw` within `<50 ms`
    of I/O or while a 50-frame `0xFD` burst is active cancels EP2 IN URB and
    triggers a firmware USB reset). Fixed via `80 ms` close settle + `120 ms`
    idle telemetry drain in `Rainy75RtClient::disconnect` (0 disconnects across
    back-to-back CLI runs and full hardware suite); re-verify on firmware
    `v0.0.47` and Windows/macOS in Phase 8.
