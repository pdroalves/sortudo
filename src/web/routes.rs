use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::services::ServeDir;

use super::handlers::{self, AppState};

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // Pages
        .route("/", get(handlers::index))
        .route("/history", get(handlers::history))
        .route("/stats", get(handlers::statistics))
        .route("/ticket", get(handlers::ticket_page))
        .route("/ticket/check", post(handlers::check_ticket))
        .route("/ticket/check-manual", post(handlers::check_ticket_manual))
        // API
        .route("/api/contest/:game/:id", get(handlers::get_contest))
        // Static files
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}

