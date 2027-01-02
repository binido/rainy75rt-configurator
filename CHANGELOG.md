# Changelog

All notable changes to **Rainy 75 RT Configurator** are documented in this file.

## [0.1.0] - 2027-01-02

Initial clean-room open-source release strictly targeting the **WOBKEY Rainy 75 RT**
(`VID 0x36B0`, `PID 0x352F`, vendor HID interface 2 `0xFF60:0x0061`).

### Hardware-Verified Support (Linux x86_64, firmware v0.0.43 -> v0.0.47)

- **Transport & Protocol Core (`rainy75rt-core`)**:
  - Native `hidapi` discovery and serialized HID transport with Report-ID-0
    1025-byte writes, CRC-16/IBM (Modbus) verification, per-command timeouts,
    retries, and unsolicited frame demultiplexing.
  - Graceful Linux HID close settle and telemetry burst drain eliminating
    firmware `v0.0.43` post-close USB disconnects.
  - Complete read/write coverage across confirmed memory regions (`0x04` read,
    `0x03` write with mandatory readback verify, `0x02` single-shot Save to
    flash, `0x00` heartbeat, `0x1D` MCU serial, `0x74` Standard/NetBar edition
    check, `0xC0` profile switch, `0xFC` Linux DFU firmware update, `0xFE`
    manual calibration, `0xFF` guarded reboot).
  - Strict local `.uf2` validator (UF2 magics, family `0x0B4D5075`, flash range
    `0x80040000..=0x8006FFFF`, embedded `36B0:352F` + Standard/NetBar USB
    product string, verified official SHA-256) and complete schema v3 pre-flash
    backups (`0x8007xxxx` globals + all enabled profiles).
- **Keyboard Features**:
  - Main & Fn keymap editing with `FnFixedKeys` guard, right-click clear, and
    150-code Rainy 75 RT keycode catalog.
  - Global and per-key RGB lighting (20 dynamic presets, H/S/V `0..40` with
    `>10` confirmation warning, Caps/Fn/WinLock/tactile indicators, sleep
    timeout, 81-to-85 serpentine + 5-LED Spacebar mapping).
  - Full 8-region Hall-effect performance editing (Normal, Rapid Trigger,
    RT-Pro, dead zones, precision toggles, low-threshold warning) and 4
    clean-room starter game presets.
  - SOCD overrides (`key_map_cover`) with A-D / W-S opposing quick setup,
    Combo (mode 1), and 48-byte DKS (mode 2) slot editing.
  - Four onboard profiles with live `0xC0` switching, unsaved-change guard,
    UTF-8 renaming (max 10 chars), profile 3/4 toggles, and open schema v2 JSON
    backup/export/import with automatic pre-import backup and one-click Undo.
  - Live ~25 Hz Key Tester telemetry (`0xFD` 1001-byte + 979-byte decoder),
    fixed 4-switch body selector, firmware auto-calibration toggle, live ~83 Hz
    `0xFE` manual per-key calibration with per-key resting lock and one-click
    Undo, 81-key ADC bounds inspector, and offline calibration guide.
- **Desktop UI, CLI & Packaging**:
  - Redesigned Svelte 5 + Tailwind CSS v4 desktop interface with sidebar shell,
    click-and-drag 81-key multi-select canvas, System/Light/Dark themes,
    English/Russian localization, Release Notes drawer, and Help/udev drawer.
  - Standalone `rainy75rt-cli` supporting diagnostics, backups, streaming,
    calibration, and scripted configuration without Tauri.
  - Linux `packaging/linux/99-rainy75rt.rules` (`TAG+="uaccess"` + `plugdev`),
    multi-platform Tauri bundle configuration, cross-platform CI, and draft
    release workflow with `SHA256SUMS.txt`.

### Intentionally Locked / Pending Validation

- Destructive reset commands (`0xEE` profile reset, `0xEF` factory recovery)
  remain locked for device safety; no proprietary firmware binaries are
  bundled or auto-downloaded.
- Windows x86_64 and macOS ARM64/x86_64 are compiled and mock-tested via CI
  only (active DFU flashing stays disabled on Windows/macOS until physically
  verified); physical hardware verification currently covers Linux x86_64.
