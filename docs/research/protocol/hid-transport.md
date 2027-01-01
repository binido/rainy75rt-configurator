# HID Transport — Rainy 75 RT

## USB/HID interface

- USB VID/PID: `0x36B0:0x352F`; product `Wob Lab Rainy 75 RT`; serial `20240728`.
- Composite device with 4 HID interfaces. The WOB control interface is
  **interface 2** (`/dev/hidraw10` on Linux):
  - Top-level Usage Page **`0xFF60`**, Usage **`0x61`**.
  - HID report descriptor (36 bytes):
    - Input report on Usage Page `0xFF62`: 1024 fields × 8 bits = **1024 bytes**.
    - Output report on Usage Page `0xFF63`: 1024 fields × 8 bits = **1024 bytes**.
  - **Report ID 0** (descriptor has no Report ID item).
  - Interrupt IN endpoint `0x82`, 1024-byte packets, `bInterval = 1`.
  - Interrupt OUT endpoint `0x03`, 1024-byte packets, `bInterval = 1`.
- Full descriptors for all interfaces and decoded report descriptors are in
  [../device-identification.md](../device-identification.md).

## Report semantics

- Every host command is transmitted as one **1024-byte output report**. The
  transport (`reportSize = 1024`, `reportId = 0`) zero-pads short logical
  commands to 1024 bytes before calling `sendReport(0, bytes)`.
- Every device response is a **1024-byte input report**. Logical frames are
  shorter and bytes after the `0xED` terminator are zero padding.
- No multi-report fragmentation exists in the RT device methods: the largest
  read/write payload used for RT is 256 bytes (`key_configName`) and 255 bytes
  (`key_Rgb`), well under the 1024-byte report limit.
- Request write with `0x03` supports payloads theoretically up to
  `1024 - 13 = 1011` bytes before exceeding one report; the app itself only
  sends up to 256-byte writes.

### Linux hidraw and hidapi vs. WebHID

- **WebHID**: `device.sendReport(0, uint8array(1024))` sends the 1024-byte
  report body (report ID is passed as the first argument, not embedded in the
  `data` array).
- **Linux hidraw and cross-platform `hidapi`** (unnumbered report, Report ID 0):
  **output writes MUST prepend a `0x00` Report ID byte (1025 bytes total:
  `[0x00, payload_0..payload_1023]`)**. Linux `usbhid_output_report` strips the
  leading `0x00` and sends the exact 1024-byte report to EP3 OUT. Verified
  independently on Linux via both raw `hidraw` and Rust `hidapi` 2.x across all
  24 read regions plus heartbeat telemetry in a single session (~90–125 ms).
- **Post-close USB re-enumeration quirk and root-cause fix (Confirmed on Linux,
  firmware v0.0.43)**:
  - Closing `/dev/hidraw*` immediately (`< 50 ms`) after a `0x04`/`0x03`
    transaction, or closing early while a 50-frame `0xFD` heartbeat telemetry
    burst (~2.0 s) is still in flight, cancels Linux `usbhid`'s EP2 IN URB and
    causes firmware `v0.0.43` to soft-reset USB ~200–350 ms later (and can leave
    the freshly re-enumerated endpoint prone to dropping the next write).
  - Empirically verified mitigation on Linux: keeping the handle open for a
    brief settle read (`>= 50 ms`; client default `80 ms`) after normal HID
    commands, and draining remaining `0xFD` frames until idle silence (`120 ms`,
    capped at `2.5 s`) after any `0x00` heartbeat before closing `hidraw`,
    **completely eliminates** the USB disconnect/re-enumeration (verified 6/6
    back-to-back CLI runs — 3x `check` + 3x `telemetry --frames 5` with zero
    delay between runs and 0 kernel USB disconnects).
- **Reads**: `read(fd, buffer, 1024)` / `hidapi::HidDevice::read_timeout`
  returns the raw 1024-byte input report (no report-ID prefix byte because the
  descriptor defines no Report ID).
- **Dynamic device nodes**: Linux `/dev/hidrawN` numbers change across USB
  reconnects; always match by VID `0x36B0`, PID `0x352F`, Usage Page `0xFF60`,
  Usage `0x61` (interface 2), never a hardcoded hidraw path.

## Timing and throughput

- Measured heartbeat-triggered telemetry: one input report every ≈39.6 ms
  (~25.25 Hz), up to 50 reports per heartbeat.
- Read commands in our probe typically returned their `0x04` response in the
  first drain window (<20–50 ms); no explicit latency guarantee from firmware
  is documented.
- Legacy app timeouts:
  - default command timeout: 100 ms
  - `toSave` (`0x02`) and `getUpdateFirmwareStatus` (`0x74`): 200 ms
  - `changConfig` (`0xC0`): 500 ms
  - firmware transfer start (other devices): 2500 ms
- Retry: up to 3 send attempts per queued command, 50 ms wait between attempts.
- Queue: one in-flight command; subsequent commands wait in FIFO order.
- Endpoint `bInterval = 1` at high speed corresponds to a 125 µs service
  interval (up to 8 kHz), but no host-configurable polling-rate setting was
  found for RT.

## Connection sequence used by the legacy app (Documented)

1. `navigator.hid.getDevices()` / `requestDevice({ filters })` with RT filter
   (VID `0x36B0`, PID `0x352F`, usagePage `0xFF60`, usage `0x61`).
2. `device.open()`.
3. `HIDTransport.setDevice(device, reportId=0, reportSize=1024)`.
4. `getDeviceStatus()` — RT implementation returns `true` without a HID
   command.
5. Attach global `inputreport` listener.
6. On entering the main page, `getDeviceData()` performs sequential reads of
   all startup regions (see [commands.md](commands.md#startup-read-sequence)).
7. On disconnect: global app listener reloads the page if on home or when
   `isReload` is true; exit button calls `device.close()`.

## Concurrent access caveat

Only one process/browser tab can own `/dev/hidraw10` at a time for output.
Browser WebHID authorization and raw hidraw access cannot safely issue
commands simultaneously; the legacy driver's page reload guard is its only
arbitration. A native clean-room app should open the hidraw device exclusively
or ensure the browser does not hold it.

## Observed physical endpoint state (Confirmed)

- `lsusb -v` shows interface 2 HID descriptor `bcdHID 1.11`, report descriptor
  length 36, endpoints `0x82` IN and `0x03` OUT with `wMaxPacketSize 0x0400`
  (1024) and `bInterval 1`.
- Config interface 0/1/3 descriptors (keyboard/consumer/mouse) are documented
  in [../device-identification.md](../device-identification.md); the WOB app
  uses only interface 2 for configuration.

## Limitations / unknowns

- High-speed polling frequency actually achieved by firmware was not measured.
- Whether the device enforces a maximum output report count/timeout or
  returns errors for malformed frames is unknown (malformed commands were not
  sent).
