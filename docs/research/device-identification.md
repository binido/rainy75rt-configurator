# Device Identification — Rainy 75 RT

## USB device (Confirmed, live `lsusb -v` / sysfs)

| Field               | Value                                                                                    |
| ------------------- | ---------------------------------------------------------------------------------------- |
| Vendor ID           | `0x36B0` (Wob Lab; decimal 14000, written as `14e3` in JS)                               |
| Product ID          | `0x352F` (decimal 13615)                                                                 |
| Manufacturer string | `Wob Lab`                                                                                |
| Product string      | `Rainy 75 RT` (HID name reads `Wob Lab Rainy 75 RT `)                                    |
| Serial string       | `20240728` (also `HID_UNIQ=20240728`)                                                    |
| `bcdUSB`            | 2.00, negotiated High Speed (480 Mbps)                                                   |
| `bcdDevice`         | 0.02                                                                                     |
| Configuration       | 1 configuration, 4 interfaces                                                            |
| Power               | Bus powered, MaxPower 500 mA, Remote Wakeup                                              |
| Linux nodes         | `/dev/hidraw8` (if0), `/dev/hidraw9` (if1), `/dev/hidraw10` (if2), `/dev/hidraw11` (if3) |
| Kernel driver       | `hid-generic` on all four interfaces                                                     |

### Interfaces and endpoints (Confirmed)

| Interface | Class / subclass / protocol        | HID report descriptor | Endpoint(s)                                       | Max packet  | `bInterval` |
| --------- | ---------------------------------- | --------------------- | ------------------------------------------------- | ----------- | ----------- |
| 0         | HID / Boot / Keyboard (`03/01/01`) | 61 bytes              | `0x81` EP1 IN interrupt                           | 64 B        | 1           |
| 1         | HID / none / none (`03/00/00`)     | 80 bytes              | `0x83` EP3 IN interrupt                           | 3 B         | 1           |
| 2         | HID / none / none (`03/00/00`)     | 36 bytes              | `0x82` EP2 IN interrupt, `0x03` EP3 OUT interrupt | 1024 B each | 1           |
| 3         | HID / Boot / Mouse (`03/01/02`)    | 50 bytes              | `0x84` EP4 IN interrupt                           | 3 B         | 1           |

Note: the `bInterval = 1` on a high-speed interrupt endpoint describes one
microframe (125 µs) service interval, i.e. up to 8 kHz polling opportunity.
No polling-rate command or UI setting exists for Rainy 75 RT (see
[limitations.md](limitations.md)); the effective report rate is not directly
measured under read-only constraints.

### Decoded HID report descriptors (Confirmed, sysfs `report_descriptor`)

**Interface 0 — boot keyboard (61 bytes)**

- Usage Page `0x01` (Generic Desktop), Usage `0x06` (Keyboard), Application
  collection.
- Input: 8 bits of keyboard modifiers (`0xE0..0xE7`), then 120 bits of key
  bitmap (`0x00..0x77`) — 128 input bits (16-byte keyboard report).
- Output: 5 LED bits on Usage Page `0x08` (`0x01..0x05`) + 3 padding bits.
- No Report ID item (unnumbered).

**Interface 1 — consumer control (80 bytes)**

- Usage Page `0x0C` (Consumer), Usage `0x01`, Application collection.
- 24 × 1-bit inputs for consumer usages (mute, volume, media transport,
  browser/launcher controls, etc.). 3-byte input report. No Report ID.

**Interface 2 — WOB vendor control interface, `/dev/hidraw10` (36 bytes)**

```
06 60 FF        Usage Page (0xFF60)
09 61           Usage (0x61)
A1 01           Collection (Application)
05 62           Usage Page (0xFF62)
19 00 2A FF 00  Usage Minimum 0x0000, Maximum 0x00FF
96 00 04        Report Count 1024
75 08           Report Size 8
81 02           Input (Data, Variable, Absolute)
05 63           Usage Page (0xFF63)
19 00 2A FF 00  Usage Minimum 0x0000, Maximum 0x00FF
96 00 04        Report Count 1024
75 08           Report Size 8
91 02           Output (Data, Variable, Absolute)
C0              End Collection
```

- Top-level Usage Page `0xFF60`, Usage `0x61`.
- 1024-byte **Input** report (Usage Page `0xFF62`) and 1024-byte **Output**
  report (Usage Page `0xFF63`), 8 bits per item.
- **Report ID 0** (unnumbered; descriptor has no Report ID item).
- On Linux `hidraw` and cross-platform `hidapi`, output writes must prepend
  Report ID `0x00` (1025 bytes total: `[0x00]` + 1024-byte report) so the host
  driver strips byte 0 and transmits the exact 1024-byte payload cleanly;
  omitting the leading `0x00` passes `0xBE` as the report number and can
  trigger USB disconnect/re-enumeration (confirmed independently on
  `/dev/hidraw4`). Input reads return 1024 raw bytes with no report-ID byte.

**Interface 3 — boot mouse (50 bytes)**

- Usage Page `0x01`, Usage `0x02` (Mouse), Application collection with
  pointer; 5 button bits, 3 padding, X/Y 8-bit signed relative axes.

### WebHID matching rules (Documented, legacy bundle)

The legacy app filters devices by `vendorId`/`productId`/`usagePage`/`usage`:

- `0x36B0` devices require `collections[0].usagePage == 0xFF60` and
  `collections[0].usage == 0x61` (interface 2).
- The standard Rainy 75 (`0x320F:0x5055`) uses `usagePage 0xFF1C`,
  `usage 0x92`, `reportId 4`, `reportSize 0`.

The home page accepts a device when the HID `productName` is used for display;
the app's reconciliation code matches productId and vendorId, and treats
`usage`/`usagePage` of `collections[0]` as the identifying collection.

## Product ID map in the live legacy configurator (Documented)

Ten device descriptors are defined. Vendor IDs are decimal in JS (`14e3` = 14000
= `0x36B0`; `12815` = `0x320F`).

| PID              | VID      | Config observed (keyboard length / type / protocol)                                                                                                                                                                 | Firmware path / latest                                                          | Notes (from live bundle)                                                                                                |
| ---------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `0x352F` (13615) | `0x36B0` | **Rainy 75 RT** — 81 keys, `deviceType 0`, address-based, `reportId 0`, `reportSize 1024`, `heartbeatGetType 0`                                                                                                     | `./firmware/rainy75rt/master/0.0.47.uf2`; latest 47; NetBar `0.0.53-netbar.uf2` | The device under test.                                                                                                  |
| `0x3530` (13616) | `0x36B0` | 81 keys, same RT methods/config flags as `0x352F`                                                                                                                                                                   | `./firmware/J75rt/master/0.0.47.uf2`; latest 47                                 | Secondary doc called this “Rainy 75 RT KR”, but live code's firmware path is `J75rt` (identity unverified on hardware). |
| `0x3531` (13617) | `0x36B0` | 81 keys, same RT methods/config flags                                                                                                                                                                               | `./firmware/rainy75rtkr/master/0.0.52.uf2`; latest 52                           | Live code's firmware path is `rainy75rtkr`; secondary doc called it “variant 3”. Possibly the actual KR SKU.            |
| `0x343F` (13375) | `0x36B0` | Zen 65 RT — 67 keys, `deviceType 0`, `SOCDSettingType 1`, `isHaveAdvancedSwitch true`, `switchSettingType 1`, custom switch slots                                                                                   | `./firmware/zen65rt/master/0.0.33.uf2`; latest 33                               | Source of addresses `key_map_cover_priority 0x800806A5` and `key_body_custom1..4 0x80070368..0x80070668`.               |
| `0x3091` (12433) | `0x36B0` | Rainy 98 (wired) — 100 keys, command-ID protocol, `reportSize 256`, `deviceUpdateMethod 1`, `isAllowedCal false`, `heartbeatGetType 1`                                                                              | `./firmware/Rainy98/core/0.0.31.bin`, `rx/0.0.13.bin`; latest 31                | Different protocol (command IDs), not address-based.                                                                    |
| `0x3098` (12440) | `0x36B0` | Rainy 98 (wireless) — same family as 0x3091                                                                                                                                                                         | same as Rainy 98                                                                | `heartbeatGetType 1`.                                                                                                   |
| `0x3099` (12441) | `0x36B0` | Rainy 98 Core DFU target                                                                                                                                                                                            | `0.0.31.bin`                                                                    | Listed among firmware download devices (`c9`).                                                                          |
| `0x3090` (12432) | `0x36B0` | Rainy 98 RX DFU target                                                                                                                                                                                              | `0.0.13.bin`                                                                    | Listed among firmware download devices.                                                                                 |
| `0x5055` (20565) | `0x320F` | Rainy 75 standard — 81 keys, `deviceType 1`, packet-based protocol, `reportId 4`, `reportSize 0`, `usagePage 0xFF1C`, `usage 0x92`, `RTProMode 0`, `performanceSettingNavsOpenList all false`, firmware UI disabled | —                                                                               | Different hardware platform (Evision VID); not compatible with RT protocol.                                             |
| `0x3025` (12325) | `0x36B0` | “New product” — 67 keys, `deviceType 1`, `reportId 0`, `reportSize 0`, 4 layers                                                                                                                                     | —                                                                               | Non-RT config; included for completeness.                                                                               |

Capability flags for `0x352F` versus the two other 81-key `0x36B0` RT
variants are identical in the observed snapshot except the firmware file path
and latest firmware number. The RT-family configs all share:
`navsOpenList [true,true,true,true,false,true]`, `featureOpenList
[true,false,false]`, `advancedFeatureOpenList [true,true,true]`,
`performanceSettingNavsOpenList [true,true,true,true]`,
`keyLightNavsOpenList [true,false,false,false]`, `firmwareOpenStatus
[true,false,false]`, `SOCDSettingType 0`, `RTProMode 1`,
`isHaveAdvancedSwitch false`, `switchSettingType 0`, `heartbeatGetType 0`,
`deviceUpdateMethod 0`, `isNeedSave true`, `FnFixedKeys
[0,13,28,43,62,71,73,78,79,80]`.

## Physical keyboard identity and baseline state (Confirmed live)

- HID identity: `Wob Lab Rainy 75 RT`, serial `20240728`, VID/PID
  `0x36B0:0x352F`.
- Firmware: **v0.0.43** — `0x800701E8` returned `2b 00 00 00` (`[43,0,0,0]`).
- Latest firmware advertised by legacy app: `0.0.47` for `0x352F`
  (`latestFirmwareNumber = 47`), so the app's update reminder triggers.
- Active profile: index **1** (`currentConfig[0] = 1`), name `Windows`.
  Profile names: `Mac`, `Windows`, `默认配置3`, `默认配置4`.
- Config 3 / 4 enable flags: disabled (`currentConfig[4]=0`, `[8]=0`).
- Switch body: all 81 keys = value `1` (万磁王 / TTC KOM, 3.375 mm travel).
- Performance: all keys Normal mode (`key_property = 0`), stored RT/RT-Pro
  defaults present (`key_press=50`, `key_return=30`, `key_topDead=1000`,
  `key_bottomDead=0`, `key_press_pro=1000`, `key_normalPress=1600`,
  `key_normalReturn=800`).
- Calibration: auto-calibration enabled (`auto_calib_enable = 1`); per-key
  calibration top/bottom values read successfully (`top_value` ~30.3k–31.4k,
  `bot_value` ~17.4k–21.1k raw ADC counts).
- Lighting: `key_dynamic = [85,144,255,30,26]` (pattern option 21 = RGB跑马,
  H=144, S=255, V=30, speed=26); `key_RgbMode` all `0` (dynamic);
  `key_Rgb` all `255,255,255`; public flags `[1,1,1,1,0,0,0,0,1]` (all
  indicator switches on, sleep timeout 0); `tactile_light = 0`.
- Advanced keys: `key_bind_mode` all `0`; `key_map_cover` all `1000` (empty);
  slot 0 of `bind_key_setting` contains default/placeholder data (see
  [testing/hardware-results.md](testing/hardware-results.md)).
- Physical key layout order is the 81-key compact 75% layout evidenced by the
  live `key_map` read: row 0 `Esc F1..F12 Del Home`, row 1 `` ` 1..0 - =
Backspace End ``, row 2 `Tab Q..P [ ] \ PgUp`, row 3 `Caps A..L ; ' Enter
PgDn`, row 4 `LShift Z..M , . / RShift ↑`, row 5 `LCtrl LWin LAlt Space Fn`,
  row 6 `RCtrl ← ↓ →` (see index table in
  [testing/hardware-results.md](testing/hardware-results.md)).

## Not verified on hardware

- Commands `0x02`, `0x03`, `0xEE`, `0xEF`, `0xFC`, `0xFE`, `0xFF`, `0x1D`,
  `0x74`, `0xC0` were not sent (prohibited by the read-only rule).
- `0x3530` / `0x3531` physical identity, and the exact commercial names of
  those variants, are not verified against hardware.
