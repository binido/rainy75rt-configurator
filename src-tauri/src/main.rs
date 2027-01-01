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
            commands::connect_device,
            commands::disconnect_device,
            commands::get_connection_status,
            commands::get_device_info,
            commands::read_device_config,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Rainy 75 RT Configurator");
}
