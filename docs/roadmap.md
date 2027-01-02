# Roadmap — Rainy 75 RT Configurator

Goal: achieve 100% functional parity with the official legacy WOB驱动 `0.2.2`
configurator for the WOBKEY Rainy 75 RT (`0x36B0:0x352F`) as an independent,
clean-room, cross-platform desktop application.

All Feature IDs reference [docs/research/feature-matrix.md](research/feature-matrix.md).
Confirmed-absent features on Rainy 75 RT (macros `F-KEY-11`, custom switch
bodies `F-SW-04`, SOCD priority `F-SOCD-03`, logo/border/matrix RGB `F-RGB-17`,
FTL/anti-disconnect/sleep settings `F-SYS-09`/`F-SYS-10`/`F-SYS-12`) are
explicitly excluded from parity targets so scope stays accurate to real
hardware.

---

## Phase 0 — Research & Documentation (Complete for Read-Only Scope)

**Priority:** P0 | **Dependencies:** None

### Tasks

- [x] Identify live configurator split (`WOBHub 2.0.16` vs legacy `WOB驱动 0.2.2` at `/legacy/index.html`) — `F-DEV-03`, `F-DEV-04`
- [x] Catalog all 115 feature IDs and confirm Rainy 75 RT capability gates — `docs/research/feature-inventory.md`, `docs/research/feature-matrix.md`
- [x] Reverse-engineer address-based HID protocol, CRC-16/MODBUS checksum, and 25-region memory map via REA — `docs/research/protocol/*`
- [x] Verify all 25 read regions, heartbeat `0x00`, `0xFD` telemetry stream, and Linux `hidraw` Report-ID-0 framing on physical hardware — `docs/research/testing/hardware-results.md`
- [x] Document architecture and phased roadmap — `docs/architecture.md`, `docs/roadmap.md`

### Technical Risks & Remaining Research Gaps

- Write acknowledgement frame (`0x01` vs `0x04`), profile banking internals,
  `0x1D` serial payload, `0x74` NetBar status, and `0xFE` calibration stream
  remain `Documented` (not sent under read-only policy) until Phase 3/6 consent.

### Exit Criteria

- Complete clean-room specs in `docs/research/` with confidence labels and
  zero copied vendor code, assets, or secrets.

---

## Phase 1 — Device Detection & HID Transport (Complete on Linux)

**Priority:** P0 | **Dependencies:** Phase 0

### Tasks

- [x] Implement Rainy 75 RT device enumeration (`0x36B0:0x352F`, `0xFF60:0x61`, interface 2) — `F-CONN-01`, `F-CONN-02`
- [x] Implement `HidTransport` trait + `HidapiTransport` (1025-byte Report-ID-0 writes, 1024-byte reads, timeouts) — `F-CONN-02`, `F-CONN-06`
- [x] Implement safe connect, clean close, and unexpected disconnect detection — `F-CONN-05`, `F-CONN-07`
- [x] Implement typed error hierarchy (`DeviceNotFound`, `PermissionDenied`, `DeviceDisconnected`, `Timeout`, `InvalidFrame`, `ChecksumMismatch`, ...) — `F-CONN-06`
- [x] Implement `MockTransport` and unit tests for transport/connection/disconnect errors

### Technical Risks

- Linux udev permissions (`/dev/hidraw*` `plugdev` group / udev rules) and
  macOS Input Monitoring permissions.
- Dynamic `/dev/hidrawN` re-numbering after USB suspend or reconnect.
- Observed post-close USB re-enumeration quirk on Linux with firmware v0.0.43.

### Hardware Verification

- Live `detect`, `check`, and `diagnose` CLI runs against physical Rainy 75 RT
  on Linux x86_64 verified.

### Exit Criteria

- Reliable detection, open, disconnect detection, and clean close on Linux
  plus full mock-transport unit coverage.

---

## Phase 2 — Protocol Foundation & Configuration Reading (Complete on Linux)

**Priority:** P0 | **Dependencies:** Phase 1

### Tasks

- [x] Implement CRC-16/IBM (Modbus, `0xA001`, `0xFFFF`, LE) with hardware-captured test vectors — `F-CONN-06`
- [x] Implement confirmed frame encoder (`0x04` read, `0x00` heartbeat) and decoder (`0x04` response, `0xFD` telemetry 1001, `0xC0` notify) — `F-CONN-04`, `F-DIAG-03`
- [x] Implement serialized `Rainy75RtClient` with per-command timeouts, retries, and unsolicited-frame demultiplexing — `F-CONN-06`
- [x] Implement typed readers for all 25 confirmed regions:
  - Firmware version & update-available detection — `F-DEV-01`, `F-DEV-02`
  - Profiles (`currentConfig`, `key_configName`, config 3/4 enables) — `F-PRF-01`, `F-PRF-02`, `F-PRF-03`, `F-PRF-04`
  - Keymaps (Main, Fn, SOCD override, bind modes) & keycode decoder — `F-KEY-01`, `F-KEY-02`, `F-KEY-04`, `F-KEY-15`, `F-SOCD-01`, `F-ADV-04`
  - Hall-effect performance (8 regions) — `F-HE-01`..`F-HE-03`, `F-HE-05`..`F-HE-08`, `F-HE-11`
  - Switch bodies (4 fixed types) & calibration readback — `F-SW-01`, `F-CAL-02`, `F-CAL-05`, `F-CAL-08`
  - Lighting (`key_dynamic`, `key_Rgb_public`, `key_Rgb`, `key_RgbMode`, `tactile_light`, 81-to-85 LED map) — `F-RGB-01`..`F-RGB-13`
- [x] Expose diagnostic CLI (`detect`, `info`, `check`, `read-config`, `diagnose`)
- [x] Expose minimal typed Tauri IPC commands (`detect_devices`, `connect_device`, `disconnect_device`, `get_connection_status`, `get_device_info`, `read_device_config`)
- [x] Build minimal working Svelte 5 frontend showing detection, connection status, device info, read-only configuration views, and localized errors (`en`/`ru`) — `F-APP-01`

### Technical Risks

- Interleaved `0xFD` telemetry frames corrupting read responses if not filtered
  by opcode + address + length (mitigated in `Rainy75RtClient`).
- Unidentified byte `key_Rgb_public[2]` (preserved verbatim so future writes do
  not clobber it).

### Hardware Verification

- Opt-in hardware integration test (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`) reading full
  configuration snapshot and validating every region's CRC and decoded values.
- Desktop release binary built and verified on Linux.

### Exit Criteria

- All automated unit tests, `pnpm check`, `pnpm lint`, `pnpm format:check`,
  `pnpm test`, `pnpm build:desktop`, CLI read-only checks, and opt-in hardware
  tests pass on Linux.

---

## Phase 3 — Safe Write Foundation & Basic Configuration (Complete on Linux)

**Priority:** P1 | **Dependencies:** Phase 2 + explicit user consent for controlled write testing

### Tasks

- [x] **Hardware verification gate (completed with user approval)**:
  - Took full 24-region baseline backup before sending any write.
  - Executed reversible 1-byte RAM write on `light_h` (`0x80080B79`, `144 -> 145 -> 144`): confirmed exact 5-byte ack `BE 03 05 00 ED` (no CRC) and immediate `0x04` readback.
  - Confirmed `0x02` Save (`BE 02 05 00 ED`) emits no HID ack frame on firmware `v0.0.43` (matching legacy `toSave()` ignoring the transport return value); verified idempotent save with 0 diffs across all 24 regions. (Cold power-cycle persistence test of a mutated save remains optional manual verification.)
- [x] Implement `0x03` write encoder with CRC-16/MODBUS, `BE 03 05 00 ED` ack decoding, mandatory readback verification, and single-shot `0x02` save with liveness check — `F-KEY-13`, `F-SYS-01`
- [x] Implement key remapping (Main & Fn layers, right-click clear, `FnFixedKeys` guard, 150-code Rainy 75 RT keycode catalog across Basic/Extended/System/Keyboard/RT-Other) — `F-KEY-01`..`F-KEY-10`, `F-KEY-14`
- [x] Implement RGB lighting controls (master toggle, brightness 0–40 with >10 confirmation warning, 20 dynamic presets, H/S/speed, tactile light, Caps/Fn/WinLock indicators, sleep timer, per-key static/dynamic RGB with 81->85 serpentine + 5-LED Spacebar mapping and readback verify) — `F-RGB-01`..`F-RGB-14`, `F-RGB-18`, `F-RGB-19`
- [x] Implement lossless open JSON (`schemaVersion: 1`) pre-write backup and selective restore in core, CLI, Tauri IPC, and UI — `F-IO-01`, `F-IO-02`

### Technical Risks & Observed Quirks

- USB power draw instability at brightness > 10 (mitigated with UI confirmation
  banner and CLI stderr warning — `F-RGB-14`).
- Immediately after a multi-region write burst (`restore_backup`), firmware
  `v0.0.43` may ignore the first `0x00` heartbeat; mitigated by adding retries
  to `Rainy75RtClient::sample_telemetry()`.
- Cold power-cycle persistence of a mutated `0x02` save has not been physically
  power-cycled yet.

### Hardware Verification

- Opt-in hardware test (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`) verified reversible RAM round-trips for global lighting, single-key Main remap + `FnFixedKeys` guard, per-key serpentine + 5-LED Spacebar RGB, full backup restore (0 diffs), and heartbeat telemetry on Linux x86_64.
- Live CLI `backup` verified 0 diffs across all 7 writable regions vs. pre-Phase-3 baseline.

### Exit Criteria

- Round-trip keymap and RGB edits verified on Linux hardware with automatic
  readback verification and lossless restore to original settings.

---

## Phase 4 — Advanced Hall-Effect Features (Complete on Linux)

**Priority:** P1 | **Dependencies:** Phase 3

### Tasks

- [x] Implement per-key mode editing (Normal / RT / RT-Pro) and all 8 performance regions with mandatory 8-region readback verification — `F-HE-01`..`F-HE-15`
- [x] Implement Normal ordering rules (`isEqual` toggle, `<0.15 mm` auto-link), RT precision toggles (`<0.1 mm`, `0.005 mm` step), linked sensitivity slider, and low-threshold instability warning — `F-HE-04`, `F-HE-09`, `F-HE-10`, `F-HE-12`
- [x] Implement SOCD per-key override layer (`key_map_cover`) and A-D / W-S quick setup with anti-cheat notice — `F-SOCD-01`, `F-SOCD-02`, `F-SOCD-04`
- [x] Implement Combo/Group keys (mode 1, up to 4 keycodes, original-key cover flag) — `F-ADV-01`, `F-ADV-02`, `F-ADV-04`
- [x] Implement DKS (mode 2, 48-byte slot layout, 4 actions × 4 trigger bands, top/bottom travel, press/delay/random timings, validation) — `F-ADV-03`, `F-ADV-04`, `F-ADV-07`
- [x] Implement open-source game key presets (4 clean-room starter presets with optional A-D SOCD, separate from proprietary vendor arrays) — `F-ADV-06`
- [x] Upgrade lossless open JSON backup/restore to schema v2 (covering keymap, lighting, all 8 performance regions, SOCD, bind modes, and active 48-byte Combo/DKS slots, backward-compatible with v1) — `F-IO-01`, `F-IO-02`

### Technical Risks & Remaining Manual Checks

- RAM write and readback for all 8 performance regions, SOCD A-D/W-S, Combo,
  and 48-byte DKS slots are hardware-verified on Linux (`v0.0.43`); physical
  key-press actuation testing of DKS trigger-mode values `0`/`1`/`2` and `×8`
  timing ticks remains manual verification.

### Hardware Verification

- Opt-in hardware test (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`) verified mode-only + full 8-region Hall-effect RT-Pro round-trips, SOCD A-D & W-S opposing writes, Combo mode 1, DKS mode 2 48-byte slots, and full schema v2 restore bit-for-bit equal to original state on Linux x86_64 (`0.66 s`).
- Observed live firmware banking between Profile #1 (`Mac`) and Profile #2 (`Windows`), confirming `0x8008xxxx` is per-profile while `0x8007xxxx` is device-global.

### Exit Criteria

- Full Hall-effect performance, SOCD, Combo, and DKS editing verified end-to-end
  with mock and reversible physical hardware tests on Linux.

---

## Phase 5 — Profiles, Configuration Backup & Export/Import (Complete on Linux)

**Priority:** P1 | **Dependencies:** Phase 3 (Phase 4 for full export coverage)

_(Note: Macros are confirmed absent on Rainy 75 RT and are not part of this phase.)_

### Tasks

- [x] Verify `0xC0` profile switch command (`BE C0 06 00 cfg ED`, ~219 ms echo, no USB disconnect), `key_configName` 64-byte slot writes, `configSwitch3` toggle, and per-profile (`0x8008xxxx`) vs. device-global (`0x8007xxxx`) banking on hardware — `F-PRF-05`
- [x] Implement profile switching with unsaved-changes guard (Save & switch / Discard & switch) and automatic full reload — `F-PRF-01`, `F-PRF-05`, `F-PRF-06`
- [x] Implement profile renaming (64-byte UTF-8 slots, max 10 chars) and profile 3/4 enable toggles (`0x800701F4`, `0x800701F8`) with active-profile guard — `F-PRF-03`, `F-PRF-04`
- [x] Implement open, unencrypted, versioned schema v2 JSON configuration selective export/import (keymap, lighting, performance, advanced; PID and firmware validation with explicit override; automatic pre-import backup with one-click Undo) — `F-IO-01`, `F-IO-02`, `F-IO-03`

### Technical Risks & Clean-Room Notes

- Vendor `.json` exports use AES encryption with a proprietary hardcoded
  passphrase (redacted per clean-room policy). We ship an open, unencrypted
  schema v2 JSON format (backward-compatible with schema v1) with full PID and
  firmware validation instead.

### Hardware Verification

- Direct probe (`scratch/phase5-profile-probe.json`) and opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`, `1.73 s`) verified profile #3 rename, profile #3 enable toggle, live `0xC0` switch `0 <-> 1`, selective lighting-only export, and exact restore of all profile metadata on Linux x86_64.

### Exit Criteria

- Safe switching across enabled profiles 1–4, profile renaming, profile 3/4
  toggles, and verified selective export/import with automatic pre-import
  backup on Linux.

---

## Phase 6 — Live Diagnostics, Switch Bodies & Calibration (Complete on Linux)

**Priority:** P2 | **Dependencies:** Phase 2 (telemetry), Phase 3 (writes)

### Tasks

- [x] Implement continuous Key Tester streaming (1 Hz `0x00` heartbeat loop, `0xFD` 1001-byte parser, 979-byte 6-sample averaged fallback, live raw ADC + travel depth µm + travel % per key + selected-key readout) — `F-CONN-04`, `F-DIAG-01`..`F-DIAG-05`
- [x] Implement fixed switch body selection (4 types: RGB Magneto, Magneto, CiYu Pro, TianWang Gaming) with 162-byte readback verification and recalibration confirmation warning — `F-SW-01`..`F-SW-03`
- [x] Verify and implement `0xFE` manual per-key calibration (`BE FE 06 00 01/00 ED`, autonomous ~83.3 Hz 979-byte `0xFD` stream, per-key resting lock, `>7000` ADC span pass threshold, readback-verified `top_value`/`bot_value` writes with optional `0x02` Save and one-click Undo) across core, CLI (`calibrate`), Tauri IPC, and Diagnostics UI — `F-CAL-01`..`F-CAL-04`, `F-CAL-06`, `F-DIAG-04`
- [x] Implement auto-calibration toggle (`0x80080B89` with readback verify and optional immediate Save) and 81-key ADC calibration bounds inspector — `F-CAL-05`, `F-CAL-08`
- [x] Document offline calibration workflow (`C` on power-up, `F+N+S` save) in in-app help — `F-CAL-07`

### Technical Risks & Safety Guardrails

- Firmware `v0.0.43` cancels/suppresses the `0xFE 01` 979-byte stream if a
  `0x00` heartbeat arrives; Key Tester and manual calibration are strictly
  mutually exclusive across core, Tauri state, and UI.
- Only keys exceeding `> 7000` raw ADC span are merged into existing freshly
  read `top_value`/`bot_value` tables, with automatic pre-write capture for
  one-click Undo and offline calibration (`C` on boot) as fallback.

### Hardware Verification

- Opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`, `4.29 s`) verified reversible `key_body` write (`0x80070144`, 162 B), reversible RAM-only `auto_calib_enable` toggle (`0x80080B89`), continuous 1001-byte `0xFD` streaming, live `0xFE 01` 979-byte streaming + `0xFE 00` stop, and reversible `+1` ADC `top_value`/`bot_value` RAM write & restore on Linux x86_64.
- Live `rainy75rt-cli telemetry --frames 5` and `rainy75rt-cli calibrate --duration 2` (168 frames in 2 s, 0 USB disconnects) verified end-to-end streaming.

### Exit Criteria

- Smooth ~25 Hz live key depth telemetry and ~83 Hz manual calibration stream
  in desktop UI and CLI without starving read/write commands; verified
  switch-body selection, auto-calibration toggle, and `top_value`/`bot_value`
  bounds writes on Linux.

---

## Phase 7 — System Controls, UI Overhaul & Functional Parity (Non-Destructive Scope Complete on Linux)

**Priority:** P2 | **Dependencies:** Phases 3–6

### Tasks

- [x] Verify `0x1D` MCU serial query (`BE 1D 15 00 <16B> ED`, 0.36 ms) and `0x74` firmware edition query (silent on Standard retail -> `0.0.47.uf2`) on hardware and wire through core, CLI (`info`, `serial`, `fw-status`), Tauri IPC, and System UI — `F-DEV-01`, `F-SYS-07`, `F-SYS-08`
- [x] Verify and implement guarded keyboard reboot (`0xFF`, silent MCU reset ~236 ms, USB re-enumeration ~2.3 s, 0 diffs on saved flash) with double confirmation, Key Tester guard, pre-reboot backup shortcut, and auto USB rescan — `F-SYS-02`
- [ ] Implement confirmed destructive reset commands with strict double-confirmation dialogs and automatic pre-action backup (**intentionally gated — require separate explicit consent before hardware verification**):
  - Reset current profile (`0xEE`) — `F-SYS-03`
  - Factory recovery (`0xEF`) — `F-SYS-04`
- [x] Firmware status & guarded Linux DFU update (`0xFC` + `RainyDLD` TinyUF2 0.9.0, local `.uf2` SHA-256/PID/Standard-vs-NetBar validator, mandatory schema v3 full pre-flash backup, double confirmation, no bundled vendor binaries; active flashing stays disabled on Windows/macOS until verified on physical hardware) — `F-DEV-02`, `F-SYS-05`, `F-SYS-06`
- [x] Full desktop UI redesign: sidebar desktop shell, interactive 81-key ANSI 75% canvas with click-and-drag rectangular multi-key selection, System/Light/Dark theme switcher, URL tab sync, Release Notes & Help/udev drawers, Key Tester Save/Reboot and disconnect unsaved-change guards, full `en`/`ru` localization — `F-APP-01`..`F-APP-05`, `F-DEV-04`, `F-ADV-07`, `F-KEY-14`, `F-HE-14`
- [x] Audit `docs/research/feature-matrix.md` across all 115 Feature IDs (every applicable Rainy 75 RT feature including `0xFF` reboot, `0xFE` manual calibration, and Linux `0xFC` DFU firmware update implemented and verified on Linux; only destructive reset opcodes `0xEE`, `0xEF` remain locked)

### Hardware & Visual Verification

- Opt-in hardware suite (`cargo test -p rainy75rt-core --features hardware-tests --test hardware`, `3.72 s`) and CLI (`info`, `serial`, `fw-status`) verified `0x1D` and `0x74` live with 0 kernel USB disconnects.
- Rendered UI inspected via Orca embedded browser screenshots in Light and Dark themes including Release Notes and Help/udev drawers.

### Exit Criteria

- All applicable Rainy 75 RT features including guarded `0xFF` reboot, `0xFE`
  manual calibration, and Linux `0xFC` DFU firmware update in `feature-matrix.md`
  marked Implemented and Tested on Linux; destructive reset commands (`0xEE`,
  `0xEF`) explicitly documented as safety-gated until authorized.

---

## Phase 8 — Cross-Platform Validation & Release Preparation (Linux & CI Ready; Windows/macOS Hardware Pending)

**Priority:** P2 | **Dependencies:** Phase 7

### Tasks

- [x] Harden cross-platform HID error classification (Linux `hidraw`, Windows exclusive sharing/disconnect codes, macOS `kIOReturnNotPermitted`/`kIOReturnNotAttached`) with deterministic unit tests and OS-aware permission hints
- [x] Package Linux udev rules (`packaging/linux/99-rainy75rt.rules` with `TAG+="uaccess"` + `GROUP="plugdev"`), generate multi-platform Tauri icons (`32/64/128/256px`, `.ico`, `.icns`), and enable Tauri bundler (`deb`, `rpm`, `pacman`, `appimage`, `nsis`, `msi`, `dmg`) with automatic udev installation on Linux packages
- [x] Add cross-platform GitHub Actions CI (`.github/workflows/ci.yml`: Linux format/check/lint/test/build + Windows/macOS build & mock tests) and draft release workflow (`.github/workflows/release.yml` building installers + CLI archives + `99-rainy75rt.rules` + `SHA256SUMS.txt`)
- [x] Publish user safety guide, platform setup instructions, troubleshooting playbook (`docs/user-guide.md`), and `CHANGELOG.md`
- [x] Validate Linux x86_64 HID enumeration, Report-ID-0 1025-byte writes, disconnect recovery, full automated/hardware suites, standalone CLI, desktop bundle, and SHA-256 checksums on physical hardware
- [ ] Validate physical HID enumeration, exclusive/shared handle behavior, and full hardware suite on Windows x86_64
- [ ] Validate physical `IOHIDManager` enumeration, Input Monitoring permissions, and full hardware suite on macOS ARM64 & x86_64
- [ ] Verify secondary Rainy 75 RT PID variants (`0x3530`, `0x3531`) only if physical hardware becomes available (do not claim support without hardware tests)
- [ ] Configure platform code-signing certificates/secrets (Windows Authenticode / macOS Developer ID notarization) when publishing public signed releases

### Exit Criteria

- Passing CI + physical hardware verification matrix on every claimed OS/arch (currently Linux x86_64 verified; Windows and macOS explicitly labeled CI-built / hardware-untested until physically verified).
