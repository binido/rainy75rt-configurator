# Rainy 75 RT Configurator Research

Clean-room reverse-engineering research into the WOBKEY Rainy 75 RT
(`0x36B0:0x352F`) and its web configurator at <https://wobwxe.com/>, carried
out on 2027-01-01 UTC. The goal is a precise, independently verified feature
and protocol specification that can be re-implemented without copying vendor
source code, assets, or secrets.

## Key top-level findings

- **Live site split.** `https://wobwxe.com/` currently serves **WOBHub 2.0.16**
  (Next.js, build tag `v=2.0.16-20261227`), a new driver/hub for newer products
  (Rainy75 V2, Wob Mouse, Rainy S1, GL68). It does **not** expose Rainy 75 RT
  configuration. The legacy configurator **WOB驱动 0.2.2** is still served at
  `https://wobwxe.com/legacy/index.html` and is the application that supports
  Rainy 75 RT. `site-config.js` points to `./legacy/index.html` as
  `legacyWebsiteUrl`.
- **Physical keyboard state.** The connected Rainy 75 RT runs firmware
  **v0.0.43** (`[43, 0, 0, 0]` at `0x800701E8`), has all keys on switch type
  `1` (万磁王, 3.375 mm), all keys in Normal mode, per-key RGB in dynamic mode
  (white), active profile index 1 named `Windows`, configs 3/4 disabled, and
  auto-calibration enabled. Latest firmware offered by the legacy configurator
  is 0.0.47 (0.0.53 NetBar variant).
- **Protocol.** Address-based protocol over vendor HID interface 2
  (`/dev/hidraw10`): Usage Page `0xFF60`, Usage `0x61`, Report ID `0`,
  1024-byte IN/OUT interrupt reports on a high-speed USB endpoint
  (`bInterval = 1`). Framing uses `0xBE` start and `0xED` end markers.
  Checksums are **CRC-16/IBM (Modbus)**: reflected polynomial `0xA001` (normal
  `0x8005`), init `0xFFFF`, stored **little-endian** after the payload.
- **Live telemetry.** Sending a heartbeat (`0x00`) starts a burst of up to 50
  telemetry reports of type `0xFD` (1001-byte logical frame) at ~25.25 Hz
  (~39.6 ms interval). Each frame carries 81 raw ADC readings and 81 key
  heights (µm). This is the live key-travel display used by the Key Tester; no
  special telemetry opcode is required beyond the heartbeat.
- **Feature corrections vs. the secondary analysis.** Rainy 75 RT has **no
  macros** (nav hidden, macro category hidden, no macro protocol methods), no
  custom switch profiles, only 4 fixed switch types, no SOCD priority modes,
  no logo/board lighting, no polling-rate control, and no FTL/anti-disconnect/
  power-up auto-calibration switches. The secondary document's `0xEE` command
  is "reset current profile" (not full factory reset); `0xEF` is factory
  recovery and `0xFF` is keyboard reboot.

## Confidence legend

Every finding carries one of these labels:

| Label        | Meaning                                                                                                                                       |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `Confirmed`  | Verified on the connected physical Rainy 75 RT (`0x36B0:0x352F`, `/dev/hidraw10`) or directly observed in live interaction with `wobwxe.com`. |
| `Documented` | Verified from the live legacy configurator bundles/UI (or a cited external source) but not exercised on hardware.                             |
| `Inferred`   | Reasoned deduction from observed code/behaviour, not directly established.                                                                    |
| `Unknown`    | Not yet established.                                                                                                                          |

For read-only safety, no write (`0x03`), save (`0x02`), factory reset (`0xEE`),
calibration (`0xFE`), DFU (`0xFC`) or reboot (`0xFF`) packet was ever sent to
the keyboard. All hardware observations come from sysfs/USB descriptors and
from heartbeat (`0x00`) plus read (`0x04`) commands to addresses verified in
the live configurator code.

## Methodology and tooling

1. **Static download.** The live root page, `site-config.js`, all 77 JS chunks
   (including lazy chunks derived from the webpack runtime), and the complete
   legacy app (index, runtime, 30 initial JS assets, 6 lazy JS chunks, 14 CSS
   files) were saved under the scratch directory outside the repository:
   `/home/binido/.config/orca/agy-sessions/ec7a4cd2966bf52ba5f62396df4e731f/brain/bdbe3bde-bf5e-4085-b23d-e1fa91ffb86d/scratch/wobwxe-research/`.
2. **REA reverse engineering.** `rea` v7.2.0
   (`/home/binido/.nvm/versions/node/v24.22.2/bin/rea`) was run on both the
   legacy-site directory and the live-site directory
   (`analyze-javascript-application ... --detail summary --evidence_output ...`).
   Evidence IDs, digests, and commands are recorded in
   [sources.md](sources.md). REA's application-graph summary and coverage
   limitations are cited where relevant; detailed behaviour was then read
   directly from the downloaded bundles in the scratch workspace.
3. **Orca built-in browser.** The live WOBHub page and the legacy connect page
   were opened, snapshotted, clicked, and screenshotted via the Orca CLI
   (`ELECTRON_RUN_AS_NODE=1 /usr/lib/electron45/electron
/usr/lib/orca-ide/resources/app.asar.unpacked/out/cli/index.js browser ...`).
   Both tabs opened for this research were closed after inspection.
4. **Hardware read-only probe.** A Python script using raw `/dev/hidraw10`
   sent only verified heartbeat (`0x00`) and read (`0x04`) frames, validated
   every response with standalone CRC-16/MODBUS code, and decoded all fields.
   Probe scripts and raw captures live in the scratch folder under `probe/`.
   Results are in [testing/hardware-results.md](testing/hardware-results.md).

## Document map

| Path                                                 | Contents                                                                                                                                                                            |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [sources.md](sources.md)                             | Live URLs, fetch date, hashes, REA Evidence IDs, secondary reference, probe artifacts.                                                                                              |
| [device-identification.md](device-identification.md) | VID/PID, variants, USB/HID descriptors, interface map, physical identity.                                                                                                           |
| [original-configurator.md](original-configurator.md) | WOBHub vs. legacy WOB驱动, versions, navigation, dialogs, states, error messages, Rainy 75 RT capability flags, changelog.                                                          |
| [feature-inventory.md](feature-inventory.md)         | Full feature catalog with IDs, parameters, units/ranges/steps/defaults, persistence, limitations, protocol refs, confidence.                                                        |
| [feature-matrix.md](feature-matrix.md)               | Feature status matrix across research, protocol, implementation, and test columns.                                                                                                  |
| [findings.md](findings.md)                           | Key discoveries, discrepancies corrected from the secondary document, verified vs. unverified facts.                                                                                |
| [limitations.md](limitations.md)                     | Unexplored features, legal/licensing observations, OS/WebHID/Orca constraints, firmware gaps.                                                                                       |
| [features/](features/)                               | Detailed specs: key mapping, Hall-effect performance, advanced modes, SOCD, RGB, macros (absent), profiles/config IO, calibration/switches, diagnostics/telemetry, system/firmware. |
| [protocol/](protocol/)                               | Transport, packet format, command opcode table, verified address map, checksums with captured test vectors, error handling.                                                         |
| [testing/](testing/)                                 | Read-only test procedures and the complete live hardware probe results.                                                                                                             |

## Clean-room boundaries

No vendor JavaScript, CSS, images, firmware binaries, or secrets were copied
into this repository. The config export/import passphrase present in the
legacy bundle is a vendor secret and is intentionally redacted everywhere in
these documents. Only observed behaviour, decoded data structures, protocol
framing, and original test captures from our own hardware are recorded here.
