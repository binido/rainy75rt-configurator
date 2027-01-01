use std::collections::BTreeMap;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use clap::{Arg, ArgAction, Command, value_parser};
use rainy75rt_core::{
    BRIGHTNESS_WARN_THRESHOLD, BackupRestoreScope, ConfigBackup, DeviceSnapshot, Error, KeyLayer,
    KeyMode, LightingGlobalUpdate, PRODUCT_ID, Rainy75RtClient, USAGE_ID, USAGE_PAGE, VENDOR_ID,
    dynamic_effect_presets, enumerate_devices, supported_keycodes,
};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckReport {
    connected: bool,
    path: String,
    firmware: String,
    active_profile_index: u8,
    active_profile_name: String,
    latency_ms: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnoseStep {
    step: &'static str,
    ok: bool,
    detail: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnoseReport {
    ok: bool,
    steps: Vec<DiagnoseStep>,
    hint: Option<String>,
}

fn build_cli() -> Command {
    let path_arg = Arg::new("path")
        .long("path")
        .value_name("HID_PATH")
        .help("Select a specific HID device path");
    let json_arg = Arg::new("json")
        .long("json")
        .action(ArgAction::SetTrue)
        .help("Print machine-readable JSON output");
    let save_arg = Arg::new("save")
        .long("save")
        .action(ArgAction::SetTrue)
        .help("Commit changes to keyboard flash via opcode 0x02 after verifying RAM");
    let backup_arg = Arg::new("backup")
        .long("backup")
        .value_name("FILE")
        .help("Export a JSON backup of current keymap and lighting before writing");

    Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .about("Diagnostic and configuration CLI for the WOBKEY Rainy 75 RT")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("detect")
                .about("Detect connected Rainy 75 RT vendor HID interfaces")
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("info")
                .about("Show USB identity, firmware version, and active profile")
                .arg(path_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("check")
                .about("Verify HID connection and read-only protocol health")
                .arg(path_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("read-config")
                .about("Read the full confirmed configuration snapshot from the keyboard")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("all")
                        .long("all")
                        .action(ArgAction::SetTrue)
                        .help("Include per-key tables for all 81 keys in text output"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("diagnose")
                .about("Run step-by-step non-destructive connection and protocol diagnostics")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("telemetry")
                        .long("telemetry")
                        .action(ArgAction::SetTrue)
                        .help("Send one heartbeat (0x00) to verify a live 0xFD telemetry frame"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("keycodes")
                .about("List supported Rainy 75 RT keycodes (offline)")
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("effects")
                .about("List supported Rainy 75 RT dynamic lighting presets (offline)")
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("backup")
                .about("Export a JSON backup of keymap and lighting configuration")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("out")
                        .long("out")
                        .value_name("FILE")
                        .required(true)
                        .help("Output path for the JSON backup file"),
                ),
        )
        .subcommand(
            Command::new("restore")
                .about("Restore keymap and/or lighting from a JSON backup")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("in")
                        .long("in")
                        .value_name("FILE")
                        .required(true)
                        .help("Input path of a previously exported JSON backup"),
                )
                .arg(
                    Arg::new("keymap-only")
                        .long("keymap-only")
                        .action(ArgAction::SetTrue)
                        .conflicts_with("lighting-only")
                        .help("Restore only keymap layers"),
                )
                .arg(
                    Arg::new("lighting-only")
                        .long("lighting-only")
                        .action(ArgAction::SetTrue)
                        .conflicts_with("keymap-only")
                        .help("Restore only RGB lighting settings"),
                )
                .arg(save_arg.clone()),
        )
        .subcommand(
            Command::new("set-key")
                .about("Remap or clear one key in RAM with readback verification")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("layer")
                        .long("layer")
                        .value_parser(["main", "fn"])
                        .default_value("main")
                        .help("Target layer: main or fn"),
                )
                .arg(
                    Arg::new("index")
                        .long("index")
                        .value_parser(value_parser!(u8))
                        .required(true)
                        .help("Physical key index (0..80)"),
                )
                .arg(
                    Arg::new("code")
                        .long("code")
                        .value_parser(value_parser!(i16))
                        .allow_hyphen_values(true)
                        .conflicts_with("clear")
                        .required_unless_present("clear")
                        .help("Target 16-bit keycode (see `keycodes`)"),
                )
                .arg(
                    Arg::new("clear")
                        .long("clear")
                        .action(ArgAction::SetTrue)
                        .help("Clear binding to empty keycode 1000"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-lighting")
                .about("Update global RGB lighting settings in RAM with readback verification")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("enabled")
                        .long("enabled")
                        .value_parser(["on", "off"])
                        .help("Master backlight switch"),
                )
                .arg(
                    Arg::new("effect")
                        .long("effect")
                        .value_parser(value_parser!(u8))
                        .help("Dynamic effect option ID (see `effects`)"),
                )
                .arg(
                    Arg::new("hue")
                        .long("hue")
                        .value_parser(value_parser!(u8))
                        .help("Dynamic effect hue (0..255)"),
                )
                .arg(
                    Arg::new("sat")
                        .long("sat")
                        .value_parser(value_parser!(u8))
                        .help("Dynamic effect saturation (0..255)"),
                )
                .arg(
                    Arg::new("brightness")
                        .long("brightness")
                        .value_parser(value_parser!(u8))
                        .help("Backlight brightness (0..40; >10 warns on weak USB ports)"),
                )
                .arg(
                    Arg::new("speed")
                        .long("speed")
                        .value_parser(value_parser!(u8))
                        .help("Dynamic effect speed (0..255)"),
                )
                .arg(
                    Arg::new("sleep")
                        .long("sleep")
                        .value_parser(value_parser!(u32))
                        .help("Backlight sleep timeout in seconds (0, 60..1800)"),
                )
                .arg(
                    Arg::new("caps")
                        .long("caps")
                        .value_parser(["on", "off"])
                        .help("Caps Lock indicator lighting"),
                )
                .arg(
                    Arg::new("fn-light")
                        .long("fn-light")
                        .value_parser(["on", "off"])
                        .help("Fn layer indicator lighting"),
                )
                .arg(
                    Arg::new("win-lock")
                        .long("win-lock")
                        .value_parser(["on", "off"])
                        .help("Win Lock indicator lighting"),
                )
                .arg(
                    Arg::new("tactile")
                        .long("tactile")
                        .value_parser(["on", "off"])
                        .help("Tactile/reactive backlight toggle"),
                )
                .arg(backup_arg)
                .arg(save_arg)
                .arg(json_arg),
        )
        .subcommand(
            Command::new("save")
                .about("Commit current RAM settings to keyboard flash (opcode 0x02)")
                .arg(path_arg),
        )
}

fn main() -> ExitCode {
    let matches = build_cli().get_matches();

    let result = match matches.subcommand() {
        Some(("detect", sub)) => cmd_detect(sub.get_flag("json")),
        Some(("info", sub)) => cmd_info(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_flag("json"),
        ),
        Some(("check", sub)) => cmd_check(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_flag("json"),
        ),
        Some(("read-config", sub)) => cmd_read_config(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_flag("all"),
            sub.get_flag("json"),
        ),
        Some(("diagnose", sub)) => {
            return cmd_diagnose(
                sub.get_one::<String>("path").map(String::as_str),
                sub.get_flag("telemetry"),
                sub.get_flag("json"),
            );
        }
        Some(("keycodes", sub)) => {
            cmd_keycodes(sub.get_flag("json"));
            Ok(())
        }
        Some(("effects", sub)) => {
            cmd_effects(sub.get_flag("json"));
            Ok(())
        }
        Some(("backup", sub)) => cmd_backup(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("out").expect("required"),
        ),
        Some(("restore", sub)) => cmd_restore(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("in").expect("required"),
            BackupRestoreScope {
                keymap: !sub.get_flag("lighting-only"),
                lighting: !sub.get_flag("keymap-only"),
            },
            sub.get_flag("save"),
        ),
        Some(("set-key", sub)) => {
            let layer = match sub.get_one::<String>("layer").map(String::as_str) {
                Some("fn") => KeyLayer::Fn,
                _ => KeyLayer::Main,
            };
            cmd_set_key(
                sub.get_one::<String>("path").map(String::as_str),
                layer,
                *sub.get_one::<u8>("index").expect("required"),
                if sub.get_flag("clear") {
                    None
                } else {
                    sub.get_one::<i16>("code").copied()
                },
                sub.get_one::<String>("backup").map(String::as_str),
                sub.get_flag("save"),
                sub.get_flag("json"),
            )
        }
        Some(("set-lighting", sub)) => cmd_set_lighting(
            sub.get_one::<String>("path").map(String::as_str),
            LightingGlobalUpdate {
                enabled: parse_on_off(sub.get_one::<String>("enabled")),
                effect_option_id: sub.get_one::<u8>("effect").copied(),
                hue: sub.get_one::<u8>("hue").copied(),
                saturation: sub.get_one::<u8>("sat").copied(),
                brightness: sub.get_one::<u8>("brightness").copied(),
                speed: sub.get_one::<u8>("speed").copied(),
                caps_indicator: parse_on_off(sub.get_one::<String>("caps")),
                fn_indicator: parse_on_off(sub.get_one::<String>("fn-light")),
                win_lock_indicator: parse_on_off(sub.get_one::<String>("win-lock")),
                tactile_light: parse_on_off(sub.get_one::<String>("tactile")),
                sleep_timeout_secs: sub.get_one::<u32>("sleep").copied(),
            },
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("save", sub)) => cmd_save(sub.get_one::<String>("path").map(String::as_str)),
        _ => unreachable!("subcommand_required is set"),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            if let Some(hint) = error_hint(&err) {
                eprintln!("hint: {hint}");
            }
            ExitCode::FAILURE
        }
    }
}

fn parse_on_off(value: Option<&String>) -> Option<bool> {
    value.map(|v| v == "on")
}

fn cmd_keycodes(as_json: bool) {
    let list = supported_keycodes();
    if as_json {
        print_json(&list);
        return;
    }
    println!("{:>6}  {:<18} Category", "Code", "Label");
    for item in list {
        println!("{:>6}  {:<18} {:?}", item.code, item.label, item.category);
    }
}

fn cmd_effects(as_json: bool) {
    let list = dynamic_effect_presets();
    if as_json {
        print_json(&list);
        return;
    }
    println!("{:>6}  {:>6}  Name", "Option", "Raw");
    for item in list {
        println!(
            "{:>6}  0x{:04X}  {}",
            item.option_id, item.raw_byte, item.name
        );
    }
}

fn write_backup_file(path: &str, backup: &ConfigBackup) -> Result<(), Error> {
    let json = serde_json::to_string_pretty(backup)
        .map_err(|err| Error::Transport(format!("failed to serialize backup: {err}")))?;
    fs::write(path, json)
        .map_err(|err| Error::Transport(format!("failed to write backup '{path}': {err}")))
}

fn cmd_backup(hid_path: Option<&str>, out_path: &str) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let backup = client.export_backup()?;
    client.disconnect();
    write_backup_file(out_path, &backup)?;
    println!(
        "Backup saved to {out_path} (firmware {}, profile #{} '{}').",
        backup.firmware_display,
        backup.active_profile_index + 1,
        backup.active_profile_name
    );
    Ok(())
}

fn cmd_restore(
    hid_path: Option<&str>,
    in_path: &str,
    scope: BackupRestoreScope,
    save: bool,
) -> Result<(), Error> {
    let content = fs::read_to_string(in_path)
        .map_err(|err| Error::InvalidParameter(format!("failed to read '{in_path}': {err}")))?;
    let backup: ConfigBackup = serde_json::from_str(&content)
        .map_err(|err| Error::InvalidParameter(format!("invalid backup JSON: {err}")))?;
    backup.validate()?;

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let _snapshot = client.restore_backup(&backup, scope, save)?;
    client.disconnect();

    println!(
        "Restored backup from {in_path} (keymap={}, lighting={}, saved_to_flash={save}).",
        scope.keymap, scope.lighting
    );
    Ok(())
}

fn cmd_set_key(
    hid_path: Option<&str>,
    layer: KeyLayer,
    index: u8,
    code: Option<i16>,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let keymap = match code {
        Some(keycode) => client.set_key_mapping(layer, index, keycode)?,
        None => client.clear_key_mapping(layer, index)?,
    };
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    let updated = &keymap.keys[usize::from(index)];
    if as_json {
        print_json(updated);
        return Ok(());
    }

    let (label, raw) = match layer {
        KeyLayer::Main => (&updated.main_label, updated.main_code),
        KeyLayer::Fn => (&updated.fn_label, updated.fn_code),
    };
    println!(
        "Updated key #{index} on {layer:?} layer -> {label} ({raw}) [{}].",
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_set_lighting(
    hid_path: Option<&str>,
    update: LightingGlobalUpdate,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    if update == LightingGlobalUpdate::default() {
        return Err(Error::InvalidParameter(
            "specify at least one lighting option to update".to_owned(),
        ));
    }
    if let Some(val) = update.brightness
        && val > BRIGHTNESS_WARN_THRESHOLD
    {
        eprintln!(
            "warning: brightness {val} exceeds {BRIGHTNESS_WARN_THRESHOLD}; weak USB ports may become unstable"
        );
    }

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let lighting = client.apply_lighting_global_update(&update)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&lighting);
        return Ok(());
    }

    println!(
        "Updated lighting: {} | {} | H={} S={} V={}/40 Spd={} | Sleep={}s [{}].",
        on_off(lighting.enabled),
        lighting.effect.name,
        lighting.hue,
        lighting.saturation,
        lighting.brightness,
        lighting.speed,
        lighting.sleep_timeout_secs,
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_save(hid_path: Option<&str>) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    client.save_to_flash()?;
    client.disconnect();
    println!("Saved current RAM configuration to keyboard flash.");
    Ok(())
}

fn cmd_detect(as_json: bool) -> Result<(), Error> {
    let devices = enumerate_devices()?;
    if as_json {
        print_json(&devices);
        return Ok(());
    }

    if devices.is_empty() {
        println!(
            "No supported Rainy 75 RT found (expected VID 0x{VENDOR_ID:04X}, PID 0x{PRODUCT_ID:04X}, usage 0x{USAGE_PAGE:04X}:0x{USAGE_ID:04X})."
        );
        return Ok(());
    }

    println!("Detected {} Rainy 75 RT interface(s):", devices.len());
    for (idx, dev) in devices.iter().enumerate() {
        println!(
            "  [{}] {} | VID:PID {:04X}:{:04X} | IF {} | Usage {:04X}:{:04X} | Serial: {} | Path: {}",
            idx,
            dev.product.as_deref().unwrap_or("Rainy 75 RT"),
            dev.vendor_id,
            dev.product_id,
            dev.interface_number,
            dev.usage_page,
            dev.usage,
            dev.serial_number.as_deref().unwrap_or("-"),
            dev.path
        );
    }
    Ok(())
}

fn cmd_info(path: Option<&str>, as_json: bool) -> Result<(), Error> {
    let (device, mut client) = Rainy75RtClient::connect(path)?;
    let summary = client.read_device_summary(device)?;
    client.disconnect();

    if as_json {
        print_json(&summary);
        return Ok(());
    }

    println!(
        "Device:         {} ({})",
        summary.device.product.as_deref().unwrap_or("Rainy 75 RT"),
        summary.device.manufacturer.as_deref().unwrap_or("Wob Lab")
    );
    println!(
        "USB ID:         {:04X}:{:04X} (bcdDevice 0x{:04X})",
        summary.device.vendor_id, summary.device.product_id, summary.device.release_number
    );
    println!(
        "HID Interface:  {} (Usage Page 0x{:04X}, Usage 0x{:04X})",
        summary.device.interface_number, summary.device.usage_page, summary.device.usage
    );
    println!("HID Path:       {}", summary.device.path);
    println!(
        "USB Serial:     {}",
        summary.device.serial_number.as_deref().unwrap_or("-")
    );
    println!(
        "Firmware:       {} (packed {}, {})",
        summary.firmware.display,
        summary.firmware.packed,
        if summary.firmware.update_available {
            format!(
                "update available -> v0.0.{}",
                summary.firmware.latest_known_packed
            )
        } else {
            "up to date".to_owned()
        }
    );
    println!(
        "Active Profile: {} ({})",
        summary.active_profile_index + 1,
        summary.active_profile_name
    );
    Ok(())
}

fn cmd_check(path: Option<&str>, as_json: bool) -> Result<(), Error> {
    let start = Instant::now();
    let (device, mut client) = Rainy75RtClient::connect(path)?;
    let summary = client.read_device_summary(device)?;
    let latency_ms = start.elapsed().as_millis() as u64;
    client.disconnect();

    let report = CheckReport {
        connected: true,
        path: summary.device.path,
        firmware: summary.firmware.display,
        active_profile_index: summary.active_profile_index,
        active_profile_name: summary.active_profile_name,
        latency_ms,
    };

    if as_json {
        print_json(&report);
        return Ok(());
    }

    println!(
        "OK: Rainy 75 RT responded on {} (firmware {}, profile {} '{}', {} ms)",
        report.path,
        report.firmware,
        report.active_profile_index + 1,
        report.active_profile_name,
        report.latency_ms
    );
    Ok(())
}

fn cmd_read_config(path: Option<&str>, show_all: bool, as_json: bool) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(path)?;
    let snapshot = client.read_full_snapshot()?;
    client.disconnect();

    if as_json {
        print_json(&snapshot);
        return Ok(());
    }

    print_snapshot_text(&snapshot, show_all);
    Ok(())
}

fn cmd_diagnose(path: Option<&str>, include_telemetry: bool, as_json: bool) -> ExitCode {
    let mut steps = Vec::new();
    let mut hint = None;
    let mut overall_ok = true;

    match enumerate_devices() {
        Ok(devices) if devices.is_empty() => {
            overall_ok = false;
            steps.push(DiagnoseStep {
                step: "enumerate",
                ok: false,
                detail: format!(
                    "no Rainy 75 RT found (VID 0x{VENDOR_ID:04X}, PID 0x{PRODUCT_ID:04X})"
                ),
            });
            hint = error_hint(&Error::DeviceNotFound).map(str::to_owned);
        }
        Ok(devices) => {
            steps.push(DiagnoseStep {
                step: "enumerate",
                ok: true,
                detail: format!(
                    "found {} matching interface(s); primary path {}",
                    devices.len(),
                    devices[0].path
                ),
            });
        }
        Err(err) => {
            overall_ok = false;
            steps.push(DiagnoseStep {
                step: "enumerate",
                ok: false,
                detail: err.to_string(),
            });
            hint = error_hint(&err).map(str::to_owned);
        }
    }

    if overall_ok {
        match Rainy75RtClient::connect(path) {
            Ok((device, mut client)) => {
                steps.push(DiagnoseStep {
                    step: "connect",
                    ok: true,
                    detail: format!(
                        "opened {} (IF {}, usage {:04X}:{:04X})",
                        device.path, device.interface_number, device.usage_page, device.usage
                    ),
                });

                match client.read_full_snapshot() {
                    Ok(snapshot) => {
                        steps.push(DiagnoseStep {
                            step: "read_snapshot",
                            ok: true,
                            detail: format!(
                                "verified all 24 read regions (firmware {}, active profile '{}')",
                                snapshot.firmware.display,
                                snapshot
                                    .profiles
                                    .profiles
                                    .get(usize::from(snapshot.profiles.active_index))
                                    .map(|p| p.name.as_str())
                                    .unwrap_or("-")
                            ),
                        });
                    }
                    Err(err) => {
                        overall_ok = false;
                        steps.push(DiagnoseStep {
                            step: "read_snapshot",
                            ok: false,
                            detail: err.to_string(),
                        });
                        hint = error_hint(&err).map(str::to_owned);
                    }
                }

                if overall_ok && include_telemetry {
                    match client.sample_telemetry() {
                        Ok(frame) => {
                            let max_height = frame.heights_um.iter().copied().max().unwrap_or(0);
                            steps.push(DiagnoseStep {
                                step: "telemetry",
                                ok: true,
                                detail: format!(
                                    "received valid 0xFD frame ({} keys, max height {} um)",
                                    frame.raw_adc.len(),
                                    max_height
                                ),
                            });
                        }
                        Err(err) => {
                            overall_ok = false;
                            steps.push(DiagnoseStep {
                                step: "telemetry",
                                ok: false,
                                detail: err.to_string(),
                            });
                            hint = error_hint(&err).map(str::to_owned);
                        }
                    }
                }

                client.disconnect();
                steps.push(DiagnoseStep {
                    step: "disconnect",
                    ok: !client.is_connected(),
                    detail: "closed HID handle cleanly".to_owned(),
                });
            }
            Err(err) => {
                overall_ok = false;
                steps.push(DiagnoseStep {
                    step: "connect",
                    ok: false,
                    detail: err.to_string(),
                });
                hint = error_hint(&err).map(str::to_owned);
            }
        }
    }

    let report = DiagnoseReport {
        ok: overall_ok,
        steps,
        hint,
    };

    if as_json {
        print_json(&report);
    } else {
        for step in &report.steps {
            let status = if step.ok { "PASS" } else { "FAIL" };
            println!("[{status}] {:14} {}", step.step, step.detail);
        }
        if let Some(ref text) = report.hint {
            println!("Hint: {text}");
        }
    }

    if overall_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn print_snapshot_text(snapshot: &DeviceSnapshot, show_all: bool) {
    println!(
        "Firmware: {} (packed {}, {})",
        snapshot.firmware.display,
        snapshot.firmware.packed,
        if snapshot.firmware.update_available {
            format!(
                "update available -> v0.0.{}",
                snapshot.firmware.latest_known_packed
            )
        } else {
            "latest known".to_owned()
        }
    );

    println!("\nProfiles:");
    for slot in &snapshot.profiles.profiles {
        let active = if slot.active { "*" } else { " " };
        let enabled = if slot.enabled { "enabled" } else { "disabled" };
        println!("  {active} [{}] {} ({enabled})", slot.index + 1, slot.name);
    }

    let mut normal_count = 0usize;
    let mut rt_count = 0usize;
    let mut rt_pro_count = 0usize;
    for &mode in &snapshot.performance.modes {
        match mode {
            KeyMode::Normal => normal_count += 1,
            KeyMode::RapidTrigger => rt_count += 1,
            KeyMode::RapidTriggerPro => rt_pro_count += 1,
            KeyMode::Unknown(_) => {}
        }
    }
    println!("\nHall-Effect Performance:");
    println!("  Modes:            Normal={normal_count}, RT={rt_count}, RT-Pro={rt_pro_count}");
    println!(
        "  Normal actuation: {} (release {})",
        format_um_range(&snapshot.performance.normal_press_um),
        format_um_range(&snapshot.performance.normal_return_um)
    );
    println!(
        "  RT sensitivity:   press {}, release {}",
        format_um_range(&snapshot.performance.rt_press_um),
        format_um_range(&snapshot.performance.rt_return_um)
    );
    println!(
        "  Dead zones:       top {}, bottom {}",
        format_um_range(&snapshot.performance.top_dead_zone_um),
        format_um_range(&snapshot.performance.bottom_dead_zone_um)
    );
    println!(
        "  RT-Pro initial:   {}",
        format_um_range(&snapshot.performance.rt_pro_initial_press_um)
    );

    let mut switch_counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for &sw in &snapshot.switches {
        *switch_counts.entry(sw.display_name()).or_default() += 1;
    }
    println!("\nSwitches:");
    for (name, count) in switch_counts {
        println!("  {name}: {count} keys");
    }

    let light = &snapshot.lighting;
    println!("\nLighting:");
    println!(
        "  Backlight:        {} | Effect: {} (raw 0x{:02X})",
        on_off(light.enabled),
        light.effect.name,
        light.effect.raw_byte
    );
    println!(
        "  HSV / Speed:      H={} S={} V={}/40 Speed={}",
        light.hue, light.saturation, light.brightness, light.speed
    );
    println!(
        "  Indicators:       Caps={} Fn={} WinLock={} Tactile={}",
        on_off(light.caps_indicator),
        on_off(light.fn_indicator),
        on_off(light.win_lock_indicator),
        on_off(light.tactile_light)
    );
    println!(
        "  Sleep timeout:    {}",
        if light.sleep_timeout_secs == 0 {
            "Never".to_owned()
        } else {
            format!("{} s", light.sleep_timeout_secs)
        }
    );

    let top_min = snapshot
        .calibration
        .top_adc
        .iter()
        .copied()
        .min()
        .unwrap_or(0);
    let top_max = snapshot
        .calibration
        .top_adc
        .iter()
        .copied()
        .max()
        .unwrap_or(0);
    let bot_min = snapshot
        .calibration
        .bottom_adc
        .iter()
        .copied()
        .min()
        .unwrap_or(0);
    let bot_max = snapshot
        .calibration
        .bottom_adc
        .iter()
        .copied()
        .max()
        .unwrap_or(0);
    println!("\nCalibration:");
    println!(
        "  Auto-calibration: {}",
        on_off(snapshot.calibration.auto_calibration_enabled)
    );
    println!("  ADC Top range:    {top_min}..{top_max}");
    println!("  ADC Bottom range: {bot_min}..{bot_max}");

    let socd_active = snapshot
        .keymap
        .keys
        .iter()
        .filter(|k| k.socd_override_code != 1000)
        .count();
    let fn_bound = snapshot
        .keymap
        .keys
        .iter()
        .filter(|k| k.fn_code != 1000)
        .count();
    println!("\nKeymap Summary:");
    println!("  Keys: 81 | Fn bindings: {fn_bound} | Active SOCD overrides: {socd_active}");

    if show_all {
        println!("\nPer-Key Table:");
        println!(
            "  {:>3}  {:<12} {:<15} {:<8} {:<8} {:>7} {:>7} {:>6} {:>6}",
            "Idx", "Main", "Fn", "Mode", "Switch", "NormP", "RT-P", "TopADC", "BotADC"
        );
        for (i, key) in snapshot.keymap.keys.iter().enumerate() {
            let mode = match snapshot.performance.modes[i] {
                KeyMode::Normal => "Normal",
                KeyMode::RapidTrigger => "RT",
                KeyMode::RapidTriggerPro => "RT-Pro",
                KeyMode::Unknown(_) => "Unknown",
            };
            println!(
                "  {:>3}  {:<12} {:<15} {:<8} {:<8} {:>5.2}mm {:>5.2}mm {:>6} {:>6}",
                i,
                key.main_label,
                key.fn_label,
                mode,
                short_switch_name(snapshot.switches[i]),
                f64::from(snapshot.performance.normal_press_um[i]) / 1000.0,
                f64::from(snapshot.performance.rt_press_um[i]) / 1000.0,
                snapshot.calibration.top_adc[i],
                snapshot.calibration.bottom_adc[i]
            );
        }
    }
}

fn format_um_range(values: &[u16]) -> String {
    let min = values.iter().copied().min().unwrap_or(0);
    let max = values.iter().copied().max().unwrap_or(0);
    if min == max {
        format!("{:.3} mm", f64::from(min) / 1000.0)
    } else {
        format!(
            "{:.3}..{:.3} mm",
            f64::from(min) / 1000.0,
            f64::from(max) / 1000.0
        )
    }
}

fn short_switch_name(sw: rainy75rt_core::SwitchType) -> &'static str {
    match sw {
        rainy75rt_core::SwitchType::RgbMagneto => "RGB-Mag",
        rainy75rt_core::SwitchType::Magneto => "Magneto",
        rainy75rt_core::SwitchType::CiYuPro => "CiYuPro",
        rainy75rt_core::SwitchType::TianWangGaming => "TianWang",
        rainy75rt_core::SwitchType::Unknown(_) => "Unknown",
    }
}

fn on_off(value: bool) -> &'static str {
    if value { "On" } else { "Off" }
}

fn error_hint(err: &Error) -> Option<&'static str> {
    match err {
        Error::DeviceNotFound | Error::DevicePathNotFound(_) => Some(
            "Connect the Rainy 75 RT over USB and close any browser tab holding WebHID access.",
        ),
        Error::PermissionDenied(_) => Some(
            "On Linux, ensure your user has hidraw read/write access (for example via the plugdev group or a udev rule for VID 36b0, PID 352f).",
        ),
        Error::Timeout { .. } => Some(
            "Ensure no other configurator or browser tab is simultaneously accessing the keyboard.",
        ),
        Error::DeviceDisconnected(_) => Some("Reconnect the USB cable and run the command again."),
        _ => None,
    }
}

fn print_json<T: Serialize>(value: &T) {
    let text = serde_json::to_string_pretty(value).expect("JSON serialization failed");
    println!("{text}");
}
