#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
fn native_health() -> spike_core::Health {
    spike_core::health()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![native_health])
        .run(tauri::generate_context!())
        .expect("error while running Player Notes P0 shell");
}
