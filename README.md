# Rainy 75 RT Configurator

An independent, open-source desktop configurator for the WOBKEY Rainy 75 RT.
This project is unofficial and is not affiliated with or endorsed by WOBKEY.

## Status

Initial scaffold only. The app displays a localized title and follows the system
color scheme. The CLI provides help and version information. Neither program
accesses the keyboard. No protocol or configuration features are implemented.

Target platforms are Linux and Windows on x86_64 and macOS on ARM64 and x86_64.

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

| Command                                | Purpose                                                                          |
| -------------------------------------- | -------------------------------------------------------------------------------- |
| `pnpm dev`                             | Start Vite without Tauri                                                         |
| `pnpm check`                           | Generate translations, check Svelte and TypeScript, and check the Rust workspace |
| `pnpm lint`                            | Run ESLint and Clippy                                                            |
| `pnpm format` / `pnpm format:check`    | Apply or check Prettier and rustfmt                                              |
| `pnpm test`                            | Run Vitest and workspace tests                                                   |
| `pnpm build`                           | Build the frontend in `dist/`                                                    |
| `pnpm build:desktop`                   | Build the desktop executable in `target/release/` without installers             |
| `cargo run -p rainy75rt-cli -- --help` | Show CLI help                                                                    |

## Layout

- `crates/rainy75rt-core/` — Tauri-independent library reserved for the protocol.
- `crates/rainy75rt-cli/` — diagnostic CLI entry point.
- `src-tauri/` — desktop entry point and Tauri configuration.
- `src/` — Svelte 5 frontend, Tailwind CSS and shadcn-svelte utilities.
- `messages/` — English (default) and Russian messages. Paraglide reads the
  optional `PARAGLIDE_LOCALE` local storage key on startup.
- `docs/protocol/` — reserved for future protocol documentation.
