# Checksums — Exact Algorithm and Hardware Test Vectors

## Algorithm

**CRC-16/IBM (also known as CRC-16/ARC or CRC-16/MODBUS reflected):**

| Parameter           | Value                                   |
| ------------------- | --------------------------------------- |
| Width               | 16 bits                                 |
| Polynomial          | `0x8005` normal; **`0xA001` reflected** |
| Initial value       | `0xFFFF`                                |
| Input reflection    | Yes (LSB-first)                         |
| Output reflection   | Yes (result used as-is reflected)       |
| Final XOR           | `0x0000`                                |
| Check (“123456789”) | **`0x4B37`**                            |

Reference byte-wise implementation (clean-room description; the vendor's
table-driven JS produces identical results):

```
crc = 0xFFFF
for each byte b in data:
    crc ^= b
    repeat 8 times:
        if crc & 1: crc = (crc >> 1) ^ 0xA001
        else:       crc = crc >> 1
return crc & 0xFFFF
```

Vendor bundle behaviour (`app~5c551db8.a4721159.js`, module 69007): a
precomputed 256-entry reflected-polynomial table is used:

```
o   = (crc & 0xFF) ^ byte
crc = (crc >> 8) ^ table[o]
```

with init `0xFFFF`. Its table begins `[0x0000, 0xC0C1, 0xC181, 0x0140, …]`
and is identical to the standard CRC-16/MODBUS table (verified: generated
table[1] = `0xC0C1`, table[2] = `0xC181`; both implementations return
`0x4B37` for `"123456789"`).

### Where CRC is used and byte order

| Frame                                                                    | CRC coverage                                                 | Stored where                                             | Byte order    |
| ------------------------------------------------------------------------ | ------------------------------------------------------------ | -------------------------------------------------------- | ------------- |
| Write request `0x03`                                                     | bytes `0 .. plen-4` = 10-byte header + data (`plen-3` bytes) | `plen-3` (low), `plen-2` (high), then `0xED` at `plen-1` | little-endian |
| Read response `0x04`                                                     | bytes `0 .. plen-4` (`plen-3` bytes)                         | `plen-3`, `plen-2`, `0xED` at `plen-1`                   | little-endian |
| Telemetry `0xFD` (1001)                                                  | bytes `0 .. 997` (998 bytes)                                 | `998` (low), `999` (high), `0xED` at `1000`              | little-endian |
| Telemetry `0xFD` (979)                                                   | bytes `0 .. 975` (976 bytes)                                 | `976`, `977`, `0xED` at `978`                            | little-endian |
| Write acknowledgement `0x03` (`BE 03 05 00 ED`)                          | **none** (5-byte short ack, Confirmed)                       | —                                                        | —             |
| Read request `0x04`                                                      | **none** (no CRC in outgoing read command)                   | —                                                        | —             |
| Short control frames (`00`,`02`,`1D`,`74`,`C0`,`EE`,`EF`,`FC`,`FE`,`FF`) | **none**                                                     | —                                                        | —             |

The app's response validation (RT `readData`) computes
`crc_resp = CRC(response[0 .. plen-4])` and compares to
`response[plen-3] + 256 * response[plen-2]`; it also requires `response[0] ==
0xBE`, `response[1]` in `{1,4}`, and `response[plen-1] == 0xED`.

## Real captured test vectors (Confirmed, physical Rainy 75 RT)

All frames below were received from `/dev/hidraw10` on 2027-01-01 and padded
to 1024 bytes with zeros after the last shown byte. Full raw captures are in
scratch `probe/probe2.json`.

### 1. Firmware version read response (`0x04`, addr `0x800701E8`, len 4)

```
Bytes (17 logical):
be 04 11 00 e8 01 07 80 00 04 2b 00 00 00 97 21 ed
 |  |  plen=17 | addr LE  | len BE| payload  | CRC  | ED
```

- CRC input (14 bytes): `be041100e801078000042b000000`
- CRC = **`0x2197`**, stored `97 21` (LE)
- Payload = `2b 00 00 00` → firmware v0.0.43, packed 43

### 2. Current config read response (`0x04`, addr `0x800701F0`, len 12)

```
Bytes (25 logical):
be 04 19 00 f0 01 07 80 00 0c 01 00 00 00 00 00 00 00 00 00 00 00 98 89 ed
```

- CRC input (22 bytes): `be041900f0010780000c0100000000000000000000`
- CRC = **`0x8998`**, stored `98 89`
- Payload = 12 bytes `[01,0,0,0,0,0,0,0,0,0,0,0]`

### 3. Tactile light read response (`0x04`, addr `0x80080B8A`, len 1)

```
Bytes (14 logical):
be 04 0e 00 8a 0b 08 80 00 01 00 8a 59 ed
```

- CRC input (11 bytes): `be040e008a0b0880000100`
- CRC = **`0x598A`**, stored `8A 59`

### 4. Key dynamic lighting read response (`0x04`, addr `0x80080B78`, len 5)

```
Bytes (18 logical):
be 04 12 00 78 0b 08 80 00 05 55 90 ff 1e 1a 45 3f ed
```

- CRC input (15 bytes): `be041200780b088000055590ff1e1a`
- CRC = **`0x3F45`**, stored `45 3F`
- Payload = `[85,144,255,30,26]`

### 5. Public lighting config read response (`0x04`, addr `0x80080B80`, len 9)

```
Bytes (22 logical):
be 04 16 00 80 0b 08 80 00 09 01 01 01 01 00 00 00 00 01 dc 7d ed
```

- CRC = **`0x7DDC`**, stored `DC 7D`
- Payload = `[1,1,1,1,0,0,0,0,1]`

### 6. Key map read response (`0x04`, addr `0x80080144`, len 162)

```
Bytes (175 logical):
be 04 af 00 44 01 08 80 00 a2 29 00 3a 00 ... 4f 00 2a 87 ed
```

- CRC input (172 bytes, bytes 0..171)
- CRC = **`0x872A`**, stored `2A 87` (bytes 172–173), `ed` at 174
- Payload first values: `29 00` = 41 (Esc), `3a 00` = 58 (F1), ...

### 7. Telemetry frame (`0xFD`, 1001 logical bytes)

Captured frame from heartbeat:

```
Header: be fd e9 03   (plen = 0x03E9 = 1001 LE)
Payload: 994 bytes (bytes 4..997)
CRC bytes: fe 45   (CRC = 0x45FE, LE)
End: ed          (byte 1000)
Remaining 23 bytes: 00
```

- CRC input (998 bytes): bytes `0..997`
- Another captured telemetry frame CRC: `8f e6` = `0xE68F` (from `probe2.json`
  heartbeat sample); all 120 timing-probe frames and all telemetry samples in
  probes verified CRC OK.
- First raw ADC values of one frame: `30477, 30682, 30707, ...`; heights:
  `0, 0, 5, ...` µm.

### 8. Write request vectors (Confirmed in Phase 3)

Live verified `light_h` (`0x80080B79`, 1 byte) writes on firmware v0.0.43:

```
Set hue 145 (0x91): be 03 0e 00 79 0b 08 80 00 01 91 39 20 ed  (+1010 zero bytes)
Restore hue 144   : be 03 0e 00 79 0b 08 80 00 01 90 f8 e0 ed  (+1010 zero bytes)
Ack (both writes) : be 03 05 00 ed                             (+1019 zero bytes, no CRC)
```

- Set hue CRC over `be030e00790b0880000191` = **`0x2039`**, stored `39 20` LE.
- Restore hue CRC over `be030e00790b0880000190` = **`0xE0F8`**, stored `F8 E0` LE.

2-byte keymap write vector (`key_map` index 0, `0x80080144`, keycode `41` = `29 00`):

```
be 03 0f 00 44 01 08 80 00 02 29 00 5b 5a ed
```

- plen = `0x000F` = 15 = 13 + 2
- CRC over first 12 bytes `be030f004401088000022900` = **`0x5A5B`**, stored
  `5B 5A` little-endian, `ed` at index 14.

### 9. Read request examples (no CRC)

```
Firmware: be 04 0b 00 e8 01 07 80 00 04 ed   (+ zero pad to 1024)
Key map : be 04 0b 00 44 01 08 80 00 a2 ed   (+ zero pad to 1024)
```

The `0x0B 0x00` frame-length field is little-endian 11; the data length at
bytes 8–9 is big-endian.

### 10. Heartbeat request (no CRC)

```
be 00 05 00 ed  (+ zero pad to 1024)
```

## Verification summary from live probe

- 25/25 read responses: CRC and `0xED` terminator valid.
- 50 frames × multiple heartbeat bursts: CRC valid (120+ frames across
  timing captures; 50-frame burst size).
- All responses' trailing bytes after `plen` were zero to 1024.
- Standard check vector `"123456789" → 0x4B37` reproduced by both table and
  bitwise implementations.
