# Sources and Evidence

Fetch date: **2027-01-01** (local timezone +04; `date -u` = 2027-01-01
13:27 UTC). Assets were downloaded directly from `wobwxe.com` (Tencent COS
origin) with `curl`. The HTTP `Last-Modified` headers reported
`Sun, 27 Dec 2026 08:44:09 GMT` for `/` and `Sat, 14 Nov 2026 08:33:22 GMT`
for `/legacy/index.html`.

## Live URLs

| URL                                                   | Role                                                                                                                        | Result                 |
| ----------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------- |
| `https://wobwxe.com/`                                 | Current root, WOBHub 2.0.16 (Next.js)                                                                                       | HTTP 200, 30,815 bytes |
| `https://wobwxe.com/site-config.js?v=2.0.16-20261227` | Site config / legacy URL / offline downloads                                                                                | HTTP 200               |
| `https://wobwxe.com/legacy/index.html`                | Legacy configurator WOB驱动 0.2.2 (Vue 2 SPA)                                                                               | HTTP 200, 10,419 bytes |
| `https://wobwxe.com/legacy/js/...`                    | 30 script assets from legacy index + 6 lazy chunks (`12`, `458`, `550`, `827`, `916`, `953`) from `runtime-app.cffc18f7.js` | HTTP 200               |
| `https://wobwxe.com/_next/static/...`                 | 12 initial script chunks + 65 lazy chunks + 14 CSS files (WOBHub)                                                           | HTTP 200               |

The legacy app registers a service worker (`./service-worker.js`); its update
prompt and asset hashes differ from the secondary document's 2026-02 snapshot.

## Artifact digests (SHA-256)

Scratch root:
`/home/binido/.config/orca/agy-sessions/ec7a4cd2966bf52ba5f62396df4e731f/brain/bdbe3bde-bf5e-4085-b23d-e1fa91ffb86d/scratch/wobwxe-research/`

| File                                                                                                         | SHA-256                                                            |
| ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `legacy-site/index.html`                                                                                     | `773696d195708476ee0d66b3288631a1848c1772e14144fdd9ee04dd7c955ad3` |
| `legacy-site/js/runtime-app.cffc18f7.js`                                                                     | `d2752139eb5f891850f87e224b202ddbdc7543597d6342ee44c3f2fd2a320474` |
| `legacy-site/js/app~5c551db8.a4721159.js` (core, CRC, HID transport, keycodes, devices)                      | `d6e20b08b08f4d189b4646cbd8c299978b5a78c0f79a106388eb08199d8c2003` |
| `legacy-site/js/app~918758ea.7850b4b2.js` (Rainy 75 standard + Rainy 75 RT `0x352F` config/methods)          | `0d6b75a7bfd70f82f14f8257b27c47590546a85931995f438be7e877d7db237c` |
| `legacy-site/js/app~9f41190c.3b0de032.js` (light, performance, calibration, switch, other settings, update)  | `9f75001713b22973472f2f88f77263e4fc28ecd90c319a64efd9ca7b2987e9ad` |
| `legacy-site/js/app~648002f7.429d224b.js` (home/main page, telemetry parser, advanced keys, firmware dialog) | `6d16e54344b03d0eb6719d64a10bddddb510d5fb9d74c65c80ede69325eb1b7a` |
| `legacy-site/js/app~c3373795.4c0bc85a.js` (app shell, driver & firmware changelogs, calibration curve data)  | `542c4d25fd5a710756349b7e6d4252520b1dd8d6f4c3823fa955137f2adab277` |
| `legacy-site/js/550.a4799022.js` (lazy: main device page, key-tester heartbeat, export/import)               | `ed303d89d0df238983b5b73b06dcfb4e8a1d514e6849473f658e873a9fc55f3a` |
| `live-site/index.html`                                                                                       | `7eaa75490976eb30fe68969f9223f95e1e75ece58d65b388437fac8896814e35` |
| `live-site/site-config.js`                                                                                   | `c4d5308b0ec3362a39433b8eed1bc8d5cd1bd537e91054051f34406c4807bb53` |
| `live-site/_next/static/chunks/webpack-a0f9e2c457d6d446.js`                                                  | `b241372f7f6bb40d3b6edcf76c6e71df44b261caa3b9c4fe4b14031683572619` |
| `live-site/_next/static/chunks/app/page-257dac1df0c97cfb.js`                                                 | `f8a946206b30ac1f8225cc4512e868b986cfaf66efeec1da29bf4e0bb40c04be` |
| `live-site/_next/static/chunks/2234-ac82a613b2453869.js`                                                     | `2e97c56d58d6159e35aef3042b6cb26cc81c6707bfff9dd0c1467585105248d0` |

Full legacy hash list: scratch `legacy-hashes.txt`; live hash list:
`live-hashes.txt`. Downloads: `legacy-site/` (36 JS files, ~2.4 MB),
`live-site/` (77 JS chunks + CSS, ~1.7 MB).

## REA tool invocations and Evidence IDs

REA version: **7.2.0** (`rea` CLI at
`/home/binido/.nvm/versions/node/v24.22.2/bin/rea`). Skill guidance read:
`/home/binido/.agents/skills/reverse-engineer-anything/SKILL.md` and
`references/javascript-applications.md`.

### Legacy configurator (`legacy-site/`)

```bash
rea analyze-javascript-application \
  /home/binido/.config/orca/agy-sessions/ec7a4cd2966bf52ba5f62396df4e731f/brain/bdbe3bde-bf5e-4085-b23d-e1fa91ffb86d/scratch/wobwxe-research/legacy-site \
  --detail summary \
  --evidence_output /home/binido/.config/orca/agy-sessions/ec7a4cd2966bf52ba5f62396df4e731f/brain/bdbe3bde-bf5e-4085-b23d-e1fa91ffb86d/scratch/wobwxe-research/rea-legacy-evidence.json
```

- Summary Evidence ID: `ev_d1e07ad9307ad5bb83239604259036acd83259c8e755f51b38e6e3cb03e6aa17`
- Parent application Evidence ID: `ev_dd5e10bd339fbee101975c3db8ea62a69c8715af094a57de5bfa7bc863802823`
- Subject artifact SHA-256 (directory): `680fc2f6bd4831533c9f6676e64c58f43e02d110cc8ae971a398a1099be3187c`
- Coverage: `complete-within-view`, examined 1110 / 1110, view exhausted.
- Recorded limitations (from REA summary): semantic alias-selection budget
  (512 additional selector states); semantic node/unknown retention ceilings
  (100,000 each); graph coverage partial; `chunk-vendors~c7cbfa4b...` hit an
  analysis resource constraint; static analysis does not execute the app.
- Full evidence JSON: scratch `rea-legacy-evidence.json` (~232 MB); summary:
  `rea-legacy-summary.json`.

### Live WOBHub (`live-site/`)

```bash
rea analyze-javascript-application \
  .../scratch/wobwxe-research/live-site \
  --detail summary \
  --evidence_output .../scratch/wobwxe-research/rea-live-evidence.json
```

- Summary Evidence ID: `ev_c9a0610005ad75431d04b8cb1851d38cd6d79a75ed53976d4399ebc1af175836`
- Parent application Evidence ID: `ev_d99f4540fe705fa60906049441b54638718dff3e219e6588e4ca34b5cea79807`
- Subject artifact SHA-256 (directory): `53ba7dbcd63384e449f0093a83acc100a7da0e428b98c991f26c67d9a9128678`
- Coverage: `complete-within-view`, examined 849 / 849.
- Same static-analysis limitation classes (alias/semantic budget, partial
  graph, inert parsing).
- Full evidence JSON: scratch `rea-live-evidence.json` (~218 MB); summary:
  `rea-live-summary.json`.

Additional reading of the bundles was done with local `prettier --parser
babel` formatting into scratch `pretty/` (not the repository), targeted
`grep`/`node` evaluation of data literals (device capability records, keycode
map, light-list constants), and Python decoding of captured probe frames.

## Orca built-in browser

CLI invocation used (shim workaround):

```bash
ELECTRON_RUN_AS_NODE=1 /usr/lib/electron45/electron \
  /usr/lib/orca-ide/resources/app.asar.unpacked/out/cli/index.js browser <cmd>
```

Observed live:

- Root tab: `WOBHub — https://wobwxe.com/` — connect screen (“请连接您的设备”,
  wired/2.4G only, no Bluetooth), help toast, demo mode listing Rainy75 V2 and
  Wob Mouse, configuration-solution/cloud page, language menu
  (中文/English/한국어/日本語), theme & wallpaper dialog.
- Legacy tab: `WOB驱动 — https://wobwxe.com/legacy/index.html` — connect
  screen with “授权并连接设备”, language selector, ICP link
  `赣ICP备2024040482号`.
- Screenshots: scratch `screenshots/wobhub-home.png`,
  `screenshots/legacy-connect.png`. Tabs were closed after inspection (no
  WebHID permission was ever granted to the browser; no device command was
  issued from the browser).

## Secondary reference

- `wob-driver-analysis.md` (from `scholzri/rainy75-zmk`, saved at
  `/home/binido/.config/orca/agy-sessions/ec7a4cd2966bf52ba5f62396df4e731f/brain/bdbe3bde-bf5e-4085-b23d-e1fa91ffb86d/scratch/wob-driver-analysis.md`,
  dated 2026-02-17). Treated only as a hypothesis list. Several claims were
  corrected — see [findings.md](findings.md).

## Hardware probe artifacts

All in scratch `probe/` (outside the repository):

| File                                           | Description                                                                                                         |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `readonly_probe.py`                            | Initial read-only probe (heartbeat + 25 reads). Strictly enforces only opcodes `0x00` and `0x04`.                   |
| `probe-results.json`                           | Initial capture (partial due to interleaved telemetry).                                                             |
| `readonly_probe2.py`                           | Improved probe capturing all frames per read and full-frame telemetry sample.                                       |
| `probe2.json`                                  | Complete raw capture: 25 read responses, heartbeat telemetry sample, timing evidence.                               |
| `heartbeat_timing.py`, `heartbeat-timing.json` | Heartbeat-only timing measurements (40 frames / 1.6 s; 50 frames per heartbeat; ~39.6 ms interval; all CRCs valid). |
| `telemetry-frame.bin`                          | One full 1024-byte `0xFD` telemetry report for decoding.                                                            |

Device access: `/dev/hidraw10` (`/sys/class/hidraw/hidraw10` reports
`HID_ID=0003:000036B0:0000352F`, `HID_NAME=Wob Lab Rainy 75 RT`,
`HID_UNIQ=20240728`, `HID_PHYS=usb-0000:00:14.0-10.3/input2`).
