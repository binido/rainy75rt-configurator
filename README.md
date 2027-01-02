# Rainy 75 RT Configurator

An independent, open-source desktop configurator for the WOBKEY Rainy 75 RT.
This project is unofficial and is not affiliated with or endorsed by WOBKEY.

## Status

Phases 0–7 and Linux release preparation (Phase 8) are complete. Full
clean-room configurator and protocol research is documented in
[docs/research/](docs/research/README.md), along with
[docs/architecture.md](docs/architecture.md),
[docs/roadmap.md](docs/roadmap.md),
[docs/user-guide.md](docs/user-guide.md), and
[CHANGELOG.md](CHANGELOG.md).

`rainy75rt-core`, `rainy75rt-cli`, the Tauri backend, and the redesigned Svelte
5 desktop UI support Rainy 75 RT (`0x36B0:0x352F`) HID discovery, serialized
read/write protocol communication with CRC-16/MODBUS validation, mandatory
readback verification, graceful Linux HID close settle/drain (0 USB
disconnects), confirmed `0x1D` MCU serial and `0x74` firmware edition queries,
explicit `0x02` Save to flash, confirmed `0xC0` onboard profile switching (with
unsaved-changes guard), profile renaming and profile 3/4 toggles, selective
open schema v2 JSON export and firmware-checked import with automatic
pre-import backup (v1 compatible), Main/Fn key remapping (with `FnFixedKeys`
protection), global and per-key RGB lighting editing (81-to-85 LED serpentine +
5-LED Spacebar mapping), full 8-region Hall-effect performance editing (Normal
/ Rapid Trigger / RT-Pro, dead zones, clean-room starter presets), SOCD
overrides and A-D/W-S quick setup, Combo (mode 1) and 48-byte DKS (mode 2)
bindings, live ~25 Hz Key Tester telemetry streaming, fixed 4-switch body
editing, auto-calibration toggle, confirmed live ~83 Hz manual per-key
Hall-effect calibration (`0xFE` + `top_value`/`bot_value` write/verify +
one-click Undo), 81-key ADC calibration bounds inspection,
click-and-drag multi-key selection on the 81-key canvas, System/Light/Dark
themes, Release Notes and Help/udev drawers, confirmed guarded keyboard reboot
(`0xFF`), confirmed Linux-only guarded DFU firmware updates (`0xFC` +
`RainyDLD` TinyUF2, strict local `.uf2` SHA-256/PID/edition validator, full
schema v3 pre-flash backup, zero bundled vendor firmware), and offline
calibration guidance. Destructive reset commands (`0xEE` profile reset, `0xEF`
factory recovery) remain intentionally gated until separately authorized.

| Platform / Target            | Automated Build & Tests | Physical Hardware |
| ---------------------------- | ----------------------- | ----------------- |
| Linux x86_64 (`36B0:352F`)   | Verified                | **Verified**      |
| Windows x86_64 (`36B0:352F`) | CI workflow             | Not yet verified  |
| macOS ARM64 / x86_64         | CI workflow             | Not yet verified  |
| Secondary PIDs `3530`/`3531` | Unsupported             | Not tested        |

See [docs/user-guide.md](docs/user-guide.md) for Linux udev rules
([packaging/linux/99-rainy75rt.rules](packaging/linux/99-rainy75rt.rules)),
safety notes, and troubleshooting.

## Development

- Install stable Rust via rustup (Edition 2024), Node.js 24 and pnpm 12.31.0.
  Make sure Cargo is on your PATH.
- Install the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/)
  for your platform. Linux also needs libudev development files for hidapi.

From the repository root, run

```sh
pnpm install --frozen-lockfile
pnpm start
```

| Command                                                                  | Purpose                                                                          |
| ------------------------------------------------------------------------ | -------------------------------------------------------------------------------- |
| `pnpm dev`                                                               | Start Vite without Tauri                                                         |
| `pnpm check`                                                             | Generate translations, check Svelte and TypeScript, and check the Rust workspace |
| `pnpm lint`                                                              | Run ESLint and Clippy                                                            |
| `pnpm format` / `pnpm format:check`                                      | Apply or check Prettier and rustfmt                                              |
| `pnpm test`                                                              | Run Vitest and workspace tests                                                   |
| `pnpm build`                                                             | Build the frontend in `dist/`                                                    |
| `pnpm build:desktop`                                                     | Build the desktop executable in `target/release/` without installers             |
| `pnpm build:bundle`                                                      | Build platform installer packages (with udev rules bundled on Linux)             |
| `cargo run -p rainy75rt-cli -- detect`                                   | Detect connected Rainy 75 RT interfaces                                          |
| `cargo run -p rainy75rt-cli -- diagnose`                                 | Run non-destructive read-only diagnostics against connected keyboard             |
| `cargo run -p rainy75rt-cli -- backup --out backup.json`                 | Export lossless open JSON backup of keymap and lighting regions                  |
| `cargo test -p rainy75rt-core --features hardware-tests --test hardware` | Run opt-in reversible RAM-only hardware integration test (no flash save)         |

## Layout

- `crates/rainy75rt-core/` — Tauri-independent HID transport, protocol codec, backup/restore, presets, and serialized client.
- `crates/rainy75rt-cli/` — standalone CLI (`detect`, `info`, `serial`, `fw-status`, `check`, `read-config`, `diagnose`, `telemetry`, `calibrate`, `full-backup`, `verify-uf2`, `flash-firmware`, `keycodes`, `effects`, `presets`, `switches`, `backup`, `restore`, `import`, `switch-profile`, `rename-profile`, `set-profile-enabled`, `set-key`, `set-lighting`, `set-performance`, `set-socd`, `read-advanced`, `set-combo`, `set-dks`, `clear-advanced`, `apply-preset`, `set-switch`, `set-auto-calib`, `save`, `reboot`).
- `src-tauri/` — desktop entry point, serialized session state, and typed IPC commands.
- `src/` — Svelte 5 frontend, Tailwind CSS, shadcn-svelte tokens, and Paraglide JS localization.
- `messages/` — English (default) and Russian messages. Paraglide reads the
  optional `PARAGLIDE_LOCALE` local storage key on startup.
- `packaging/` — vector app icon source (`icon.svg`) and Linux udev rules (`linux/99-rainy75rt.rules`).
- `.github/workflows/` — cross-platform CI (`ci.yml`) and release packaging with `SHA256SUMS.txt` (`release.yml`).
- `docs/` — architecture (`architecture.md`), roadmap (`roadmap.md`), user/safety guide (`user-guide.md`), and clean-room research (`research/`).
