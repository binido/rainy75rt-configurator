# Protocol Overview — WOB Devices

The legacy WOB驱动 application implements three HID protocol families behind
one shared WebHID transport layer (`app~5c551db8.a4721159.js`):

1. **Address-based** — used by Rainy 75 RT (`0x352F`, `0x3530`, `0x3531`) and
   Zen 65 RT (`0x343F`). Direct 32-bit addresses into keyboard flash/SRAM
   space, 1024-byte reports, custom framing with `0xBE`/`0xED`, CRC-16 on
   writes and responses.
2. **Command-ID based** — used by Rainy 98 (`0x3091` wired, `0x3098` wireless):
   256-byte reports, logical command IDs + parameter table (`cmd_key_code_1`,
   `cmd_rgb_config`, `cmd_macro_*`, etc.), same `0xBE`/`0xED` markers and
   checksum style.
3. **Packet-based** — used by standard Rainy 75 (`0x320F:0x5055`, report ID 4,
   `reportSize 0`) and the `0x3025` product: pre-defined command sequences
   (`AllDataCom`, `KeyMapCom`, `SetKeyMapCom`, `MacroDataCom`, `LightRGBCom`,
   etc.) with different semantics.

Rainy 75 RT belongs strictly to family 1. This research targets only family 1
(RT) in depth; other families are noted to avoid mixing features/addresses.

## Layered model

```
Application (Vue pages)
  → device module (per-PID config + methods, e.g. app~918758ea for 0x352F)
      → shared HID transport (module 33975)
          → WebHID sendReport / inputreport (reportId 0, 1024-byte reports)
              → HID interface 2 (Usage Page 0xFF60, Usage 0x61)
```

Key facts:

- All application-level commands are sent as one 1024-byte **Output Report**
  (`reportId 0`) with zero padding after the logical frame.
- Responses arrive as 1024-byte **Input Reports**; input report type is in
  byte 1 when byte 0 is `0xBE`.
- The transport queues commands and waits for the next `inputreport` event,
  accepting the first report that arrives within the timeout.
- Read/write data is requested by address + byte length; no request
  fragmentation is performed by the app (max RT read/write used is 256 bytes).
- Multi-byte fields: addresses and `uint16`/`uint32` data values are
  little-endian; the data-length field in request/response headers is
  big-endian (high byte first); frame total length fields are little-endian.
- Checksums: CRC-16/IBM (Modbus) over the frame prefix, stored little-endian
  immediately before `0xED`; control/read request frames carry no CRC.

## Frame types seen in family 1

| Direction     | Type byte                                                                                                 | Layout summary                                              | Observed?  |
| ------------- | --------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- | ---------- |
| Host → device | `0x00` heartbeat                                                                                          | `BE 00 05 00 ED`                                            | Confirmed  |
| Host → device | `0x02` save                                                                                               | `BE 02 05 00 ED`                                            | Documented |
| Host → device | `0x03` write                                                                                              | `BE 03 plenLE addrLE lenBE data CRC ED`                     | Documented |
| Host → device | `0x04` read                                                                                               | `BE 04 0B 00 addrLE lenBE ED`                               | Confirmed  |
| Host → device | `0xFE` calibration start/stop                                                                             | `BE FE 06 00 01/00 ED`                                      | Documented |
| Host → device | `0xC0` config switch                                                                                      | `BE C0 06 00 cfg ED`                                        | Documented |
| Host → device | `0xEE` reset profile / `0xEF` factory / `0xFF` reboot / `0xFC` DFU / `0x1D` serial / `0x74` update status | short `BE op ... ED`                                        | Documented |
| Device → host | `0x04` read response                                                                                      | 10-byte header + payload + CRC + `ED`                       | Confirmed  |
| Device → host | `0x01`                                                                                                    | accepted by read parser; not observed for RT                | Unknown    |
| Device → host | `0xFD` live telemetry                                                                                     | 4-byte header `BE FD lenLE` + 994-byte payload + CRC + `ED` | Confirmed  |
| Device → host | `0xC0` config-change notification                                                                         | parsed as `BE C0 06 00 ...`                                 | Documented |

## Supported model matrix (address-based family)

| PID                  | Keys | Key differences                                                                                                                                                                                                            |
| -------------------- | ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `0x352F` Rainy 75 RT | 81   | This device; fixed 4 switches; SOCD type 0; RT-Pro; no macros                                                                                                                                                              |
| `0x3530`             | 81   | Same RT methods/flags; firmware `J75rt/master/0.0.47.uf2`                                                                                                                                                                  |
| `0x3531`             | 81   | Same RT methods/flags; firmware `rainy75rtkr/master/0.0.52.uf2`                                                                                                                                                            |
| `0x343F` Zen 65 RT   | 67   | Stripped-down RT: 67 keys, SOCD type 1 with priority array, custom switch bodies (`key_body_custom1..4`, `switchSettingType 1`), advanced switches enabled (FTL/anti-disconnect/power-up auto-cal), 4 maps length 134 etc. |

Address map details for Rainy 75 RT are in [commands.md](commands.md).
