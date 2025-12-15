// Wrapper to run the Sortudo service from Tauri
use std::sync::Arc;
use tokio::runtime::Runtime;
use std::thread;

pub fn start_sortudo_service() -> thread::JoinHandle<()> {
    thread::spawn(|| {
        let rt = Runtime::new().expect("Failed to create Tokio runtime");
        rt.block_on(async {
            if let Err(e) = sortudo::run_lottery_service().await {
                eprintln!("Sortudo service error: {}", e);
            }
        });
    })
}

