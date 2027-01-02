#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;

use crate::state::AppState;

fn main() {
    tracing_subscriber::fmt::init();
    tracing::info!("Starting Rainy 75 RT Configurator");

    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::detect_devices,
            commands::get_supported_keycodes,
            commands::get_dynamic_effects,
            commands::get_game_presets,
            commands::get_switch_presets,
            commands::connect_device,
            commands::disconnect_device,
            commands::get_connection_status,
            commands::get_device_info,
            commands::get_firmware_status,
            commands::read_device_config,
            commands::set_key_mapping,
            commands::clear_key_mapping,
            commands::update_lighting_global,
            commands::update_per_key_lighting,
            commands::save_to_flash,
            commands::reboot_keyboard,
            commands::export_config_backup,
            commands::export_config_sections,
            commands::restore_config_backup,
            commands::import_config,
            commands::switch_profile,
            commands::set_profile_name,
            commands::set_profile_enabled,
            commands::update_performance,
            commands::set_socd_override,
            commands::clear_socd_override,
            commands::apply_socd_quick_setup,
            commands::clear_all_socd_overrides,
            commands::read_advanced_key_slot,
            commands::set_combo_key,
            commands::set_dks_key,
            commands::clear_advanced_key,
            commands::apply_game_preset,
            commands::set_switch_bodies,
            commands::set_auto_calibration,
            commands::start_key_tester,
            commands::stop_key_tester,
            commands::start_manual_calibration,
            commands::cancel_manual_calibration,
            commands::finish_manual_calibration,
            commands::restore_calibration_bounds,
            commands::get_firmware_flash_support,
            commands::validate_uf2_file,
            commands::export_full_backup_to_disk,
            commands::flash_firmware_uf2,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Rainy 75 RT Configurator");
}
