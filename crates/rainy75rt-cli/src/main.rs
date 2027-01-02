use std::collections::BTreeMap;
use std::fs;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{Arg, ArgAction, Command, value_parser};
use rainy75rt_core::{
    BRIGHTNESS_WARN_THRESHOLD, BackupRestoreScope, CalibrationAccumulator, ComboKeyConfig,
    ConfigBackup, DeviceSnapshot, DksActionInput, DksKeyConfig, DksTriggerMode, Error,
    FirmwareEdition, FirmwareFlashResult, ImportOptions, KEY_COUNT, KEYCODE_EMPTY, KeyLayer,
    KeyMode, LightingGlobalUpdate, PRODUCT_ID, PerformanceUpdate, RT_SENSITIVITY_WARN_UM,
    Rainy75RtClient, SocdQuickPair, SwitchType, USAGE_ID, USAGE_PAGE, VENDOR_ID,
    compute_travel_percent, dynamic_effect_presets, enumerate_devices, firmware_flash_support,
    fixed_switch_presets, game_presets, supported_keycodes, validate_uf2_image,
    verify_uf2_compatible_with_device, wait_and_flash_linux_dfu,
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
                .about("Show USB identity, MCU serial, firmware version, and active profile")
                .arg(path_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("serial")
                .about("Read the 16-byte MCU hardware serial via opcode 0x1D (read-only)")
                .arg(path_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("fw-status")
                .about("Query firmware version and 0x74 Standard/NetBar edition status (read-only)")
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
            Command::new("presets")
                .about("List built-in clean-room game key presets (offline)")
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("switches")
                .about("List the four fixed Rainy 75 RT magnetic switch profiles (offline)")
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("telemetry")
                .about("Stream live 0xFD key travel depth telemetry frames (read-only)")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("frames")
                        .long("frames")
                        .value_parser(value_parser!(usize))
                        .default_value("10")
                        .help("Number of 0xFD frames to collect"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-switch")
                .about("Assign one of the four fixed switch types to selected keys in RAM")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("keys")
                        .long("keys")
                        .value_name("SPEC")
                        .required(true)
                        .help("Target keys: comma indices or all/wasd/numbers/alphas"),
                )
                .arg(
                    Arg::new("type")
                        .long("type")
                        .value_parser(["rgb-magneto", "magneto", "ciyu-pro", "tianwang"])
                        .required(true)
                        .help("Fixed switch profile"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-auto-calib")
                .about("Toggle firmware auto-calibration (0x80080B89)")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("enabled")
                        .long("enabled")
                        .value_parser(["on", "off"])
                        .required(true)
                        .help("Enable (on) or disable (off)"),
                )
                .arg(
                    Arg::new("no-save")
                        .long("no-save")
                        .action(ArgAction::SetTrue)
                        .help("Keep change in RAM only instead of saving to flash"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("backup")
                .about("Export a lossless open JSON backup/export (all or selected sections)")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("out")
                        .long("out")
                        .value_name("FILE")
                        .required(true)
                        .help("Output path for the JSON backup file"),
                )
                .arg(
                    Arg::new("sections")
                        .long("sections")
                        .value_name("LIST")
                        .help("Comma-separated sections to export: keymap,lighting,performance,advanced (default: all)"),
                ),
        )
        .subcommand(
            Command::new("import")
                .about("Import selected sections from an open JSON config with firmware check and auto pre-backup")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("in")
                        .long("in")
                        .value_name("FILE")
                        .required(true)
                        .help("Input path of an exported JSON config file"),
                )
                .arg(
                    Arg::new("sections")
                        .long("sections")
                        .value_name("LIST")
                        .help("Comma-separated sections to import (default: all sections in file)"),
                )
                .arg(
                    Arg::new("allow-firmware-mismatch")
                        .long("allow-firmware-mismatch")
                        .action(ArgAction::SetTrue)
                        .help("Proceed even if the file firmware version differs from the keyboard"),
                )
                .arg(
                    Arg::new("pre-backup")
                        .long("pre-backup")
                        .value_name("FILE")
                        .help("Optional file path to save the automatic pre-import backup"),
                )
                .arg(save_arg.clone()),
        )
        .subcommand(
            Command::new("switch-profile")
                .about("Switch active onboard profile (1..4) via opcode 0xC0")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("profile")
                        .long("profile")
                        .value_parser(value_parser!(u8).range(1..=4))
                        .required(true)
                        .help("Target profile number (1..4)"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("rename-profile")
                .about("Rename an onboard profile slot (1..4, max 10 characters)")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("profile")
                        .long("profile")
                        .value_parser(value_parser!(u8).range(1..=4))
                        .required(true)
                        .help("Profile number (1..4)"),
                )
                .arg(
                    Arg::new("name")
                        .long("name")
                        .value_name("NAME")
                        .required(true)
                        .help("New profile name (1..10 characters)"),
                )
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-profile-enabled")
                .about("Enable or disable onboard profile 3 or 4")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("profile")
                        .long("profile")
                        .value_parser(value_parser!(u8).range(3..=4))
                        .required(true)
                        .help("Profile number (3 or 4)"),
                )
                .arg(
                    Arg::new("enabled")
                        .long("enabled")
                        .value_parser(["on", "off"])
                        .required(true)
                        .help("Enable (on) or disable (off)"),
                )
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("restore")
                .about("Restore configuration sections from a JSON backup")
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
                        .conflicts_with_all(["lighting-only", "performance-only", "advanced-only"])
                        .help("Restore only keymap layers"),
                )
                .arg(
                    Arg::new("lighting-only")
                        .long("lighting-only")
                        .action(ArgAction::SetTrue)
                        .conflicts_with_all(["keymap-only", "performance-only", "advanced-only"])
                        .help("Restore only RGB lighting settings"),
                )
                .arg(
                    Arg::new("performance-only")
                        .long("performance-only")
                        .action(ArgAction::SetTrue)
                        .conflicts_with_all(["keymap-only", "lighting-only", "advanced-only"])
                        .help("Restore only Hall-effect performance settings (schema v2)"),
                )
                .arg(
                    Arg::new("advanced-only")
                        .long("advanced-only")
                        .action(ArgAction::SetTrue)
                        .conflicts_with_all(["keymap-only", "lighting-only", "performance-only"])
                        .help("Restore only SOCD and Combo/DKS settings (schema v2)"),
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
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-performance")
                .about("Update Hall-effect performance settings in RAM with 8-region verification")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("keys")
                        .long("keys")
                        .value_name("SPEC")
                        .required(true)
                        .help("Target keys: comma indices (e.g. 32,46,47,48) or all/wasd/numbers/alphas"),
                )
                .arg(
                    Arg::new("mode")
                        .long("mode")
                        .value_parser(["normal", "rt", "rt-pro"])
                        .help("Trigger mode: normal, rt, or rt-pro"),
                )
                .arg(
                    Arg::new("normal-press-um")
                        .long("normal-press-um")
                        .value_parser(value_parser!(u16))
                        .help("Normal actuation distance in micrometers (100..3300)"),
                )
                .arg(
                    Arg::new("normal-return-um")
                        .long("normal-return-um")
                        .value_parser(value_parser!(u16))
                        .help("Normal release distance in micrometers (100..3300)"),
                )
                .arg(
                    Arg::new("allow-equal")
                        .long("allow-equal")
                        .action(ArgAction::SetTrue)
                        .help("Allow Normal release point to approach or equal actuation"),
                )
                .arg(
                    Arg::new("rt-press-um")
                        .long("rt-press-um")
                        .value_parser(value_parser!(u16))
                        .help("Rapid Trigger press sensitivity in micrometers (10..1000)"),
                )
                .arg(
                    Arg::new("rt-return-um")
                        .long("rt-return-um")
                        .value_parser(value_parser!(u16))
                        .help("Rapid Trigger release sensitivity in micrometers (10..1000)"),
                )
                .arg(
                    Arg::new("top-dead-um")
                        .long("top-dead-um")
                        .value_parser(value_parser!(u16))
                        .help("Rapid Trigger top dead zone in micrometers (0..1000)"),
                )
                .arg(
                    Arg::new("bottom-dead-um")
                        .long("bottom-dead-um")
                        .value_parser(value_parser!(u16))
                        .help("Rapid Trigger bottom dead zone in micrometers (0..1000)"),
                )
                .arg(
                    Arg::new("rt-pro-press-um")
                        .long("rt-pro-press-um")
                        .value_parser(value_parser!(u16))
                        .help("RT-Pro initial trigger distance in micrometers (100..3300)"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-socd")
                .about("Configure SOCD per-key overrides or A-D/W-S quick setup in RAM")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("index")
                        .long("index")
                        .value_parser(value_parser!(u8))
                        .conflicts_with_all(["quick", "clear-all"])
                        .help("Physical key index (0..80)"),
                )
                .arg(
                    Arg::new("code")
                        .long("code")
                        .value_parser(value_parser!(i16))
                        .allow_hyphen_values(true)
                        .requires("index")
                        .conflicts_with("clear")
                        .help("Override 16-bit keycode"),
                )
                .arg(
                    Arg::new("clear")
                        .long("clear")
                        .action(ArgAction::SetTrue)
                        .requires("index")
                        .help("Clear SOCD override on --index"),
                )
                .arg(
                    Arg::new("quick")
                        .long("quick")
                        .value_parser(["ad", "ws"])
                        .conflicts_with("clear-all")
                        .help("Apply Rainy 75 RT opposing-key pair: ad or ws"),
                )
                .arg(
                    Arg::new("clear-all")
                        .long("clear-all")
                        .action(ArgAction::SetTrue)
                        .help("Clear SOCD overrides on all 81 keys"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("read-advanced")
                .about("Read one key's bind mode and 48-byte Combo/DKS slot")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("index")
                        .long("index")
                        .value_parser(value_parser!(u8))
                        .required(true)
                        .help("Physical key index (0..80)"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-combo")
                .about("Bind up to 4 combo keycodes (mode 1) onto one key in RAM")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("index")
                        .long("index")
                        .value_parser(value_parser!(u8))
                        .required(true)
                        .help("Physical key index (0..80)"),
                )
                .arg(
                    Arg::new("codes")
                        .long("codes")
                        .value_name("C1,C2,...")
                        .required(true)
                        .help("1 to 4 comma-separated keycodes (e.g. -8,6 for LCtrl+C)"),
                )
                .arg(
                    Arg::new("trigger-original")
                        .long("trigger-original")
                        .action(ArgAction::SetTrue)
                        .help("Also emit the key's original main-layer binding"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("set-dks")
                .about("Bind a 48-byte DKS slot (mode 2) onto one key in RAM")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("index")
                        .long("index")
                        .value_parser(value_parser!(u8))
                        .required(true)
                        .help("Physical key index (0..80)"),
                )
                .arg(
                    Arg::new("action")
                        .long("action")
                        .value_name("CODE:B1,B2,B3,B4")
                        .action(ArgAction::Append)
                        .required(true)
                        .help("Action spec (up to 4): keycode and 4 band modes (off/long/short)"),
                )
                .arg(
                    Arg::new("top-um")
                        .long("top-um")
                        .value_parser(value_parser!(u16))
                        .default_value("1000")
                        .help("Top trigger travel in micrometers (100..3200)"),
                )
                .arg(
                    Arg::new("bottom-um")
                        .long("bottom-um")
                        .value_parser(value_parser!(u16))
                        .default_value("3000")
                        .help("Bottom trigger travel in micrometers (top+100..3300)"),
                )
                .arg(
                    Arg::new("single-time")
                        .long("single-time")
                        .value_parser(value_parser!(u16))
                        .default_value("1")
                        .help("Single press time unit (1..50)"),
                )
                .arg(
                    Arg::new("delay-time")
                        .long("delay-time")
                        .value_parser(value_parser!(u16))
                        .default_value("0")
                        .help("Delay time unit (0..10)"),
                )
                .arg(
                    Arg::new("random-time")
                        .long("random-time")
                        .value_parser(value_parser!(u16))
                        .default_value("0")
                        .help("Random delay time unit (0..10)"),
                )
                .arg(
                    Arg::new("trigger-original")
                        .long("trigger-original")
                        .action(ArgAction::SetTrue)
                        .help("Also emit the key's original main-layer binding"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("clear-advanced")
                .about("Reset one key's Combo/DKS bind mode back to Normal (0) in RAM")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("index")
                        .long("index")
                        .value_parser(value_parser!(u8))
                        .required(true)
                        .help("Physical key index (0..80)"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg.clone())
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("apply-preset")
                .about("Apply a built-in clean-room game preset in RAM")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("id")
                        .long("id")
                        .value_name("PRESET_ID")
                        .required(true)
                        .help("Preset ID (see `presets`)"),
                )
                .arg(
                    Arg::new("socd-ad")
                        .long("socd-ad")
                        .action(ArgAction::SetTrue)
                        .help("Enable A-D SOCD overlay when supported by the preset"),
                )
                .arg(backup_arg.clone())
                .arg(save_arg)
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("save")
                .about("Commit current RAM settings to keyboard flash (opcode 0x02)")
                .arg(path_arg.clone()),
        )
        .subcommand(
            Command::new("reboot")
                .about("Reboot the keyboard MCU via opcode 0xFF (discards unsaved RAM edits)")
                .arg(path_arg.clone())
                .arg(backup_arg.clone())
                .arg(
                    Arg::new("yes")
                        .long("yes")
                        .action(ArgAction::SetTrue)
                        .help("Confirm rebooting the connected keyboard"),
                ),
        )
        .subcommand(
            Command::new("calibrate")
                .about("Stream manual 0xFE calibration and optionally write verified ADC bounds")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("duration")
                        .long("duration")
                        .value_parser(value_parser!(u64).range(1..=120))
                        .default_value("12")
                        .help("Seconds to listen for full key presses (1..120)"),
                )
                .arg(
                    Arg::new("apply")
                        .long("apply")
                        .action(ArgAction::SetTrue)
                        .help("Write merged top_value/bot_value for calibrated keys (dry-run if omitted)"),
                )
                .arg(
                    Arg::new("no-save")
                        .long("no-save")
                        .action(ArgAction::SetTrue)
                        .help("Keep updated calibration bounds in RAM only instead of calling Save (0x02)"),
                )
                .arg(backup_arg)
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("full-backup")
                .about("Export a complete schema v3 backup (0x8007xxxx globals + all enabled profiles)")
                .arg(path_arg.clone())
                .arg(
                    Arg::new("out")
                        .long("out")
                        .value_name("FILE")
                        .required(true)
                        .help("Destination JSON file path"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("verify-uf2")
                .about("Strictly validate a local Rainy 75 RT .uf2 firmware file offline")
                .arg(
                    Arg::new("file")
                        .long("file")
                        .value_name("UF2_FILE")
                        .required(true)
                        .help("Path to a local .uf2 firmware file downloaded from WOBKEY"),
                )
                .arg(json_arg.clone()),
        )
        .subcommand(
            Command::new("flash-firmware")
                .about("Linux-only guarded DFU firmware flash (0xFC + RainyDLD UF2 write)")
                .arg(path_arg)
                .arg(
                    Arg::new("file")
                        .long("file")
                        .value_name("UF2_FILE")
                        .required(true)
                        .help("Local official .uf2 firmware file for Rainy 75 RT (36B0:352F)"),
                )
                .arg(
                    Arg::new("backup")
                        .long("backup")
                        .value_name("FILE")
                        .required(true)
                        .help("Destination JSON path for mandatory full schema v3 pre-flash backup"),
                )
                .arg(
                    Arg::new("yes")
                        .long("yes")
                        .action(ArgAction::SetTrue)
                        .help("Confirm irreversible firmware update and do not unplug USB during flashing"),
                )
                .arg(
                    Arg::new("allow-unknown-hash")
                        .long("allow-unknown-hash")
                        .action(ArgAction::SetTrue)
                        .help("Allow flashing a .uf2 whose SHA-256 is not in the verified official list"),
                )
                .arg(json_arg),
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
        Some(("serial", sub)) => cmd_serial(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_flag("json"),
        ),
        Some(("fw-status", sub)) => cmd_fw_status(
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
        Some(("presets", sub)) => {
            cmd_presets(sub.get_flag("json"));
            Ok(())
        }
        Some(("switches", sub)) => {
            cmd_switches(sub.get_flag("json"));
            Ok(())
        }
        Some(("telemetry", sub)) => cmd_telemetry(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<usize>("frames").expect("default"),
            sub.get_flag("json"),
        ),
        Some(("set-switch", sub)) => cmd_set_switch(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("keys").expect("required"),
            sub.get_one::<String>("type").expect("required"),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("set-auto-calib", sub)) => cmd_set_auto_calib(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("enabled").map(String::as_str) == Some("on"),
            !sub.get_flag("no-save"),
            sub.get_flag("json"),
        ),
        Some(("backup", sub)) => cmd_backup(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("out").expect("required"),
            sub.get_one::<String>("sections").map(String::as_str),
        ),
        Some(("import", sub)) => cmd_import(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("in").expect("required"),
            sub.get_one::<String>("sections").map(String::as_str),
            sub.get_flag("allow-firmware-mismatch"),
            sub.get_one::<String>("pre-backup").map(String::as_str),
            sub.get_flag("save"),
        ),
        Some(("switch-profile", sub)) => cmd_switch_profile(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u8>("profile").expect("required") - 1,
            sub.get_flag("json"),
        ),
        Some(("rename-profile", sub)) => cmd_rename_profile(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u8>("profile").expect("required") - 1,
            sub.get_one::<String>("name").expect("required"),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("set-profile-enabled", sub)) => cmd_set_profile_enabled(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u8>("profile").expect("required") - 1,
            sub.get_one::<String>("enabled").map(String::as_str) == Some("on"),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("restore", sub)) => cmd_restore(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("in").expect("required"),
            if sub.get_flag("keymap-only") {
                Some(BackupRestoreScope {
                    keymap: true,
                    lighting: false,
                    performance: false,
                    advanced: false,
                })
            } else if sub.get_flag("lighting-only") {
                Some(BackupRestoreScope {
                    keymap: false,
                    lighting: true,
                    performance: false,
                    advanced: false,
                })
            } else if sub.get_flag("performance-only") {
                Some(BackupRestoreScope {
                    keymap: false,
                    lighting: false,
                    performance: true,
                    advanced: false,
                })
            } else if sub.get_flag("advanced-only") {
                Some(BackupRestoreScope {
                    keymap: false,
                    lighting: false,
                    performance: false,
                    advanced: true,
                })
            } else {
                None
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
        Some(("set-performance", sub)) => cmd_set_performance(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("keys").expect("required"),
            sub.get_one::<String>("mode").map(String::as_str),
            sub.get_one::<u16>("normal-press-um").copied(),
            sub.get_one::<u16>("normal-return-um").copied(),
            sub.get_flag("allow-equal"),
            sub.get_one::<u16>("rt-press-um").copied(),
            sub.get_one::<u16>("rt-return-um").copied(),
            sub.get_one::<u16>("top-dead-um").copied(),
            sub.get_one::<u16>("bottom-dead-um").copied(),
            sub.get_one::<u16>("rt-pro-press-um").copied(),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("set-socd", sub)) => cmd_set_socd(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<u8>("index").copied(),
            sub.get_one::<i16>("code").copied(),
            sub.get_flag("clear"),
            sub.get_one::<String>("quick").map(String::as_str),
            sub.get_flag("clear-all"),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("read-advanced", sub)) => cmd_read_advanced(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u8>("index").expect("required"),
            sub.get_flag("json"),
        ),
        Some(("set-combo", sub)) => cmd_set_combo(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u8>("index").expect("required"),
            sub.get_one::<String>("codes").expect("required"),
            sub.get_flag("trigger-original"),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("set-dks", sub)) => cmd_set_dks(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u8>("index").expect("required"),
            sub.get_many::<String>("action")
                .expect("required")
                .map(String::as_str)
                .collect(),
            *sub.get_one::<u16>("top-um").expect("default"),
            *sub.get_one::<u16>("bottom-um").expect("default"),
            *sub.get_one::<u16>("single-time").expect("default"),
            *sub.get_one::<u16>("delay-time").expect("default"),
            *sub.get_one::<u16>("random-time").expect("default"),
            sub.get_flag("trigger-original"),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("clear-advanced", sub)) => cmd_clear_advanced(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u8>("index").expect("required"),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("apply-preset", sub)) => cmd_apply_preset(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("id").expect("required"),
            sub.get_flag("socd-ad"),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("save"),
            sub.get_flag("json"),
        ),
        Some(("save", sub)) => cmd_save(sub.get_one::<String>("path").map(String::as_str)),
        Some(("reboot", sub)) => cmd_reboot(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("yes"),
        ),
        Some(("calibrate", sub)) => cmd_calibrate(
            sub.get_one::<String>("path").map(String::as_str),
            *sub.get_one::<u64>("duration").expect("default"),
            sub.get_flag("apply"),
            !sub.get_flag("no-save"),
            sub.get_one::<String>("backup").map(String::as_str),
            sub.get_flag("json"),
        ),
        Some(("full-backup", sub)) => cmd_full_backup(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("out").expect("required"),
            sub.get_flag("json"),
        ),
        Some(("verify-uf2", sub)) => cmd_verify_uf2(
            sub.get_one::<String>("file").expect("required"),
            sub.get_flag("json"),
        ),
        Some(("flash-firmware", sub)) => cmd_flash_firmware(
            sub.get_one::<String>("path").map(String::as_str),
            sub.get_one::<String>("file").expect("required"),
            sub.get_one::<String>("backup").expect("required"),
            sub.get_flag("yes"),
            sub.get_flag("allow-unknown-hash"),
            sub.get_flag("json"),
        ),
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

fn cmd_presets(as_json: bool) {
    let list = game_presets();
    if as_json {
        print_json(&list);
        return;
    }
    println!("{:<18}  {:<8}  Description", "ID", "SOCD A-D");
    for item in list {
        println!(
            "{:<18}  {:<8}  {} - {}",
            item.id,
            if item.supports_socd_ad { "yes" } else { "no" },
            item.name,
            item.description
        );
    }
}

fn cmd_switches(as_json: bool) {
    let list = fixed_switch_presets();
    if as_json {
        print_json(&list);
        return;
    }
    println!("{:>3}  {:<28}  Travel", "ID", "Name");
    for item in list {
        println!(
            "{:>3}  {:<28}  {:.3} mm",
            item.raw_id,
            item.name,
            f64::from(item.travel_um) / 1000.0
        );
    }
}

fn cmd_telemetry(hid_path: Option<&str>, target_frames: usize, as_json: bool) -> Result<(), Error> {
    if target_frames == 0 {
        return Err(Error::InvalidParameter(
            "--frames must be at least 1".to_owned(),
        ));
    }

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let switches = client.read_switch_bodies()?;
    let mut frames = Vec::with_capacity(target_frames);
    let mut last_hb = Instant::now() - Duration::from_secs(2);
    let deadline = Instant::now() + Duration::from_millis((target_frames as u64) * 120 + 2000);

    while frames.len() < target_frames && Instant::now() < deadline {
        if last_hb.elapsed() >= Duration::from_millis(900) {
            client.send_heartbeat()?;
            last_hb = Instant::now();
        }
        if let Some(frame) = client.poll_telemetry_frame(Duration::from_millis(80))? {
            if !as_json {
                let (peak_idx, peak_um) = frame
                    .heights_um
                    .iter()
                    .enumerate()
                    .max_by_key(|&(_, h)| h)
                    .map(|(i, &h)| (i, h))
                    .unwrap_or((0, 0));
                let max_travel = switches[peak_idx].travel_um().unwrap_or(3375);
                let pct = compute_travel_percent(peak_um, max_travel);
                println!(
                    "frame {:>3}/{:<3} | peak key #{:<2} = {:.3} mm ({:>3}%) | raw>>4={}",
                    frames.len() + 1,
                    target_frames,
                    peak_idx,
                    f64::from(peak_um) / 1000.0,
                    pct,
                    frame.raw_adc[peak_idx] >> 4
                );
            }
            frames.push(frame);
        }
    }
    client.disconnect();

    if frames.is_empty() {
        return Err(Error::Timeout {
            attempts: 1,
            timeout_ms: 2000,
        });
    }
    if as_json {
        print_json(&frames);
    }
    Ok(())
}

fn cmd_set_switch(
    hid_path: Option<&str>,
    keys_spec: &str,
    type_str: &str,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let key_indices = parse_key_spec(keys_spec)?;
    let switch_type = match type_str {
        "rgb-magneto" => SwitchType::RgbMagneto,
        "magneto" => SwitchType::Magneto,
        "ciyu-pro" => SwitchType::CiYuPro,
        "tianwang" => SwitchType::TianWangGaming,
        other => {
            return Err(Error::InvalidParameter(format!(
                "unsupported switch type '{other}'"
            )));
        }
    };

    eprintln!(
        "warning: recalibrate the keyboard after physically replacing magnetic switches (offline calibration: hold C while plugging in USB, press keys, then F+N+S to save)"
    );

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let switches = client.set_switch_bodies(&key_indices, switch_type)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&switches);
        return Ok(());
    }

    println!(
        "Updated {} key(s) to switch '{}' [{}].",
        key_indices.len(),
        switch_type.display_name(),
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_set_auto_calib(
    hid_path: Option<&str>,
    enabled: bool,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let calib = client.set_auto_calibration(enabled, save)?;
    client.disconnect();

    if as_json {
        print_json(&calib);
        return Ok(());
    }

    println!(
        "Auto-calibration is now {} [{}].",
        on_off(calib.auto_calibration_enabled),
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn parse_key_spec(spec: &str) -> Result<Vec<u8>, Error> {
    match spec.trim().to_ascii_lowercase().as_str() {
        "all" => Ok((0..KEY_COUNT as u8).collect()),
        "wasd" => Ok(vec![32, 46, 47, 48]),
        "numbers" => Ok((16..=25).collect()),
        "alphas" => Ok(vec![
            31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 46, 47, 48, 49, 50, 51, 52, 53, 54, 60, 61, 62,
            63, 64, 65, 66,
        ]),
        raw => {
            let mut out = Vec::new();
            for part in raw.split(',') {
                let trimmed = part.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let idx: u8 = trimmed.parse().map_err(|_| {
                    Error::InvalidParameter(format!("invalid key index '{trimmed}'"))
                })?;
                if usize::from(idx) >= KEY_COUNT {
                    return Err(Error::InvalidParameter(format!(
                        "key index {idx} out of range 0..{KEY_COUNT}"
                    )));
                }
                if !out.contains(&idx) {
                    out.push(idx);
                }
            }
            if out.is_empty() {
                return Err(Error::InvalidParameter(
                    "specify at least one key index".to_owned(),
                ));
            }
            Ok(out)
        }
    }
}

fn parse_dks_band(token: &str) -> Result<DksTriggerMode, Error> {
    match token.trim().to_ascii_lowercase().as_str() {
        "off" | "0" => Ok(DksTriggerMode::Off),
        "long" | "1" => Ok(DksTriggerMode::Long),
        "short" | "2" => Ok(DksTriggerMode::Short),
        other => Err(Error::InvalidParameter(format!(
            "invalid DKS band mode '{other}' (expected off, long, or short)"
        ))),
    }
}

fn parse_dks_action(spec: &str) -> Result<DksActionInput, Error> {
    let (code_str, bands_str) = spec.split_once(':').ok_or_else(|| {
        Error::InvalidParameter(format!(
            "invalid --action '{spec}' (expected CODE:B1,B2,B3,B4)"
        ))
    })?;
    let keycode: i16 = code_str.trim().parse().map_err(|_| {
        Error::InvalidParameter(format!("invalid action keycode '{code_str}' in '{spec}'"))
    })?;
    let parts: Vec<&str> = bands_str.split(',').collect();
    if parts.len() != 4 {
        return Err(Error::InvalidParameter(format!(
            "expected 4 comma-separated bands in '{spec}', got {}",
            parts.len()
        )));
    }
    let bands = [
        parse_dks_band(parts[0])?,
        parse_dks_band(parts[1])?,
        parse_dks_band(parts[2])?,
        parse_dks_band(parts[3])?,
    ];
    Ok(DksActionInput { keycode, bands })
}

fn write_backup_file(path: &str, backup: &ConfigBackup) -> Result<(), Error> {
    let json = serde_json::to_string_pretty(backup)
        .map_err(|err| Error::Transport(format!("failed to serialize backup: {err}")))?;
    fs::write(path, json)
        .map_err(|err| Error::Transport(format!("failed to write backup '{path}': {err}")))
}

fn parse_sections_spec(spec: &str) -> Result<BackupRestoreScope, Error> {
    let mut scope = BackupRestoreScope {
        keymap: false,
        lighting: false,
        performance: false,
        advanced: false,
    };
    for part in spec.split(',') {
        match part.trim().to_ascii_lowercase().as_str() {
            "" => continue,
            "keymap" => scope.keymap = true,
            "lighting" => scope.lighting = true,
            "performance" => scope.performance = true,
            "advanced" => scope.advanced = true,
            other => {
                return Err(Error::InvalidParameter(format!(
                    "unknown section '{other}' (expected keymap, lighting, performance, or advanced)"
                )));
            }
        }
    }
    if scope.is_empty() {
        return Err(Error::InvalidParameter(
            "specify at least one section in --sections".to_owned(),
        ));
    }
    Ok(scope)
}

fn cmd_backup(hid_path: Option<&str>, out_path: &str, sections: Option<&str>) -> Result<(), Error> {
    let scope = match sections {
        Some(spec) => parse_sections_spec(spec)?,
        None => BackupRestoreScope::default(),
    };
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let backup = client.export_backup_sections(scope)?;
    client.disconnect();
    write_backup_file(out_path, &backup)?;
    println!(
        "Backup saved to {out_path} (schema v{}, firmware {}, profile #{} '{}', sections: keymap={}, lighting={}, performance={}, advanced={}).",
        backup.schema_version,
        backup.firmware_display,
        backup.active_profile_index + 1,
        backup.active_profile_name,
        scope.keymap,
        scope.lighting,
        scope.performance,
        scope.advanced
    );
    Ok(())
}

fn cmd_import(
    hid_path: Option<&str>,
    in_path: &str,
    sections: Option<&str>,
    allow_firmware_mismatch: bool,
    pre_backup_path: Option<&str>,
    save: bool,
) -> Result<(), Error> {
    let content = fs::read_to_string(in_path)
        .map_err(|err| Error::InvalidParameter(format!("failed to read '{in_path}': {err}")))?;
    let backup: ConfigBackup = serde_json::from_str(&content)
        .map_err(|err| Error::InvalidParameter(format!("invalid backup JSON: {err}")))?;
    backup.validate()?;

    let scope = match sections {
        Some(spec) => parse_sections_spec(spec)?,
        None => backup.available_sections(),
    };

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let result = client.import_config(
        &backup,
        ImportOptions {
            scope,
            save,
            allow_firmware_mismatch,
        },
    )?;
    client.disconnect();

    if let Some(out) = pre_backup_path {
        write_backup_file(out, &result.pre_import_backup)?;
    }

    println!(
        "Imported config from {in_path} (keymap={}, lighting={}, performance={}, advanced={}, saved_to_flash={save}).",
        scope.keymap, scope.lighting, scope.performance, scope.advanced
    );
    Ok(())
}

fn cmd_switch_profile(
    hid_path: Option<&str>,
    profile_index: u8,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let snapshot = client.switch_profile(profile_index)?;
    client.disconnect();

    if as_json {
        print_json(&snapshot);
        return Ok(());
    }

    let name = snapshot
        .profiles
        .profiles
        .get(usize::from(snapshot.profiles.active_index))
        .map(|slot| slot.name.as_str())
        .unwrap_or("-");
    println!(
        "Switched active profile to #{} '{name}'.",
        snapshot.profiles.active_index + 1
    );
    Ok(())
}

fn cmd_rename_profile(
    hid_path: Option<&str>,
    profile_index: u8,
    name: &str,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let profiles = client.set_profile_name(profile_index, name)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&profiles);
        return Ok(());
    }

    println!(
        "Renamed profile #{} -> '{}' [{}].",
        profile_index + 1,
        profiles.profiles[usize::from(profile_index)].name,
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_set_profile_enabled(
    hid_path: Option<&str>,
    profile_index: u8,
    enabled: bool,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let profiles = client.set_profile_enabled(profile_index, enabled)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&profiles);
        return Ok(());
    }

    println!(
        "Profile #{} is now {} [{}].",
        profile_index + 1,
        if enabled { "enabled" } else { "disabled" },
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_restore(
    hid_path: Option<&str>,
    in_path: &str,
    explicit_scope: Option<BackupRestoreScope>,
    save: bool,
) -> Result<(), Error> {
    let content = fs::read_to_string(in_path)
        .map_err(|err| Error::InvalidParameter(format!("failed to read '{in_path}': {err}")))?;
    let backup: ConfigBackup = serde_json::from_str(&content)
        .map_err(|err| Error::InvalidParameter(format!("invalid backup JSON: {err}")))?;
    backup.validate()?;

    let scope = explicit_scope.unwrap_or_else(|| BackupRestoreScope::for_backup(&backup));

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let _snapshot = client.restore_backup(&backup, scope, save)?;
    client.disconnect();

    println!(
        "Restored backup from {in_path} (schema v{}, keymap={}, lighting={}, performance={}, advanced={}, saved_to_flash={save}).",
        backup.schema_version, scope.keymap, scope.lighting, scope.performance, scope.advanced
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

#[allow(clippy::too_many_arguments)]
fn cmd_set_performance(
    hid_path: Option<&str>,
    keys_spec: &str,
    mode_str: Option<&str>,
    normal_press_um: Option<u16>,
    normal_return_um: Option<u16>,
    allow_equal_normal: bool,
    rt_press_um: Option<u16>,
    rt_return_um: Option<u16>,
    top_dead_zone_um: Option<u16>,
    bottom_dead_zone_um: Option<u16>,
    rt_pro_initial_press_um: Option<u16>,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let key_indices = parse_key_spec(keys_spec)?;
    let mode = match mode_str {
        Some("normal") => Some(KeyMode::Normal),
        Some("rt") => Some(KeyMode::RapidTrigger),
        Some("rt-pro") => Some(KeyMode::RapidTriggerPro),
        Some(other) => {
            return Err(Error::InvalidParameter(format!(
                "unsupported mode '{other}'"
            )));
        }
        None => None,
    };

    if rt_press_um.is_some_and(|v| v <= RT_SENSITIVITY_WARN_UM)
        || rt_return_um.is_some_and(|v| v <= RT_SENSITIVITY_WARN_UM)
    {
        eprintln!(
            "warning: Rapid Trigger sensitivity <= {:.2} mm may cause unintended activations",
            f64::from(RT_SENSITIVITY_WARN_UM) / 1000.0
        );
    }

    let update = PerformanceUpdate {
        key_indices: key_indices.clone(),
        mode,
        normal_press_um,
        normal_return_um,
        allow_equal_normal,
        rt_press_um,
        rt_return_um,
        top_dead_zone_um,
        bottom_dead_zone_um,
        rt_pro_initial_press_um,
    };

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let perf = client.apply_performance_update(&update)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&perf);
        return Ok(());
    }

    let first = usize::from(key_indices[0]);
    println!(
        "Updated {} key(s) (first #{first}: {:?}, Normal {:.3}/{:.3} mm, RT {:.3}/{:.3} mm, Dead {:.3}/{:.3} mm, Pro {:.3} mm) [{}].",
        key_indices.len(),
        perf.modes[first],
        f64::from(perf.normal_press_um[first]) / 1000.0,
        f64::from(perf.normal_return_um[first]) / 1000.0,
        f64::from(perf.rt_press_um[first]) / 1000.0,
        f64::from(perf.rt_return_um[first]) / 1000.0,
        f64::from(perf.top_dead_zone_um[first]) / 1000.0,
        f64::from(perf.bottom_dead_zone_um[first]) / 1000.0,
        f64::from(perf.rt_pro_initial_press_um[first]) / 1000.0,
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn cmd_set_socd(
    hid_path: Option<&str>,
    index: Option<u8>,
    code: Option<i16>,
    clear: bool,
    quick: Option<&str>,
    clear_all: bool,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    if index.is_none() && quick.is_none() && !clear_all {
        return Err(Error::InvalidParameter(
            "specify --index (--code|--clear), --quick <ad|ws>, or --clear-all".to_owned(),
        ));
    }
    if index.is_some() && code.is_none() && !clear {
        return Err(Error::InvalidParameter(
            "specify --code <n> or --clear with --index".to_owned(),
        ));
    }

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let keymap = if clear_all {
        client.clear_all_socd_overrides()?
    } else if let Some(pair) = quick {
        let p = match pair {
            "ad" => SocdQuickPair::Ad,
            _ => SocdQuickPair::Ws,
        };
        client.apply_socd_quick_setup(p)?
    } else {
        let idx = index.expect("checked");
        if clear {
            client.clear_socd_override(idx)?
        } else {
            client.set_socd_override(idx, code.expect("checked"))?
        }
    };

    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&keymap);
        return Ok(());
    }

    let active = keymap
        .keys
        .iter()
        .filter(|k| k.socd_override_code != KEYCODE_EMPTY)
        .count();
    println!(
        "Updated SOCD overrides ({active} active) [{}].",
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_read_advanced(hid_path: Option<&str>, index: u8, as_json: bool) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let slot = client.read_advanced_key_slot(index)?;
    client.disconnect();

    if as_json {
        print_json(&slot);
        return Ok(());
    }

    println!(
        "Key #{index} | Mode: {:?} | Trigger Original: {}",
        slot.bind_mode,
        on_off(slot.trigger_original)
    );
    println!("  Combo keys: {:?}", slot.combo_labels);
    println!(
        "  DKS travel: top {:.2} mm, bottom {:.2} mm | Timing: single={}, delay={}, random={}",
        f64::from(slot.top_travel_um) / 1000.0,
        f64::from(slot.bottom_travel_um) / 1000.0,
        slot.single_press_time,
        slot.delay_time,
        slot.random_delay_time
    );
    for (i, action) in slot.dks_actions.iter().enumerate() {
        println!(
            "  DKS action #{}: {} ({}) -> {:?}",
            i + 1,
            action.label,
            action.keycode,
            action.bands
        );
    }
    Ok(())
}

fn cmd_set_combo(
    hid_path: Option<&str>,
    index: u8,
    codes_raw: &str,
    trigger_original: bool,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let mut keycodes = [KEYCODE_EMPTY; 4];
    let parts: Vec<&str> = codes_raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() || parts.len() > 4 {
        return Err(Error::InvalidParameter(format!(
            "expected 1 to 4 comma-separated keycodes, got {}",
            parts.len()
        )));
    }
    for (i, part) in parts.iter().enumerate() {
        keycodes[i] = part
            .parse::<i16>()
            .map_err(|_| Error::InvalidParameter(format!("invalid keycode '{part}'")))?;
    }

    let cfg = ComboKeyConfig {
        keycodes,
        trigger_original,
    };

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let (_keymap, slot) = client.set_combo_key(index, &cfg)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&slot);
        return Ok(());
    }

    println!(
        "Set Combo key #{index} -> {:?} (trigger_original={trigger_original}) [{}].",
        slot.combo_labels,
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn cmd_set_dks(
    hid_path: Option<&str>,
    index: u8,
    action_specs: Vec<&str>,
    top_travel_um: u16,
    bottom_travel_um: u16,
    single_press_time: u16,
    delay_time: u16,
    random_delay_time: u16,
    trigger_original: bool,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    if action_specs.is_empty() || action_specs.len() > 4 {
        return Err(Error::InvalidParameter(format!(
            "expected 1 to 4 --action specs, got {}",
            action_specs.len()
        )));
    }
    let mut actions = [DksActionInput {
        keycode: KEYCODE_EMPTY,
        bands: [DksTriggerMode::Off; 4],
    }; 4];
    for (i, spec) in action_specs.iter().enumerate() {
        actions[i] = parse_dks_action(spec)?;
    }

    let cfg = DksKeyConfig {
        actions,
        top_travel_um,
        bottom_travel_um,
        single_press_time,
        delay_time,
        random_delay_time,
        trigger_original,
    };

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let (_keymap, slot) = client.set_dks_key(index, &cfg)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&slot);
        return Ok(());
    }

    println!(
        "Set DKS key #{index} (top {:.2} mm, bottom {:.2} mm, trigger_original={trigger_original}) [{}].",
        f64::from(slot.top_travel_um) / 1000.0,
        f64::from(slot.bottom_travel_um) / 1000.0,
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_clear_advanced(
    hid_path: Option<&str>,
    index: u8,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let keymap = client.clear_advanced_key(index)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    let updated = &keymap.keys[usize::from(index)];
    if as_json {
        print_json(updated);
        return Ok(());
    }

    println!(
        "Cleared advanced bind mode on key #{index} -> {:?} [{}].",
        updated.bind_mode,
        if save { "saved to flash" } else { "RAM only" }
    );
    Ok(())
}

fn cmd_apply_preset(
    hid_path: Option<&str>,
    preset_id: &str,
    enable_socd_ad: bool,
    backup_out: Option<&str>,
    save: bool,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
    }

    let snapshot = client.apply_game_preset(preset_id, enable_socd_ad)?;
    if save {
        client.save_to_flash()?;
    }
    client.disconnect();

    if as_json {
        print_json(&snapshot);
        return Ok(());
    }

    println!(
        "Applied preset '{preset_id}' (socd_ad={enable_socd_ad}) [{}].",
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

fn cmd_reboot(
    hid_path: Option<&str>,
    backup_out: Option<&str>,
    confirmed: bool,
) -> Result<(), Error> {
    if !confirmed {
        return Err(Error::InvalidParameter(
            "pass --yes to confirm rebooting the keyboard (unsaved RAM edits will be discarded)"
                .to_owned(),
        ));
    }

    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    if let Some(out) = backup_out {
        let backup = client.export_backup()?;
        write_backup_file(out, &backup)?;
        println!("Pre-reboot backup saved to {out}.");
    }
    client.reboot_keyboard()?;
    println!("Reboot command (0xFF) sent. Wait ~2.5 s for USB re-enumeration before reconnecting.");
    Ok(())
}

fn cmd_calibrate(
    hid_path: Option<&str>,
    duration_secs: u64,
    apply: bool,
    save: bool,
    backup_out: Option<&str>,
    as_json: bool,
) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let existing = client.read_calibration_config()?;
    if let Some(out) = backup_out {
        let json = serde_json::to_string_pretty(&existing)
            .map_err(|err| Error::Transport(format!("failed to serialize calibration: {err}")))?;
        fs::write(out, json).map_err(|err| {
            Error::Transport(format!("failed to write calibration backup '{out}': {err}"))
        })?;
        if !as_json {
            println!("Saved pre-calibration ADC bounds to {out}.");
        }
    }

    if !as_json {
        println!(
            "Manual calibration started (0xFE) for {duration_secs}s. Press keys fully to bottom-out..."
        );
    }

    let mut acc = CalibrationAccumulator::new();
    client.start_calibration_stream()?;
    let started = Instant::now();
    let deadline = started + Duration::from_secs(duration_secs);
    let mut retried = false;
    let mut last_count = 0usize;

    while Instant::now() < deadline {
        match client.poll_telemetry_frame(Duration::from_millis(50))? {
            Some(frame) => {
                let snap = acc.ingest_raw(&frame.raw_adc)?;
                if !as_json && snap.calibrated_count != last_count {
                    last_count = snap.calibrated_count;
                    println!(
                        "  calibrated {}/{} key(s) (frames={})",
                        snap.calibrated_count, KEY_COUNT, snap.frames_received
                    );
                }
            }
            None => {
                if !retried
                    && acc.snapshot(true).frames_received == 0
                    && started.elapsed() >= Duration::from_millis(250)
                {
                    retried = true;
                    client.start_calibration_stream()?;
                }
            }
        }
    }

    client.stop_calibration_stream()?;
    let final_snap = acc.snapshot(false);

    if !apply {
        client.disconnect();
        if as_json {
            print_json(&final_snap);
            return Ok(());
        }
        println!(
            "Dry run finished: {} frame(s), {}/{} key(s) passed >7000 ADC span. Re-run with --apply to write bounds.",
            final_snap.frames_received, final_snap.calibrated_count, KEY_COUNT
        );
        return Ok(());
    }

    std::thread::sleep(Duration::from_millis(100));
    let fresh_existing = client.read_calibration_config()?;
    let merged = acc.merge_into(&fresh_existing)?;
    let written = client.write_calibration_bounds(&merged.top_adc, &merged.bottom_adc, save)?;
    client.disconnect();

    if as_json {
        print_json(&serde_json::json!({
            "updatedKeys": merged.updated_keys,
            "savedToFlash": save,
            "calibration": written,
        }));
        return Ok(());
    }

    println!(
        "Calibration applied to {} key(s) and verified [{}].",
        merged.updated_keys.len(),
        if save { "saved to flash" } else { "RAM only" }
    );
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
        "MCU Serial:     {}",
        summary.hardware_serial.as_deref().unwrap_or("-")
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

fn cmd_serial(path: Option<&str>, as_json: bool) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(path)?;
    let serial = client.read_hardware_serial()?;
    client.disconnect();
    if as_json {
        print_json(&serde_json::json!({ "hardwareSerial": serial }));
        return Ok(());
    }
    println!("{serial}");
    Ok(())
}

fn cmd_fw_status(path: Option<&str>, as_json: bool) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(path)?;
    let status = client.read_firmware_status()?;
    client.disconnect();
    if as_json {
        print_json(&status);
        return Ok(());
    }
    let edition = match status.edition {
        FirmwareEdition::Standard => "Standard",
        FirmwareEdition::NetBar => "NetBar",
        FirmwareEdition::Unknown => "Unknown",
    };
    println!(
        "Firmware:         {} (packed {})",
        status.current.display, status.current.packed
    );
    println!("Edition (0x74):   {edition}");
    println!("Recommended UF2:  {}", status.recommended_file);
    println!(
        "Update status:    {}",
        if status.update_available {
            format!(
                "update available -> v0.0.{}",
                status.current.latest_known_packed
            )
        } else {
            "up to date".to_owned()
        }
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

fn cmd_full_backup(path: Option<&str>, out_path: &str, as_json: bool) -> Result<(), Error> {
    let (_device, mut client) = Rainy75RtClient::connect(path)?;
    let full = client.export_full_device_backup()?;
    client.disconnect();

    let text = serde_json::to_string_pretty(&full)
        .map_err(|err| Error::InvalidParameter(format!("failed serializing full backup: {err}")))?;
    fs::write(out_path, &text)
        .map_err(|err| Error::Transport(format!("failed writing '{out_path}': {err}")))?;

    if as_json {
        print_json(&full);
        return Ok(());
    }

    println!(
        "Full schema v{} backup written to {out_path} (firmware {}, {} enabled profile(s), 81 calibration bounds + switches).",
        full.schema_version,
        full.firmware_display,
        full.profiles.len()
    );
    Ok(())
}

fn cmd_verify_uf2(file_path: &str, as_json: bool) -> Result<(), Error> {
    let bytes = fs::read(file_path)
        .map_err(|err| Error::Transport(format!("failed reading '{file_path}': {err}")))?;
    let info = validate_uf2_image(&bytes)?;
    if as_json {
        print_json(&info);
        return Ok(());
    }

    let edition = match info.edition {
        FirmwareEdition::Standard => "Standard",
        FirmwareEdition::NetBar => "NetBar",
        FirmwareEdition::Unknown => "Unknown",
    };
    println!("UF2 file:        {file_path}");
    println!(
        "Size / blocks:   {} bytes ({} blocks)",
        info.file_size, info.block_count
    );
    println!(
        "Flash range:     0x{:08X}..0x{:08X} (family 0x{:08X})",
        info.start_address, info.end_address, info.family_id
    );
    println!("Edition / USB:   {edition} ({:?})", info.product_string);
    println!("SHA-256:         {}", info.sha256);
    println!(
        "Official hash:   {}",
        info.known_label
            .as_deref()
            .unwrap_or("UNVERIFIED (not in known official SHA-256 list)")
    );
    Ok(())
}

fn cmd_flash_firmware(
    hid_path: Option<&str>,
    file_path: &str,
    backup_out: &str,
    confirmed: bool,
    allow_unknown_hash: bool,
    as_json: bool,
) -> Result<(), Error> {
    let support = firmware_flash_support();
    if !support.active_flash_supported {
        return Err(Error::InvalidParameter(support.reason.unwrap_or_else(
            || "active DFU flashing is not supported on this platform".to_owned(),
        )));
    }
    if !confirmed {
        return Err(Error::InvalidParameter(
            "refusing to flash firmware without --yes confirmation (firmware updates are irreversible; do not unplug USB during flashing)"
                .to_owned(),
        ));
    }

    let bytes = fs::read(file_path)
        .map_err(|err| Error::Transport(format!("failed reading '{file_path}': {err}")))?;
    let uf2 = validate_uf2_image(&bytes)?;

    let (device, mut client) = Rainy75RtClient::connect(hid_path)?;
    let status = client.read_firmware_status()?;
    verify_uf2_compatible_with_device(
        &uf2,
        status.edition,
        device.product.as_deref(),
        allow_unknown_hash,
    )?;

    let full_backup = client.export_full_device_backup()?;
    let backup_json = serde_json::to_string_pretty(&full_backup).map_err(|err| {
        Error::InvalidParameter(format!("failed serializing pre-flash backup: {err}"))
    })?;
    fs::write(backup_out, &backup_json)
        .map_err(|err| Error::Transport(format!("failed writing '{backup_out}': {err}")))?;
    if fs::metadata(backup_out)
        .map(|meta| meta.len() == 0)
        .unwrap_or(true)
    {
        return Err(Error::Transport(format!(
            "pre-flash backup verification failed for '{backup_out}'"
        )));
    }

    if !as_json {
        eprintln!(
            "Pre-flash full backup saved to {backup_out}. Entering DFU mode (0xFC) - DO NOT unplug USB..."
        );
    }

    client.enter_dfu_mode()?;
    let filename = std::path::Path::new(file_path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("firmware.uf2");
    let bootloader = wait_and_flash_linux_dfu(&bytes, filename, Duration::from_secs(15))?;

    let (_re_dev, mut re_client) = Rainy75RtClient::connect(None)?;
    let current_firmware = re_client.read_firmware_version()?;
    re_client.disconnect();

    let result = FirmwareFlashResult {
        previous_firmware: status.current,
        current_firmware,
        uf2,
        bootloader,
        backup_path: backup_out.to_owned(),
    };

    if as_json {
        print_json(&result);
        return Ok(());
    }

    println!(
        "Firmware update complete: {} -> {} (bootloader {}, volume {:?}, pre-flash backup: {}).",
        result.previous_firmware.display,
        result.current_firmware.display,
        result.bootloader.bootloader,
        result
            .bootloader
            .volume_label
            .as_deref()
            .unwrap_or("RainyDLD"),
        result.backup_path
    );
    Ok(())
}
