# Architecture — Rainy 75 RT Configurator

This document defines the architecture of `rainy75rt-configurator`, an
independent, open-source desktop configurator strictly scoped to the WOBKEY
Rainy 75 RT (`VID 0x36B0`, `PID 0x352F`).

All design decisions are grounded in our clean-room research under
[docs/research/](research/README.md).

## Architectural Principles

1. **Single-model specificity, zero generic driver bloat.**
   The codebase targets only the WOBKEY Rainy 75 RT (`0x36B0:0x352F`, 81 keys,
   85 LEDs, vendor HID interface 2 `0xFF60:0x61`, 1024-byte unnumbered reports).
   We do not build multi-vendor plugin systems, generic protocol registries, or
   abstractions for standard Rainy 75 (`0x320F:0x5055`), Rainy 98, or Zen 65 RT.
2. **Confirmed commands only in production code.**
   Only commands and memory regions verified against physical hardware (`0x00`
   heartbeat, `0x02` save, `0x03` write, `0x04` read across the 25 confirmed
   regions, `0x1D` MCU serial query, `0x74` firmware edition query, `0xC0`
   profile switch, `0xFC` DFU entry on Linux, `0xFE` manual calibration
   start/stop, and `0xFF` reboot) are implemented in the active protocol layer.
   Unverified destructive reset (`0xEE`/`0xEF`) opcodes stay documented in
   `docs/research/protocol/` until explicitly authorized and hardware-verified.
3. **Strict serialization of HID I/O.**
   The keyboard exposes a single vendor HID interface (`0xFF60:0x61`) that
   supports one in-flight transaction at a time and multiplexes asynchronous
   `0xFD` telemetry and `0xC0` notifications on the same IN endpoint. All
   device access is serialized through a single owned session mutex, and
   inbound frames are demultiplexed by opcode, address, and length rather than
   accepting the first arbitrary report.
4. **Thin, safe IPC boundary.**
   Tauri IPC exposes high-level, typed domain operations (connection lifecycle,
   device info/config reads, supported keycode/effect catalogs, guarded keymap
   and lighting edits, explicit `save_to_flash`, and open JSON backup/restore).
   The frontend never receives raw HID access, raw packet builders, or
   arbitrary SRAM/flash memory addresses.
5. **Tauri-independent core & testability.**
   `rainy75rt-core` has zero dependency on Tauri. Both `rainy75rt-cli` and
   `src-tauri` consume `rainy75rt-core`. Transport I/O sits behind a narrow
   `HidTransport` trait so automated tests exercise framing, CRC validation,
   demultiplexing, retries, timeouts, and disconnects deterministically with a
   mock transport without touching physical hardware.

## Workspace Layout

```text
rainy75rt-configurator/
├── crates/
│   ├── rainy75rt-core/        # Protocol, transport, domain models, client session
│   │   └── src/
│   │       ├── lib.rs         # Public crate exports
│   │       ├── error.rs       # Typed Error and TransportError enums
│   │       ├── transport.rs   # HidTransport trait, HidapiTransport, device enumeration
│   │       ├── protocol/
│   │       │   ├── mod.rs     # Protocol constants and re-exports
│   │       │   ├── crc.rs     # CRC-16/IBM (Modbus, poly 0xA001, init 0xFFFF)
│   │       │   ├── frame.rs   # Read/heartbeat encoding, response/telemetry decoding
│   │       │   └── memory.rs  # Verified 25-region read map & typed payload decoders
│   │       ├── model.rs       # Domain structs (DeviceSnapshot, Performance, AdvancedKeySlot, ...)
│   │       ├── keycodes.rs    # Clean-room keycode catalog (150 RT codes) & label decoder
│   │       ├── calibration.rs # Pure per-key Hall-effect calibration accumulator & merger
│   │       ├── firmware.rs    # Pure UF2 validator (SHA-256, PID, edition), INFO_UF2 parser, Linux DFU
│   │       ├── backup.rs      # Lossless schema v2/v3 JSON backup (v1 compatible) & selective restore
│   │       └── client.rs      # Rainy75RtClient<T> & serialized read/write/save session
│   └── rainy75rt-cli/         # Standalone CLI (diagnostics, keymap, lighting, performance, SOCD, Combo, DKS, presets, backup/restore)
├── src-tauri/                 # Desktop shell, Managed AppState mutex, typed IPC commands
├── src/                       # Svelte 5 + TypeScript + Tailwind + shadcn-svelte + Paraglide JS
└── docs/
    ├── architecture.md
    ├── roadmap.md
    └── research/              # Clean-room protocol & configurator specifications
```

## Layer Responsibilities

### 1. Transport Layer (`rainy75rt_core::transport`)

- **Device discovery (`enumerate_devices`)**:
  Uses `hidapi::HidApi` to scan HID interfaces and accepts only interfaces
  matching:
  - `vendor_id == 0x36B0`
  - `product_id == 0x352F`
  - `usage_page == 0xFF60 && usage == 0x61` (falling back to
    `interface_number == 2` only when a platform leaves usage fields zeroed,
    while recording the observed metadata).
- **Report I/O (`HidapiTransport`)**:
  - **Write**: takes a logical `[u8; 1024]` report, prepends Report ID `0x00`
    into a `[u8; 1025]` stack buffer, and calls `HidDevice::write`. On Linux
    `hidraw`, Windows, and macOS, prepending `0x00` for an unnumbered report
    ensures the host stack transmits the exact 1024-byte payload cleanly
    without tripping Linux `hidraw` report-number validation.
  - **Read**: calls `HidDevice::read_timeout` into a 1024-byte buffer with the
    caller-specified timeout. Returns `Ok(None)` on timeout, `Ok(Some(buf))`
    on a complete 1024-byte report, and `Err(TransportError::Disconnected)`
    when the underlying OS handle reports disconnect/removal (`ENODEV`, `EIO`,
    or hidapi disconnect status).
  - **Close**: drops the `HidDevice` handle cleanly and marks the transport
    closed so subsequent operations fail fast with `NotConnected` /
    `Disconnected`.

### 2. Protocol Layer (`rainy75rt_core::protocol`)

- **CRC (`crc::crc16_modbus`)**:
  Table-driven CRC-16/IBM (Modbus): reflected polynomial `0xA001`, init
  `0xFFFF`, final XOR `0x0000`, stored little-endian immediately before `0xED`.
- **Frame codec (`frame`)**:
  - `encode_read_request(address, length) -> Result<[u8; 1024], Error>`:
    Encodes `[0xBE, 0x04, 0x0B, 0x00, addr_le(4), len_be(2), 0xED]` zero-padded
    to 1024 bytes. Rejects `length == 0` or `length > 1011`.
  - `encode_write_request(address, payload) -> Result<[u8; 1024], Error>`:
    Encodes `[0xBE, 0x03, plen_le(2), addr_le(4), len_be(2), payload, crc16_le(2), 0xED]`
    zero-padded to 1024 bytes. Rejects `payload.is_empty()` or `payload.len() > 1011`.
  - `encode_save_request() -> [u8; 1024]`:
    Encodes `[0xBE, 0x02, 0x05, 0x00, 0xED]` zero-padded to 1024 bytes.
  - `encode_heartbeat_request() -> [u8; 1024]` / `encode_serial_request() -> [u8; 1024]` / `encode_firmware_status_request() -> [u8; 1024]`:
    Encodes short 5-byte control frames (`0x00`, `0x1D`, `0x74`) zero-padded to
    1024 bytes.
  - `encode_profile_switch_request(profile_index) -> Result<[u8; 1024], Error>`:
    Encodes `[0xBE, 0xC0, 0x06, 0x00, profile_index, 0xED]` zero-padded to 1024
    bytes (`0..=3`).
  - `encode_calibration_request(start: bool) -> [u8; 1024]`:
    Encodes `[0xBE, 0xFE, 0x06, 0x00, 0x01|0x00, 0xED]` zero-padded to 1024
    bytes.
  - `encode_reboot_request() -> [u8; 1024]`:
    Encodes `[0xBE, 0xFF, 0x05, 0x00, 0xED]` zero-padded to 1024 bytes.
  - `decode_input_report(report: &[u8]) -> Result<InboundFrame, Error>`:
    Validates `report[0] == 0xBE`, `plen` bounds (`<= 1024`),
    `report[plen - 1] == 0xED`, and CRC-16/MODBUS on payload-bearing frames.
    Dispatches into:
    - `InboundFrame::WriteAck` (confirmed 5-byte `BE 03 05 00 ED`, no CRC)
    - `InboundFrame::SaveAck` (defensive 5-byte `BE 02 05 00 ED` if emitted by
      newer firmware)
    - `InboundFrame::SerialNumber(String)` (confirmed 21-byte `BE 1D 15 00 <16B> ED`,
      no CRC, decoded as 32-char lowercase hex)
    - `InboundFrame::FirmwareStatusAck` (NetBar response to `0x74`; Standard
      retail firmware stays silent)
    - `InboundFrame::ReadResponse { opcode, address, length, payload }` (for
      opcode `0x04`, or `0x01` if ever returned)
    - `InboundFrame::Telemetry(TelemetryFrame)` (for opcode `0xFD`,
      1001-byte raw+height or 979-byte 6-sample averaged raw)
    - `InboundFrame::ConfigChanged { profile_index }` (for opcode `0xC0`,
      `plen == 6`)
- **Memory map & decoders (`memory`)**:
  Defines the 25 confirmed read-only regions (addresses and exact byte lengths)
  and pure functions that decode raw payloads into typed structs:
  - `FirmwareVersion` (`0x800701E8`, 4 B)
  - `ProfileState` (`0x800701F0`, 12 B + `0x80070268`, 256 B)
  - `KeymapConfig` (`0x80080144`, `0x800801E6`, `0x8008097E`, `0x80081DE0`)
  - `PerformanceConfig` (8 regions: `key_property`, normal press/return, RT
    press/return, top/bottom dead zones, RT-Pro initial trigger)
  - `SwitchType` array (`0x80070144`, 162 B)
  - `LightingConfig` (`key_Rgb`, `key_RgbMode`, `key_Rgb_public`,
    `key_dynamic`, `tactile_light`, plus the confirmed 81-to-85 serpentine LED
    mapping)
  - `CalibrationConfig` (`auto_calib_enable`, `top_value`, `bot_value`)

### 3. Client & Session Layer (`rainy75rt_core::client`)

- `Rainy75RtClient<T: HidTransport>` owns the transport exclusively (`&mut self`
  for all I/O), preventing concurrent unsynchronized sends.
- **Per-command timeout, readback verification & demultiplexing**:
  Each `read_region`, `write_raw`, and `sample_telemetry` transaction has its
  own explicit timeout (default 200 ms for read/write, 500 ms for telemetry, up
  to 3 attempts with 50 ms backoff — never a shared mutable timeout like the
  vendor WebHID transport). Every domain write (`set_key_mapping`,
  `apply_lighting_global_update`, `set_per_key_lighting`, `restore_backup`)
  waits for the confirmed `BE 03 05 00 ED` ack and immediately reads back the
  written bytes via `0x04`, returning `Error::UnexpectedResponse` on any
  mismatch. `save_to_flash()` transmits `0x02` once (preventing triple flash
  commits on silent-ack firmware `v0.0.43`), settles 250 ms, and verifies
  keyboard liveness via a `firmwareVersion` read. Interleaved `0xFD` telemetry
  frames or `0xC0` notifications are parsed and skipped cleanly.
- **Graceful close & disconnect detection**:
  Normal `disconnect()` (and `Drop`) waits `80 ms` after regular HID I/O or
  drains active 50-frame `0xFD` heartbeat bursts until `120 ms` idle (capped at
  `2.5 s`) before closing `hidraw`, eliminating the Linux firmware `v0.0.43`
  post-close USB reset quirk. If the transport returns
  `TransportError::Disconnected`, the client closes immediately without waiting,
  sets `connected = false`, and returns `Error::DeviceDisconnected`.

### 4. CLI (`crates/rainy75rt-cli`)

Standalone diagnostic binary using `clap` and `rainy75rt-core` (no Tauri):

- `detect [--json]` — discover connected Rainy 75 RT HID interfaces.
- `info [--path <hid-path>] [--json]` — connect, read USB identity + MCU serial
  (`0x1D`) + firmware version + active profile summary, close cleanly.
- `serial [--path <hid-path>] [--json]` / `fw-status [--path <hid-path>] [--json]` —
  query confirmed `0x1D` 16-byte MCU serial and `0x74` Standard/NetBar firmware
  edition status.
- `check [--path <hid-path>] [--json]` — verify open, read-only protocol
  handshake (`firmwareVersion` + `currentConfig`), CRC integrity, and round-trip
  latency.
- `read-config [--path <hid-path>] [--all] [--json]` — read and display the
  full confirmed configuration snapshot (summary by default, full 81-key dump
  with `--all`, machine-readable with `--json`).
- `diagnose [--path <hid-path>] [--telemetry] [--json]` — end-to-end
  non-destructive health check covering HID enumeration, permissions, read
  integrity across core regions, and optional single-frame heartbeat telemetry.
- `keycodes [--json]` / `effects [--json]` / `presets [--json]` / `switches [--json]` — offline
  Rainy 75 RT supported keycode, dynamic lighting, game preset, and fixed switch
  catalogs.
- `telemetry [--frames <n>] [--json]` — live ~25 Hz read-only `0xFD` key travel
  depth streamer.
- `calibrate [--duration <1..120>] [--apply] [--no-save] [--backup <file>] [--json]` —
  live ~83 Hz `0xFE` manual per-key calibration streamer (dry-run by default;
  merges only keys passing `>7000` ADC span with readback verification when
  `--apply` is passed).
- `set-switch --keys <spec> --type <rgb-magneto|magneto|ciyu-pro|tianwang>` /
  `set-auto-calib --enabled <on|off> [--no-save]` — fixed switch-body assignment
  with 162-byte readback verify and firmware auto-calibration toggle.
- `backup --out <file> [--sections keymap,lighting,performance,advanced]` /
  `restore --in <file> [...]` /
  `import --in <file> [--sections ...] [--allow-firmware-mismatch] [--pre-backup <file>] [--save]` —
  lossless schema v2 open JSON backup/export (backward-compatible with v1) and
  firmware-checked selective import with automatic pre-import backup.
- `switch-profile --profile <1..4>` / `rename-profile --profile <1..4> --name <name>` /
  `set-profile-enabled --profile <3|4> --enabled <on|off>` — onboard profile
  switching (`0xC0`), renaming (max 10 chars, 64-byte UTF-8), and profile 3/4
  enable toggles.
- `set-key --layer <main|fn> --index <0..80> (--code <n>|--clear) [--backup <file>] [--save]` —
  guarded single-key remap or clear (enforces `FnFixedKeys` and RT keycode
  allow-list) with mandatory readback verification.
- `set-lighting [flags...] [--backup <file>] [--save]` — global and per-key RGB
  editing with brightness `0..=40` bounds (`>10` warning) and readback
  verification.
- `set-performance --keys <spec> [flags...] [--backup <file>] [--save]` —
  mode-only (`key_property`) or full 8-region Hall-effect performance editing
  with Normal ordering checks, `<= 0.10 mm` RT warning, and readback
  verification.
- `set-socd (--index <n> (--code <c>|--clear) | --quick <ad|ws> | --clear-all)` —
  per-key SOCD override or opposing-key quick setup with readback verification.
- `read-advanced --index <n>` / `set-combo` / `set-dks` / `clear-advanced` —
  inspect and edit 48-byte Combo (mode 1) and DKS (mode 2) binding slots.
- `apply-preset --id <preset> [--socd-ad]` — apply a clean-room starter game
  preset across all 8 performance regions and SOCD overrides.
- `save [--path <hid-path>]` — commit current RAM changes to keyboard flash
  via `0x02`.
- `reboot --yes [--backup <file>] [--path <hid-path>]` — reboot the keyboard
  MCU via confirmed `0xFF` with explicit confirmation and optional pre-reboot
  backup.
- `full-backup --out <file>` / `verify-uf2 --file <path>` /
  `flash-firmware --file <path> --backup <file> --yes` — complete schema v3
  device backup (`0x8007xxxx` globals + all enabled profiles), offline `.uf2`
  SHA-256/PID/edition validator, and Linux-only guarded `0xFC` DFU firmware
  flashing.

### 5. Tauri Backend (`src-tauri`)

- Maintains `AppState { session: Arc<Mutex<Session>> }` where `Session` stores
  `Option<ConnectedSession>` (`DeviceInfo` + `Rainy75RtClient<HidapiTransport>`).
- Every IPC command acquires the mutex inside `tauri::async_runtime::spawn_blocking`,
  ensuring strict sequential HID execution without blocking the async runtime
  or WebView UI thread.
- Structured `IpcError { code, message, hint }` serializes typed core errors
  into predictable codes (`device_not_found`, `permission_denied`,
  `not_connected`, `device_disconnected`, `timeout`, `protocol_error`,
  `transport_error`, `internal_error`) for clean frontend localization and
  recovery actions.
- Commands exposed:
  - Read / session / catalogs: `detect_devices`, `connect_device`,
    `disconnect_device`, `get_connection_status`, `get_device_info`,
    `get_firmware_status`, `read_device_config`, `get_supported_keycodes`,
    `get_dynamic_effects`, `get_game_presets`, `get_switch_presets`,
    `read_advanced_key_slot`, `start_key_tester`, `stop_key_tester`
  - Guarded writes & persistence: `set_key_mapping`, `clear_key_mapping`,
    `update_lighting_global`, `update_per_key_lighting`, `update_performance`,
    `set_socd_override`, `clear_socd_override`, `apply_socd_quick_setup`,
    `clear_all_socd_overrides`, `set_combo_key`, `set_dks_key`,
    `clear_advanced_key`, `apply_game_preset`, `switch_profile`,
    `set_profile_name`, `set_profile_enabled`, `set_switch_bodies`,
    `set_auto_calibration`, `start_manual_calibration`,
    `cancel_manual_calibration`, `finish_manual_calibration`,
    `restore_calibration_bounds`, `get_firmware_flash_support`,
    `validate_uf2_file`, `export_full_backup_to_disk`, `flash_firmware_uf2`,
    `save_to_flash`, `reboot_keyboard`,
    `export_config_backup`, `export_config_sections`, `restore_config_backup`,
    `import_config`

### 6. Frontend (`src/`)

- Built with Svelte 5 runes, TypeScript, Tailwind CSS v4, shadcn-svelte tokens,
  and Paraglide JS (`en` + `ru`).
- Strictly calls the typed Tauri IPC wrapper (`src/lib/ipc.ts`) — zero mock or
  fabricated device data in production mode. When running outside Tauri (e.g.,
  plain Vite preview), displays an explicit runtime notice rather than faking a
  keyboard.
- Displays and edits in a sidebar desktop shell (with System/Light/Dark theme
  switcher, EN/RU locale switcher, URL `?tab=` sync, inline top-bar profile
  selector, Key Tester Save-to-Flash guard, Release Notes drawer, and Help/udev
  drawer):
  - Clean welcome connect screen when disconnected and compact disconnect
    confirmation guard when unsaved RAM changes exist
  - System & Firmware panel with USB identity, confirmed `0x1D` MCU serial
    (copyable), `0x74` Standard/NetBar edition check, manual `.uf2` update
    guidance, active profile summary, backup/restore shortcuts, and transparent
    list of safety-gated opcodes
  - Interactive 81-key ANSI 75% keyboard canvas (`KeyboardGrid`) with
    click-and-drag rectangular marquee multi-key selection across Performance,
    Per-Key RGB, and Switch Bodies
  - Interactive 81-key ANSI 75% Keymap editor (Main/Fn layers, `FnFixedKeys`
    lock badges, right-click clear, categorized/searchable keycode picker)
  - Hall-Effect Performance editor (multi-select 81-key grid with N/RT/PRO
    overlays, Normal ordering & `< 0.15 mm` equal link, RT `< 0.10 mm` and
    `0.005 mm` fine-step toggles, linked/split sensitivity, low-threshold
    warning, RT-Pro initial trigger, and 4 clean-room starter presets)
  - Advanced Keys editor (SOCD overrides + A-D/W-S quick setup + anti-cheat
    notice, 4-key Combo editor, and 4-action × 4-zone DKS editor)
  - RGB Lighting editor (master toggle, 20 dynamic presets, H/S/V `0..=40` with
    `>10` confirmation warning, speed, Caps/Fn/WinLock/tactile indicators,
    sleep timeout, and multi-select per-key static/dynamic RGB grid with fast
    selection sets)
  - Profiles & Config I/O manager (switch enabled profiles with Save/Discard
    unsaved-changes confirmation, inline 10-char profile rename, profile 3/4
    enable toggles, selective open JSON export, and firmware-checked selective
    import with automatic pre-import backup and one-click Undo)
  - Live Diagnostics, Switches & Calibration panel (continuous ~25 Hz Key Tester
    with per-key fill bar, travel %, `raw >> 4`, and selected-key sensor readout;
    4-switch body multi-select editor with recalibration warning; auto-calibration
    toggle; live ~83 Hz `0xFE` manual per-key calibration with live progress grid,
    per-key resting lock, `top_value`/`bot_value` write+verify, and one-click
    Undo; 81-key ADC calibration bounds table; and offline calibration guide)
  - Clear, localized error banners with actionable troubleshooting hints.

## Future Write Architecture (Phase 7+)

1. Destructive reset operations (`0xEE` profile reset, `0xEF` factory recovery)
   remain explicitly gated behind separate user consent, hardware verification,
   and double-confirmation dialogs. Active `0xFC` DFU firmware flashing is
   enabled only on Linux (hardware-verified) and stays disabled on Windows and
   macOS until verified on physical hardware.
