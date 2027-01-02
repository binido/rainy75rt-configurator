# User Guide, Safety & Troubleshooting — Rainy 75 RT Configurator

This guide covers platform setup, safe hardware operation, CLI workflows, and
troubleshooting for the independent, open-source **Rainy 75 RT Configurator**.

## Supported Hardware & Platform Validation Matrix

This configurator is strictly scoped to the **WOBKEY Rainy 75 RT**
(`VID 0x36B0`, `PID 0x352F`, vendor HID interface 2 `0xFF60:0x0061`).

| Target                       | Build & Mock Tests | Physical Hardware Validation          | Notes                                                                         |
| ---------------------------- | ------------------ | ------------------------------------- | ----------------------------------------------------------------------------- |
| Linux x86_64 (`36B0:352F`)   | Verified           | **Verified** (`v0.0.43` -> `v0.0.47`) | Full read/write, telemetry, calibration, reboot, DFU flash, 0 USB disconnects |
| Windows x86_64 (`36B0:352F`) | CI workflow        | **Not yet verified**                  | Compiles & passes mock tests; real Windows HID testing still needed           |
| macOS ARM64/x86_64           | CI workflow        | **Not yet verified**                  | Compiles & passes mock tests; real macOS IOHID testing still needed           |
| Secondary PIDs `3530`/`3531` | Unsupported        | **Not tested**                        | Intentionally excluded until physical devices are verified                    |

Do not assume compatibility with standard Rainy 75 (`0x320F:0x5055`), Rainy 98,
or Zen 65 RT — those models use different HID protocols and memory layouts.

---

## Platform Setup

### Linux (`hidraw` Permissions)

Non-root desktop access to `/dev/hidraw*` requires a udev rule for `36b0:352f`.
The Linux `.deb`, `.rpm`, and Arch `pacman` packages install this rule
automatically. For manual installs or development builds, install
[packaging/linux/99-rainy75rt.rules](../packaging/linux/99-rainy75rt.rules):

```sh
sudo cp packaging/linux/99-rainy75rt.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Unplug the keyboard and plug it back in. `TAG+="uaccess"` grants seat-local
access automatically on modern systemd distributions (Arch, CachyOS, Fedora,
Ubuntu, Debian), while `GROUP="plugdev"` preserves compatibility for
group-managed setups.

### Windows

- Close any Chromium/Edge browser tab connected to `wobwxe.com` and any vendor
  driver before launching the configurator so the HID handle is not locked by
  another process.
- Windows physical hardware validation is pending — please report issues with
  the output of `rainy75rt-cli diagnose --json`.

### macOS

- On first launch, grant **Input Monitoring** permission to
  `Rainy 75 RT Configurator` (or your terminal for `rainy75rt-cli`) in
  **System Settings > Privacy & Security > Input Monitoring**, then restart the
  application.
- macOS physical hardware validation is pending — please report issues with the
  output of `rainy75rt-cli diagnose --json`.

---

## Safety Guide

### 1. RAM Edits vs. Flash Persistence (`Save to Flash`)

- Most configuration edits (`Key Mapping`, `Hall Effect`, `Advanced Keys`,
  `RGB Lighting`, `Switch Bodies`, profile names) write to keyboard **RAM**
  first (`0x03`) and are immediately verified via readback (`0x04`).
- Click **Save to flash** (or run `rainy75rt-cli save`) to commit RAM changes
  to flash (`0x02`). Unsaved RAM edits are discarded on power loss, profile
  switch, or keyboard reboot (`0xFF`).
- Firmware `v0.0.43` does not send an HID acknowledgement packet for `0x02`
  Save; the configurator transmits `0x02` exactly once, waits for flash settle,
  and checks keyboard liveness via a readback query.

### 2. Backups Before Major Changes

- Export an open, unencrypted schema v2 JSON backup from **System > Export
  backup**, **Profiles & I/O**, or `rainy75rt-cli backup --out backup.json`
  before major remaps or calibration changes.
- Selective configuration import automatically captures a pre-import backup
  and offers a one-click **Undo** button.

### 3. RGB Brightness > 10 Warning

- Brightness values above `10` (scale `0..40`) can draw enough current to cause
  USB brownouts or disconnects on unpowered hubs or weak ports. The UI requires
  explicit confirmation before applying values above `10`.

### 4. Manual Hall-Effect Calibration (`0xFE`) & Offline Recovery

- Before starting manual calibration, confirm the configured switch types in
  **Tester & Switches > Switch Bodies** match the physical switches installed
  on the keyboard.
- During manual calibration, press each key you want to calibrate fully to
  bottom-out until it turns green (`> 7000` raw ADC span). Only keys that pass
  the span check overwrite stored `top_value`/`bot_value` endpoints; untouched
  keys retain their existing bounds.
- After applying calibration, a one-click **Restore previous calibration**
  banner remains available in the Diagnostics tab to revert the write.
- **Hardware offline recovery (firmware >= v0.0.33)** if keys ever behave
  erratically:
  1. Unplug USB.
  2. Hold **C** while plugging USB back in (backlight turns red).
  3. Press every key fully to bottom-out until it turns green.
  4. Press **F + N + S** together to save and exit.

### 5. Guarded Firmware Updates (`0xFC` DFU) & Locked Reset Commands

- **Firmware updates are irreversible**: WOBKEY does not host older rollback
  `.uf2` files (for example, `0.0.43.uf2` returns HTTP 404). No proprietary
  vendor `.uf2` binaries are bundled or automatically downloaded — download the
  official `.uf2` file from WOBKEY yourself and choose it locally.
- **Strict pre-flash checks**: before touching `0xFC`, the configurator verifies
  UF2 structure, family ID `0x0B4D5075`, app flash bounds
  `0x80040000..=0x8006FFFF`, embedded USB `36B0:352F` descriptor, Standard
  (`"Rainy 75 RT "`) vs. NetBar (`"Rainy-75 RT "`) edition match, and known
  official SHA-256 (blocking unverified hashes by default because TinyUF2 does
  not verify cryptographic signatures).
- **Platform gate & full pre-flash backup**: active `0xFC` + `RainyDLD` flashing
  is enabled **only on Linux** (hardware-verified `v0.0.43 -> v0.0.47`) and
  automatically writes a complete schema v3 backup (all `0x8007xxxx` globals +
  all enabled profiles) directly to disk first. On Windows and macOS, active
  flashing stays disabled until verified on physical hardware, while local
  `.uf2` validation and full backups remain available.
- **Locked destructive resets**: two reset commands remain disabled until
  separately authorized:
  - `0xEE` — Reset current profile
  - `0xEF` — Factory recovery

---

## Standalone CLI Quick Reference

`rainy75rt-cli` runs independently of the desktop UI using `rainy75rt-core`:

```sh
rainy75rt-cli detect                       # Find Rainy 75 RT vendor HID interface
rainy75rt-cli info                         # USB identity, MCU serial (0x1D), firmware, active profile
rainy75rt-cli diagnose --telemetry         # Non-destructive health check + live telemetry sample
rainy75rt-cli read-config --all            # Dump all 81 keys and full configuration
rainy75rt-cli backup --out backup.json        # Save active-profile schema v2 JSON backup
rainy75rt-cli full-backup --out full.json     # Save complete schema v3 backup (all profiles + calibration)
rainy75rt-cli verify-uf2 --file 0.0.47.uf2    # Strictly validate a local .uf2 file offline
rainy75rt-cli flash-firmware --file 0.0.47.uf2 --backup pre.json --yes  # Linux-only guarded DFU update
rainy75rt-cli telemetry --frames 20           # Stream ~25 Hz live key depth
rainy75rt-cli calibrate --duration 15      # Dry-run ~83 Hz calibration (add --apply to write)
rainy75rt-cli save                         # Commit RAM edits to flash (0x02)
rainy75rt-cli reboot --yes                 # Reboot keyboard MCU (0xFF)
```

Most commands accept `--json` for scripts and bug reports.

---

## Troubleshooting

### Keyboard is not detected

1. Confirm the keyboard is connected directly via USB data cable (some
   charge-only cables lack USB data lines).
2. Close any browser tab open on `wobwxe.com` or other HID utilities.
3. Run `rainy75rt-cli detect --json` to inspect whether interface 2
   (`36b0:352f`, `0xFF60:0x0061`) is visible to the OS.

### Permission denied when connecting

- **Linux:** verify `/etc/udev/rules.d/99-rainy75rt.rules` (or
  `/lib/udev/rules.d/99-rainy75rt.rules`) is installed, reload udev, and replug
  the keyboard. Verify permissions with `ls -l /dev/hidraw*` and
  `getfacl /dev/hidraw*`.
- **macOS:** enable **Input Monitoring** in System Settings and restart.
- **Windows:** close competing browser WebHID tabs or vendor software holding
  exclusive access.

### Save to flash or Reboot button is disabled

Firmware `v0.0.43` cancels the `0xFE` calibration stream if a `0x00` heartbeat
arrives, and active telemetry/calibration streams must not race with flash
commits or MCU resets. Stop **Key Tester** or finish/cancel **Manual
Calibration** first; the buttons re-enable immediately.

### Verifying Release Checksums

Before installing a downloaded release bundle or CLI archive, verify its
SHA-256 hash against `SHA256SUMS.txt` from the same release:

```sh
sha256sum --ignore-missing -c SHA256SUMS.txt
```
