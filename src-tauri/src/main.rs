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
            commands::connect_device,
            commands::disconnect_device,
            commands::get_connection_status,
            commands::get_device_info,
            commands::read_device_config,
            commands::set_key_mapping,
            commands::clear_key_mapping,
            commands::update_lighting_global,
            commands::update_per_key_lighting,
            commands::save_to_flash,
            commands::export_config_backup,
            commands::restore_config_backup,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Rainy 75 RT Configurator");
}
