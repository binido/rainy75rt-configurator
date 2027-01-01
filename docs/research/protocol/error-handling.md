# Error Handling, Queueing, Timing, and Disconnect Behaviour

## HID transport layer (`app~5c551db8`, module 33975)

The shared transport is a singleton object with fields:
`device`, `queue`, `isProcessing`, `time`, `reportId`, `reportSize`.
`setDevice(device, reportId, reportSize)` validates the device instance and
stores report parameters (`0`, `1024` for RT).

### `send(command, timeout)`

- Sets shared `this.time = timeout || 100`.
- If `command.length == 0`, returns without queueing.
- Resolves `null` immediately if no device or `!device.opened`.
- If `reportSize != 0`, zero-pads the command into a new `Uint8Array(reportSize)`
  (1024 bytes for RT).
- Pushes `{command, resolve}` into FIFO queue; starts `process()` if idle.
- `process()` shifts one command at a time, awaits `sendWithRetry`, resolves
  the promise with the raw response or `null` (errors swallowed into `null`),
  then processes the next.

### Retries and timeouts

- `sendWithRetry(command, attempt=0)`:
  - If `attempt >= 3`, throws `Error("设备错误")`.
  - Tries `sendAndWait(command)`; on any error waits 50 ms and recursively
    retries with `attempt+1`.
  - Effective attempts: attempt 0, 1, 2 → **3 total attempts**; then
    `process()` catches and resolves the send with `null`.
- `sendAndWait(command)`:
  - Rejects immediately `Error("设备未就绪")` if `!device?.opened`.
  - Registers a **one-shot** `inputreport` listener.
  - Starts a `setTimeout(timeout)`; on timeout removes listener and rejects
    `Error("响应超时")`.
  - Calls `device.sendReport(reportId, bytes)`; errors → removes listener and
    rejects `Error("发送失败")`.
  - On `inputreport`: removes listener, clears timeout, returns
    `Uint8Array(event.data.buffer)`; base `validate()` always returns `true`.
- Important consequences:
  - Any input report (including `0xFD` telemetry or `0xC0` config notify) can
    satisfy a pending command at the transport layer.
  - The timeout is stored on the shared transport (`this.time`), so a queued
    command can see a timeout changed by a later `send()` call (subtle driver
    behaviour to avoid in clean-room implementation by keeping per-command
    timeouts).
  - Retries re-send the same command; read commands are idempotent, writes are
    also re-sent identically (firmware presumably idempotent).

### Command-specific timeouts

| Command / method                                                              | Timeout |
| ----------------------------------------------------------------------------- | ------- |
| Default `send` (heartbeat, read, write, calibration start/stop, serial, etc.) | 100 ms  |
| `toSave` (`0x02`)                                                             | 200 ms  |
| `getUpdateFirmwareStatus` (`0x74`)                                            | 200 ms  |
| `changConfig` (`0xC0`)                                                        | 500 ms  |
| DFU start `[0x81 …]` (other devices)                                          | 2500 ms |

## Read validation and error semantics (`readData`)

`readData(addr, length)`:

1. Sends `m(addr, length)` read frame via transport.
2. If response is falsy (null after retries) or:
   - `a[0] != 0xBE`
   - `a[1] != 1 && a[1] != 4`
   - `plen = a[2] + 256*a[3]` is out of expected range/CRC mismatch
   - `CRC(a, plen-3) != a[plen-3] + 256*a[plen-2]`
   - `a[plen-1] != 0xED`
     returns an **empty `Uint8Array(0)`** (no exception).
3. Otherwise copies `plen-13` bytes from `a[10...]` and returns them.

The device method decoders then slice to expected lengths (`slice(0, 81)` etc.).
Startup `getDeviceData` catches exceptions and logs them; partial data may
leave UI arrays empty/undefined (no user-facing error toast for a failed
read).

**Read request frame has no CRC**, so malformed host commands are not detected
by the device at frame level (behaviour for malformed reads unknown; not
tested).

## Write validation (`writeData`)

- Builds 1024-byte output report with header + data + CRC + `0xED`.
- Awaits transport send; returns `true` if response is non-null/truthy, else
  `false`.
- Device methods:
  - `writePerformanceData` checks all 8 writes succeeded, then reads all 8
    regions back and compares; any mismatch returns `{isSuccess:false}` → UI
    error toast “Modification Failed” (提示内容51).
  - `writeKeyBodyData` reads back `key_body` and compares; failure reverts
    displayed value and shows same error.
  - `writePerformanceModeData` writes `key_property` then reads back all mode
    bytes and compares.
  - `writeLightData` writes RGB/mode then reads both back and returns remapped
    arrays.
  - `keyReplace`, `SOCDSetting`, `keyBindModeSetting`, `groupKeysSetting`,
    `DKSKeysSetting`, `setConfigName`, `setConfigSwitch`, `lightSwitchChange`
    return write success boolean / raw result without readback verification.
- Confirmed write acknowledgement (v0.0.43): every `0x03` write returns
  `BE 03 05 00 ED` (5 logical bytes, no CRC, zero-padded to 1024). Because the
  vendor transport resolves on any input report, a clean-room client must
  explicitly match `InboundFrame::WriteAck` while skipping interleaved `0xFD`
  telemetry or `0xC0` notifications.
- Confirmed `0x02` Save behaviour (v0.0.43): sending `BE 02 05 00 ED` emits no
  HID reply within 500 ms. In the legacy app, `send()` times out and retries 3
  times, and `toSave()` ignores the returned `null` and unconditionally returns
  `true`. A clean-room client should transmit `0x02` **once** (avoiding 3
  duplicate flash commits), wait a settle window (~250 ms) draining any
  optional ack, and then verify device liveness via a `0x04` read (e.g.,
  `firmwareVersion`).
- Post-write heartbeat quirk (Confirmed on v0.0.43): immediately after a
  multi-region write burst (such as a full backup restore), the first `0x00`
  heartbeat may time out without starting `0xFD` frames; retrying `0x00` after
  ~50 ms starts the `0xFD` telemetry stream immediately.

## Device-level status and sleep/init checks

- `getDeviceStatus()` for RT always resolves `true` without HID traffic; the
  UI's `if (!status.data)` branch (close device, show “设备休眠或信息错误”)
  is therefore not reachable for RT.
- `getDeviceData()` destructures `isInSleep`, `handshakeStartFailure`; RT does
  not return them, so the related toasts are not triggered for RT.
- Other device families (Rainy 98 receiver) implement handshake/sleep checks.

## Disconnect / reconnect

- App root (`app~c3373795`) registers `navigator.hid.addEventListener("disconnect", ...)`:
  - If `currentPage === 0` (home) **or** (`isReload` is true and product/vendor/
    usage/usagePage match), performs `location.reload()`.
  - During DFU/reload-sensitive flows `isReload` is set `false` deliberately
    (e.g. `downloadMode`) and back to `true` after update reconnect.
- Exit button (`quitMainPage`): `await device.close()`, `setCurrentPage(0)`,
  `setConnected(false)`.
- No automatic re-open of the HID device without user gesture; page reload
  resets state and re-enumerates authorized devices via `getDevices()`.
- Config-change notification: device sends `[BE C0 06 00 cfg ...]`; app shows
  loading “配置切换中” and reloads config after 2 s. If a read is pending when
  this notification arrives, transport's one-shot listener may consume it as
  the command response (observed risk from code structure; not triggered live).

## Error/notification message catalogue (observed in app)

| Context            | Message                                                                                                                                                                                                                                                               |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Transport internal | `设备未就绪`, `响应超时`, `发送失败`, `无效响应`, `设备错误`                                                                                                                                                                                                          |
| Connection         | `设备休眠或信息错误`, `设备初始化失败，请重新插拔设备后再试`, `仅USB接收器连接，设备休眠或未开启`, `请先连接设备` / “Please connect the keyboard first”                                                                                                               |
| Version/import     | `请确保导入配置文件的固件版本与设备固件版本一致` (提示内容106), “Please import a file compatible with the current device” (92), “Please choose a valid JSON file” (11), “文件解密失败”                                                                                |
| Write verify       | `提示内容51` → “Modification Failed”                                                                                                                                                                                                                                  |
| Key mapping        | “Fixed keys cannot be remapped” (55), “宏按键只可绑定普通按键”                                                                                                                                                                                                        |
| Advanced keys      | “Please set at least one trigger method for a DKS key” (83), “Please set at least one DKS key” (84), “Please select the key you want to bind” (85), “Please set at least one combination key” (86), “Please update to the latest firmware first” (SOCD priority gate) |
| Calibration        | `提示内容45` (calibration in progress warning), `已放弃按键校准`, `完成校准`                                                                                                                                                                                          |
| Profiles           | `提示内容16`, `提示内容38`/“Profile Switching Failed”, `提示内容40/41/90`                                                                                                                                                                                             |
| Firmware update    | `提示内容26–37` (flash mode, disk DLD, File System Access API unsupported, download failed, update failed/success)                                                                                                                                                    |
| Lighting           | `提示内容12` brightness >10 warning, `请选择你需要修改的按键`                                                                                                                                                                                                         |
| Browser            | `提示内容2/3` unsupported browser                                                                                                                                                                                                                                     |

## Robustness recommendations for clean-room implementation

- Maintain per-command timeouts rather than shared mutable state.
- Filter incoming reports by expected type/length/address before resolving a
  command, rather than accepting any report; handle `0xFD` telemetry and
  `0xC0` notifications as asynchronous streams.
- Validate CRC and `0xED` on every `0x04`/`0xFD` frame; reject trailing
  non-zero bytes if suspicious.
- Serialize TX with at most one outstanding read/write; heartbeat telemetry
  bursts should pause or be demultiplexed during bulk config reads.
- On `0x03` writes, explicitly await the confirmed 5-byte `BE 03 05 00 ED` ack
  while demultiplexing `0xFD`/`0xC0`, and verify written bytes via `0x04`
  readback.
- On `0x02` Save, transmit once without retrying, wait ~250 ms, and check
  liveness with a `0x04` read.
- Retry `0x00` heartbeat up to 3 times if the first heartbeat after a write
  burst times out.
- After timeout/transport failure, re-enumerate HID device and reattach;
  surface actionable errors to the user instead of silent null.
