#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tracing_subscriber::fmt::init();
    tracing::info!("Starting Rainy 75 RT Configurator");
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("Failed to run Rainy 75 RT Configurator");
}
