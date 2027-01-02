# Packet Format — Address-Based Protocol (Rainy 75 RT)

All frames use `0xBE` as start marker and `0xED` as end marker. Output reports
are zero-padded to 1024 bytes after the logical frame; input reports are also
1024 bytes with zero padding after `0xED`.

## Endianness summary

| Field                                                      | Endianness                         |
| ---------------------------------------------------------- | ---------------------------------- |
| Frame total length (`plen`, bytes 2–3)                     | **little-endian** (`lo, hi`)       |
| 32-bit flash/SRAM address (bytes 4–7)                      | **little-endian** (`addr0..addr3`) |
| Payload data length in request/response header (bytes 8–9) | **big-endian** (`hi, lo`)          |
| CRC-16 value before `0xED`                                 | **little-endian** (`crcLo, crcHi`) |
| Multi-byte data fields (`uint16`, `uint32`) in payload     | **little-endian**                  |
| Telemetry (`0xFD`) header total length (bytes 2–3)         | **little-endian**                  |

## Host → device frames

### Read (`0x04`) — Confirmed

Logical frame: **11 bytes**, no CRC, zero-padded to 1024 for transmission.

```
offset:  0    1    2    3    4    5    6    7    8    9    10
bytes:  BE   04   0B   00  a0   a1   a2   a3   lh   ll    ED
```

- `0x0B 0x00` = total frame length 11, little-endian.
- `a0..a3` = address little-endian.
- `lh ll` = requested data length, big-endian 16-bit.
- Example (firmware version, addr `0x800701E8`, len 4):
  `be 04 0b 00 e8 01 07 80 00 04 ed` + 1013 zero bytes.
- Example (`key_map`, addr `0x80080144`, len 162):
  `be 04 0b 00 44 01 08 80 00 a2 ed` + 1013 zero bytes.

No checksum is present in read requests; the device responds regardless.

### Write (`0x03`) — Confirmed

Logical frame: **`13 + a` bytes**, where `a` = data length, zero-padded to
1024 for transmission.

```
offset:  0   1    2    3    4..7    8    9   10..(10+a-1)  (10+a) (11+a) (12+a)
bytes:  BE  03  plLo plHi  addrLE  lenHi lenLo  data[0..a-1]  crcLo  crcHi   ED
```

- `plen = 13 + a`, little-endian at bytes 2–3.
- `addrLE` = address little-endian.
- `lenHi lenLo` = data length big-endian (same encoding as read request).
- `data` = raw payload bytes.
- `crc` = CRC-16/IBM (Modbus) over bytes `0..(10+a-1)` = header 10 bytes +
  `a` data bytes = `plen - 3` bytes; stored little-endian at `plen-3` (low)
  and `plen-2` (high).
- `ED` at `plen-1`.
- Confirmed live examples (firmware v0.0.43, 2027-01-01):
  - Write `light_h` (`0x80080B79`) = `145` (`0x91`):
    `be 03 0e 00 79 0b 08 80 00 01 91 39 20 ed` (CRC `0x2039`, stored `39 20`),
    padded with zeros to 1024 bytes.
  - Restore `light_h` (`0x80080B79`) = `144` (`0x90`):
    `be 03 0e 00 79 0b 08 80 00 01 90 f8 e0 ed` (CRC `0xE0F8`, stored `F8 E0`),
    padded with zeros to 1024 bytes.
- Confirmed write acknowledgement: the keyboard responds with a 5-byte short
  ack frame `BE 03 05 00 ED` zero-padded to 1024 bytes (no CRC). RAM updates
  immediately and is readable back via `0x04`.

### Short control/command frames — Confirmed (except reset `0xEE`/`0xEF`)

Logical frames shorter than 11 bytes; no CRC. Transport pads all to 1024 bytes
(`reportSize = 1024`).

| Command                      | Logical frame (bytes) | Notes                                                                                                                                           |
| ---------------------------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Heartbeat `0x00`             | `BE 00 05 00 ED`      | Confirmed; response is `0xFD` telemetry burst                                                                                                   |
| Save `0x02`                  | `BE 02 05 00 ED`      | Confirmed on v0.0.43: emits **no** HID ack frame; legacy `toSave()` ignores `send()` return and returns true                                    |
| Firmware status `0x74`       | `BE 74 05 00 ED`      | Confirmed on v0.0.43 Standard retail firmware: emits no reply within 200 ms (`isNetBar = false`)                                                |
| Serial `0x1D`                | `BE 1D 05 00 ED`      | Confirmed on v0.0.43: responds in ~0.4 ms with 21-byte frame `BE 1D 15 00 <16 bytes> ED` (no CRC)                                               |
| Calibration start `0xFE`     | `BE FE 06 00 01 ED`   | Confirmed on v0.0.43: starts autonomous ~83.3 Hz (~12 ms) 979-byte `0xFD` stream; do not send `0x00` while active                               |
| Calibration stop `0xFE`      | `BE FE 06 00 00 ED`   | Confirmed on v0.0.43: stops 979-byte `0xFD` stream immediately with 0 stray frames and 0 USB disconnects                                        |
| Config switch `0xC0`         | `BE C0 06 00 cfg ED`  | Confirmed on v0.0.43: `cfg` = 0..3; echoes `BE C0 06 00 cfg ED` after ~219 ms with no USB disconnect                                            |
| Reset current profile `0xEE` | `BE EE 05 00 ED`      | app waits 1 s then reload                                                                                                                       |
| Factory recovery `0xEF`      | `BE EF 05 00 ED`      | app waits 1 s then reload                                                                                                                       |
| Reboot `0xFF`                | `BE FF 05 00 ED`      | Confirmed on v0.0.43: no HID ack emitted; MCU resets USB at ~236 ms and re-enumerates at ~2.2–2.3 s                                             |
| Enter DFU `0xFC`             | `BE FC 05 00 ED`      | Confirmed on v0.0.43: no HID ack; USB disconnects ~1.5 s and re-enumerates as `34B7:1001` (`Wob FIBO_75`, TinyUF2 0.9.0, `RainyDLD` vfat drive) |

## Device → host frames

### Write acknowledgement (`0x03`) — Confirmed

Logical frame length `plen = 5`, no CRC, zero-padded to 1024 bytes:

```
offset:  0   1   2   3   4
bytes:  BE  03  05  00  ED  (+1019 zero bytes)
```

- Confirmed on physical Rainy 75 RT (v0.0.43) for single-byte, 2-byte keymap,
  85-byte LED mode, and 255-byte per-key RGB writes.
- Bytes `5..1023` are all zero (`nonzero_tail_count = 0`).

### Read response (`0x04`) — Confirmed on 25 addresses

Logical frame length `plen = 13 + a`; padded to 1024.

```
offset:  0   1    2    3    4..7    8    9   10..(10+a-1)  (10+a) (11+a) (12+a)
bytes:  BE  04  plLo plHi  addrLE  lenHi lenLo  payload[0..a-1] crcLo crcHi  ED
```

- Header is 10 bytes: `BE`, type `04`, `plen` LE, echoed address LE (4 B),
  echoed data length BE (2 B).
- Payload starts at offset 10, length `a = plen - 13`.
- CRC-16/Modbus over bytes `0..plen-4` (`plen - 3` bytes), stored little-endian
  at `plen-3..plen-2`.
- `ED` at `plen-1`.
- Bytes `plen..1023` are zero (confirmed for all 25 live responses).
- Response type `0x01` is also accepted by the app parser (`a[1] === 1 || 4`)
  but was not observed for RT reads (Unknown when used).

Live example — firmware version read (`0x800701E8`, len 4), `plen = 17`:

```
be 04 11 00 e8 01 07 80 00 04 2b 00 00 00 97 21 ed  (+1007 zero bytes)
                                      └ payload ┘ └CRC┘ ED
```

CRC over the 14 bytes `be..2b 00 00 00` = `0x2197` stored `97 21`.

Live example — currentConfig read (`0x800701F0`, len 12), `plen = 25`:

```
be 04 19 00 f0 01 07 80 00 0c 01 00 00 00 00 00 00 00 00 00 00 00 98 89 ed
```

CRC = `0x8998`, stored `98 89`.

### Telemetry frame (`0xFD`) — Confirmed

Logical frame length `plen = 1001`; padded to 1024. Header is only **4 bytes**
(different from `0x04` responses):

```
offset:  0   1    2    3    4..997         998   999   1000
bytes:  BE  FD  E9   03   payload[994]     crcLo crcHi ED
```

- `E9 03` = 1001 little-endian.
- Payload layout is described in
  [../features/diagnostics-and-telemetry.md](../features/diagnostics-and-telemetry.md):
  - bytes 4..165: 81 × `uint16 LE` raw key ADC values
  - bytes 166..327: 81 × `uint16 LE` key heights in µm
  - bytes 328..997: 4 more 81-value arrays + 11 trailing values (purpose
    partially unknown; app ignores them).
- CRC-16/Modbus over bytes `0..997` (998 bytes), stored LE at 998–999; `ED`
  at 1000. Example captured CRC `0x45FE` → bytes `FE 45`; another frame
  `0xE68F` → `8F E6`.
- `plen = 979` variant (`D3 03`, **Confirmed on v0.0.43** during `0xFE 01`
  manual calibration at ~83.3 Hz / ~12 ms): 4-byte header `BE FD D3 03` +
  972-byte payload (`6 × 81` `uint16 LE` raw ADC samples averaged per key) +
  2-byte CRC-16/MODBUS LE at offsets 976–977 + `0xED` at offset 978
  (`nonzero_tail = 0`; live captured CRC `0xBED8` -> `D8 BE`).

### Hardware serial response (`0x1D`) — Confirmed

Logical frame length `plen = 21` (`0x15 0x00`), no CRC, zero-padded to 1024 bytes:

```
offset:  0   1   2   3   4..19              20
bytes:  BE  1D  15  00  serial_bytes[16]   ED  (+1003 zero bytes)
```

- Confirmed on physical Rainy 75 RT (v0.0.43, 0.36 ms):
  `be 1d 15 00 d9 49 d4 44 56 8a f4 c4 0b 6d 60 3c 9c fc 7a 7d ed` ->
  `d949d444568af4c40b6d603c9cfc7a7d`.

### Config-change notification / switch ack (`0xC0`) — Confirmed

Logical frame length `plen = 6`, no CRC, zero-padded to 1024 bytes:

```
offset:  0   1   2   3   4    5
bytes:  BE  C0  06  00  cfg  ED  (+1018 zero bytes)
```

- Confirmed on physical Rainy 75 RT (v0.0.43) when switching profiles via host
  `0xC0`: keyboard echoes `BE C0 06 00 cfg ED` after ~219 ms (`nonzero_tail = 0`)
  with no USB disconnect, and immediately serves the target profile's
  `0x8008xxxx` regions on subsequent reads.
- Input handler for `heartbeatGetType = 0` checks `t[0] == 0xBE && t[1] == 0xC0
&& t[2] == 0x06 && t[3] == 0x00` and reads `t[4]` as the active profile index.
  For `heartbeatGetType = 1` devices the handler uses `t[3]` instead.
