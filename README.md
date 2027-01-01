# Rainy 75 RT Configurator

An independent, open-source desktop configurator for the WOBKEY Rainy 75 RT.
This project is unofficial and is not affiliated with or endorsed by WOBKEY.

## Status

Phase 0–3 complete on Linux. Full clean-room configurator and protocol research
is documented in `docs/research/`, along with `docs/architecture.md` and
`docs/roadmap.md`.

`rainy75rt-core`, `rainy75rt-cli`, the Tauri backend, and the Svelte 5 desktop
UI support Rainy 75 RT (`0x36B0:0x352F`) HID discovery, serialized read/write
protocol communication with CRC-16/MODBUS validation and mandatory readback
verification, explicit `0x02` Save to flash, open JSON backup and restore,
Main/Fn key remapping (with `FnFixedKeys` protection), global and per-key RGB
lighting editing (81-to-85 LED serpentine + 5-LED Spacebar mapping), and
read-only inspection of Hall-effect performance, switch bodies, profiles, and
calibration bounds. Hall-effect writes, SOCD/Combo/DKS writes, profile
switching, calibration writes, resets, and firmware updates remain intentionally
unimplemented until Phases 4–7.

Hardware verification so far covers Linux x86_64 only; Windows and macOS
builds have not been verified on physical hardware yet.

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
| `cargo run -p rainy75rt-cli -- detect`                                   | Detect connected Rainy 75 RT interfaces                                          |
| `cargo run -p rainy75rt-cli -- diagnose`                                 | Run non-destructive read-only diagnostics against connected keyboard             |
| `cargo run -p rainy75rt-cli -- backup --out backup.json`                 | Export lossless open JSON backup of keymap and lighting regions                  |
| `cargo test -p rainy75rt-core --features hardware-tests --test hardware` | Run opt-in reversible RAM-only hardware integration test (no flash save)         |

## Layout

- `crates/rainy75rt-core/` — Tauri-independent HID transport, protocol codec, backup/restore, and serialized client.
- `crates/rainy75rt-cli/` — standalone CLI (`detect`, `info`, `check`, `read-config`, `diagnose`, `keycodes`, `effects`, `backup`, `restore`, `set-key`, `set-lighting`, `save`).
- `src-tauri/` — desktop entry point, serialized session state, and typed IPC commands.
- `src/` — Svelte 5 frontend, Tailwind CSS, shadcn-svelte tokens, and Paraglide JS localization.
- `messages/` — English (default) and Russian messages. Paraglide reads the
  optional `PARAGLIDE_LOCALE` local storage key on startup.
- `docs/` — architecture (`architecture.md`), roadmap (`roadmap.md`), and clean-room research (`research/`).
