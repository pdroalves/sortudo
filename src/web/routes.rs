use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::services::{ServeDir, ServeFile};

use super::handlers::{self, AppState};

pub fn create_router(state: Arc<AppState>) -> Router {
    let has_spa = std::path::Path::new("frontend/dist/index.html").exists();

    let mut router = Router::new()
        // JSON API
        .route("/api/latest/:game", get(handlers::api_latest))
        .route("/api/history/:game", get(handlers::api_history))
        .route("/api/stats/:game", get(handlers::api_stats))
        .route("/api/check-ticket", post(handlers::api_check_ticket))
        .route("/api/game/:game", get(handlers::api_game_info))
        .route("/api/contest/:game/:id", get(handlers::get_contest))
        // Legacy HTML pages (always available at /legacy)
        .route("/legacy", get(handlers::index))
        .route("/legacy/history", get(handlers::history))
        .route("/legacy/stats", get(handlers::statistics))
        .route("/legacy/ticket", get(handlers::ticket_page))
        .route("/legacy/ticket/check", post(handlers::check_ticket))
        .route("/legacy/ticket/check-manual", post(handlers::check_ticket_manual));

    if !has_spa {
        router = router
            .route("/", get(handlers::index))
            .route("/history", get(handlers::history))
            .route("/stats", get(handlers::statistics))
            .route("/ticket", get(handlers::ticket_page))
            .route("/ticket/check", post(handlers::check_ticket))
            .route("/ticket/check-manual", post(handlers::check_ticket_manual));
    }

    let mut router = router
        .nest_service("/static", ServeDir::new("static"))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .with_state(state);

    if has_spa {
        router = router.fallback_service(
            ServeDir::new("frontend/dist")
                .fallback(ServeFile::new("frontend/dist/index.html")),
        );
    }

    router
}
