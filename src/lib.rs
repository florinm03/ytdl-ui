pub mod config;
pub mod error;
pub mod helpers;
pub mod models;
pub mod routes;
pub mod state;
pub mod templates;

use crate::index::index;
use crate::routes::events::sse_handler;
use crate::search::search;
use axum::{
    Router,
    routing::{get, post},
};
use routes::{download, index, search, settings};
use state::AppState;
use tower_http::services::ServeDir;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/empty", get(index::empty))
        .route("/search", post(search))
        .route("/download", post(download::download))
        .route("/download_all", post(download::download_all))
        .route(
            "/settings",
            get(settings::get_settings).post(settings::save_settings),
        )
        .route("/events", get(sse_handler))
        .nest_service("/static", ServeDir::new("frontend/static"))
        .with_state(state)
}
