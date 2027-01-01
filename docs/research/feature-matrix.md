# Feature Matrix — Rainy 75 RT

Research status: `Confirmed`, `Documented`, `Inferred`, or `Unknown` (see
[README.md](README.md)). Protocol status uses the same labels where a
protocol is involved, `Not applicable` for pure UI/static features, or
`Documented (absent)` for features confirmed not to exist for this model.

Implementation and test columns reflect the verified state after Phase 1 and
Phase 2 (read-only HID transport, protocol foundation, diagnostic CLI, Tauri
IPC, and diagnostic frontend). Write, save, calibration, profile-switch, reset,
and firmware-update commands remain intentionally unimplemented until
explicitly authorized for hardware testing.

| Feature ID | Feature                                                    | Research status | Protocol status     | Implementation status                | Test status                    |
| ---------- | ---------------------------------------------------------- | --------------- | ------------------- | ------------------------------------ | ------------------------------ |
| F-CONN-01  | Device discovery & HID filtering                           | Documented      | Confirmed           | Implemented (native HID)             | Tested (Linux hardware)        |
| F-CONN-02  | HID open & report parameters (ID 0, size 1024)             | Confirmed       | Confirmed           | Implemented                          | Tested (mock + Linux hardware) |
| F-CONN-03  | Device status check & sleep/error notice                   | Documented      | Not applicable      | Not applicable                       | Not applicable                 |
| F-CONN-04  | Heartbeat keepalive & telemetry trigger                    | Confirmed       | Confirmed           | Partial (single-frame sample)        | Tested (mock + Linux hardware) |
| F-CONN-05  | Disconnect / reconnect handling                            | Documented      | Confirmed           | Implemented (disconnect detection)   | Tested (mock)                  |
| F-CONN-06  | Command queue, timeout, retry                              | Documented      | Confirmed           | Implemented (serialized + demux)     | Tested (mock)                  |
| F-CONN-07  | Exit device / close HID                                    | Documented      | Confirmed           | Implemented                          | Tested (mock + Linux hardware) |
| F-DEV-01   | Device identity display (product name, serial)             | Confirmed       | Documented          | Partial (USB identity; 0x1D pending) | Tested (Linux hardware)        |
| F-DEV-02   | Firmware version read & update hint                        | Confirmed       | Confirmed           | Implemented                          | Tested (mock + Linux hardware) |
| F-DEV-03   | Per-model capability gating                                | Documented      | Not applicable      | Implemented (RT-only scope)          | Not applicable                 |
| F-DEV-04   | Driver version & changelog drawer                          | Confirmed       | Not applicable      | Not started                          | Not tested                     |
| F-DEV-05   | Browser compatibility prompt                               | Documented      | Not applicable      | Implemented (desktop runtime guard)  | Not tested                     |
| F-KEY-01   | Main layer key remap                                       | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-KEY-02   | Fn layer key remap                                         | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-KEY-03   | Layer selector UI                                          | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-KEY-04   | Fixed Fn keys restriction                                  | Confirmed       | Documented          | Read-only metadata implemented       | Tested (mock)                  |
| F-KEY-05   | Clear key mapping via right-click                          | Documented      | Documented          | Not started                          | Not tested                     |
| F-KEY-06   | Basic keyboard keycodes & modifiers                        | Documented      | Documented          | Decode labels implemented            | Tested (mock + Linux hardware) |
| F-KEY-07   | Extended keycodes (F13–F24, mouse buttons)                 | Documented      | Documented          | Decode labels implemented            | Tested (mock)                  |
| F-KEY-08   | Media/system/launcher keycodes                             | Documented      | Documented          | Decode labels implemented            | Tested (mock)                  |
| F-KEY-09   | Special keyboard function keycodes                         | Documented      | Documented          | Decode labels implemented            | Tested (mock + Linux hardware) |
| F-KEY-10   | RT “Other” keycodes (BootLoader/Reboot/DisableEx/EnableEx) | Documented      | Documented          | Decode labels implemented            | Tested (mock)                  |
| F-KEY-11   | Macro keycodes M1–M10                                      | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-KEY-12   | Long-press / mapping-combo key features                    | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-KEY-13   | RAM write + explicit Save                                  | Documented      | Documented          | Not started                          | Not tested                     |
| F-KEY-14   | Fast key selection sets                                    | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-KEY-15   | Keymap startup readback                                    | Confirmed       | Confirmed           | Implemented                          | Tested (mock + Linux hardware) |
| F-ADV-01   | Advanced keys tab / mode selector                          | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-SOCD-01  | SOCD per-key override layer                                | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-SOCD-02  | SOCD quick setup A-D / W-S                                 | Documented      | Documented          | Not started                          | Not tested                     |
| F-SOCD-03  | SOCD priority modes                                        | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-SOCD-04  | SOCD info/warnings                                         | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-ADV-02   | Combo / group key (up to 4 keys, cover flag)               | Documented      | Documented          | Read-only mode flag implemented      | Tested (mock)                  |
| F-ADV-03   | DKS (4 actions, trigger bands, travels, timings, cover)    | Documented      | Documented          | Read-only mode flag implemented      | Tested (mock)                  |
| F-ADV-04   | Advanced key slot storage layout (48-byte slots)           | Confirmed       | Confirmed           | Constants documented/defined         | Not tested                     |
| F-ADV-05   | Priority change firmware gate                              | Documented      | Not applicable      | Not applicable (absent on RT)        | Not applicable                 |
| F-ADV-06   | Game key presets                                           | Documented      | Documented          | Not started                          | Not tested                     |
| F-ADV-07   | Multi-key selection & editing                              | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-HE-01    | Per-key key mode (Normal/RT/RT-Pro)                        | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-02    | Normal actuation point                                     | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-03    | Normal release point                                       | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-04    | Normal ordering & equal toggle                             | Documented      | Documented          | Not started                          | Not tested                     |
| F-HE-05    | RT trigger sensitivity                                     | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-06    | RT release sensitivity                                     | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-07    | RT top dead zone                                           | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-08    | RT bottom dead zone                                        | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-09    | RT <0.1 mm allowance & fine-step toggles                   | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-HE-10    | RT linked sensitivity slider                               | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-HE-11    | RT-Pro initial trigger distance                            | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-HE-12    | Low-threshold warning                                      | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-HE-13    | Performance write/readback verification                    | Documented      | Documented          | Not started                          | Not tested                     |
| F-HE-14    | Per-key performance overlays                               | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-HE-15    | Multi-key performance editing                              | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-SW-01    | Fixed switch body per-key selection                        | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-SW-02    | Max 4 switch types limit                                   | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-SW-03    | Switch replacement warnings                                | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-SW-04    | Custom switch profiles & body import                       | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-CAL-01   | Manual per-key calibration                                 | Documented      | Documented          | Not started                          | Not tested                     |
| F-CAL-02   | Calibration top/bottom values storage                      | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-CAL-03   | Calibration direction/threshold algorithm                  | Documented      | Documented          | Not started                          | Not tested                     |
| F-CAL-04   | Calibration save flow                                      | Documented      | Documented          | Not started                          | Not tested                     |
| F-CAL-05   | Auto-calibration toggle                                    | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-CAL-06   | Calibration UI workflow & tips                             | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-CAL-07   | Offline calibration mode                                   | Documented      | Documented          | Not started                          | Not tested                     |
| F-CAL-08   | Calibration raw display                                    | Confirmed       | Confirmed           | Read-only ADC bounds displayed       | Tested (Linux hardware)        |
| F-DIAG-01  | Key tester mode                                            | Confirmed       | Confirmed           | Partial (CLI `--telemetry`)          | Tested (mock + Linux hardware) |
| F-DIAG-02  | Live key travel depth display                              | Confirmed       | Confirmed           | Partial (CLI `--telemetry`)          | Tested (mock + Linux hardware) |
| F-DIAG-03  | Raw ADC telemetry stream (0xFD 1001)                       | Confirmed       | Confirmed           | Partial (single-frame decoder)       | Tested (mock + Linux hardware) |
| F-DIAG-04  | Averaged telemetry frames (0xFD 979)                       | Documented      | Documented          | Not started                          | Not tested                     |
| F-DIAG-05  | Selected-key height event                                  | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-RGB-01   | Master lighting switch                                     | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-02   | Brightness (V)                                             | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-03   | Dynamic effect selection                                   | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-04   | Effect hue (H)                                             | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-05   | Effect saturation (S)                                      | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-06   | Effect speed                                               | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-07   | Tactile / haptic light                                     | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-08   | Per-key lighting mode                                      | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-09   | Per-key RGB color editor                                   | Confirmed       | Confirmed           | Read-only implemented (81->85 map)   | Tested (mock + Linux hardware) |
| F-RGB-10   | Caps Lock indicator lighting                               | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-11   | Fn layer lighting indicator                                | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-12   | Win Lock indicator lighting                                | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-13   | Light sleep timeout                                        | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-RGB-14   | Brightness >10 warning                                     | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-RGB-15   | Reverse lighting direction                                 | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-RGB-16   | Color-type toggle                                          | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-RGB-17   | LOGO / border / matrix lighting                            | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-RGB-18   | Lighting write/readback                                    | Documented      | Documented          | Not started                          | Not tested                     |
| F-RGB-19   | Lighting tab navigation                                    | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-PRF-01   | Four onboard profiles UI                                   | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-PRF-02   | Active profile readback                                    | Confirmed       | Confirmed           | Implemented                          | Tested (mock + Linux hardware) |
| F-PRF-03   | Profile 3/4 enable switches                                | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-PRF-04   | Profile name editing                                       | Confirmed       | Confirmed           | Read-only implemented                | Tested (mock + Linux hardware) |
| F-PRF-05   | Profile switch & notification                              | Documented      | Documented          | Notify frame decode only             | Tested (mock)                  |
| F-PRF-06   | Unsaved-change confirmation                                | Documented      | Not applicable      | Not started                          | Not tested                     |
| F-IO-01    | Config export                                              | Documented      | Documented          | Not started                          | Not tested                     |
| F-IO-02    | Config import                                              | Documented      | Documented          | Not started                          | Not tested                     |
| F-IO-03    | Export encryption & validation                             | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-01   | Save to flash                                              | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-02   | Reboot keyboard                                            | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-03   | Reset current profile                                      | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-04   | Factory recovery                                           | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-05   | Enter DFU / firmware update launcher                       | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-06   | Wired UF2 firmware download workflow                       | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-07   | Firmware update status query / NetBar detection            | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-08   | Serial number query                                        | Documented      | Documented          | Not started                          | Not tested                     |
| F-SYS-09   | Sleep configuration in Other Settings                      | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-SYS-10   | FTL / anti-disconnect / power-up auto-calibration switches | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-SYS-11   | Sleep / init error notices                                 | Documented      | Not applicable      | Not applicable (unreachable on RT)   | Not applicable                 |
| F-SYS-12   | Key body import in Other Settings                          | Documented      | Documented (absent) | Not applicable (absent on RT)        | Not applicable                 |
| F-APP-01   | Language selection                                         | Documented      | Not applicable      | Implemented (en/ru)                  | Tested (Vitest)                |
| F-APP-02   | Theme selection                                            | Documented      | Not applicable      | Partial (system color scheme)        | Not tested                     |
| F-APP-03   | Update log drawer                                          | Confirmed       | Not applicable      | Not started                          | Not tested                     |
| F-APP-04   | Help/contact/ICP drawer                                    | Confirmed       | Not applicable      | Not started                          | Not tested                     |
| F-APP-05   | Save/calibration/test guard notices                        | Documented      | Not applicable      | Not started                          | Not tested                     |

## Known research/protocol gaps (must be closed before or during implementation)

1. **Write acknowledgement frame** — not observed (`0x03`/`0x02` not sent).
   The app only checks that a non-null response arrives; readData accepts
   response type `0x01` or `0x04`. Confirm whether writes return `0x01` or a
   short `0x04` frame with zero length once write permission is available.
2. **Persistence semantics** — which settings survive without explicit Save
   (`0x02`), whether auto-calibration toggle and import/calibration explicitly
   save (Documented yes), and RAM vs flash behaviour on power loss.
3. **Profile banking** — whether all address regions are per-profile banks
   selected by `currentConfig[0]`, or some are global; whether `currentConfig`
   bytes 1–3/5–7/9–11 have meaning.
4. **Calibration stream** — exact `0xFE` start/stop response/stream duration
   and whether 979-byte averaged frames are emitted outside calibration.
5. **DKS trigger-band semantics** — exact firmware meaning of trigger modes
   0/1/2 per band and timing units (`×8` stored values likely 1/8 ms or 1/8 s).
6. **`0x74` NetBar status payload** — response shape and how `isNetBar`
   routing selects 0.0.53-netbar vs 0.0.47.
7. **`0x1D` serial response** — exact response header and whether bytes 4..19
   are raw ASCII or binary hex-encoded; not sent on hardware.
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
15. **Linux `hidraw` post-close USB re-enumeration** — confirmed on firmware
    v0.0.43; re-verify on firmware v0.0.47 and on Windows/macOS.
