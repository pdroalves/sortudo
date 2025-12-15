// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;
use sortudo_service::start_sortudo_service;

mod sortudo_service;

fn main() {
    // Start the backend server in a separate thread
    let _server_handle = start_sortudo_service();
    
    // Wait a bit for server to start
    std::thread::sleep(std::time::Duration::from_secs(2));
    
    tauri::Builder::default()
        .setup(|_app| {
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

