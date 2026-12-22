use log::info;
use std::{
    env,
    sync::{Arc, RwLock},
};
use tokio::sync::broadcast;
use ytdl_ui::{models::Settings, router, state::AppState};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("loading the .env failed");
    env_logger::init();

    let (tx, _rx) = broadcast::channel(16);

    let state_settings = AppState {
        settings: Arc::new(RwLock::new(Settings {
            search_results_count: 5,
        })),
        tx,
    };

    let app = router(state_settings);

    let host = env::var("HOST").expect("HOST must be set");
    let port = env::var("PORT").expect("PORT must be set");
    let addr = format!("{host}:{port}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    info!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}
