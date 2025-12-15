// Library entry point for embedding in desktop apps
pub mod config;
pub mod db;
pub mod lottery;
pub mod ocr;
pub mod scheduler;
pub mod web;

pub use config::Config;
pub use db::Repository;
pub use scheduler::{initial_data_load, LotteryScheduler};
pub use web::{create_router, AppState};

use std::sync::Arc;
use anyhow::Result;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

pub async fn run_lottery_service() -> Result<()> {
    // Initialize logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    info!("Starting Sortudo...");

    // Load configuration
    let config = Arc::new(Config::from_env());
    info!("Server will listen on {}", config.server_addr());

    // Initialize database
    let repo = Arc::new(Repository::new(&config.database_url).await?);
    repo.run_migrations().await?;
    info!("Database initialized");

    // Load initial data in background
    let init_config = config.clone();
    let init_repo = repo.clone();
    tokio::spawn(async move {
        if let Err(e) = initial_data_load(&init_config, &init_repo).await {
            tracing::error!("Failed to load initial data: {}", e);
        }
    });

    // Start scheduler
    let sched_config = config.clone();
    let sched_repo = repo.clone();
    let scheduler = LotteryScheduler::new(sched_config, sched_repo).await?;
    scheduler.start().await?;
    info!("Scheduler started");

    // Create web app
    let app_state = Arc::new(AppState::new(repo));
    let app = create_router(app_state);

    // Start server
    let addr = config.server_addr();
    info!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

