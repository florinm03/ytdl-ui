use log::info;
use std::sync::{Arc, RwLock};
use tokio::sync::broadcast;
use ytdl_ui::{config::Config, models::Settings, router, state::AppState};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("loading the .env failed");
    env_logger::init();

    let (tx, _rx) = broadcast::channel(16);

    let config = Config::from_env().expect("invalid configuration");
    let addr = config.addr();
    let state_settings = AppState {
        settings: Arc::new(RwLock::new(Settings {
            search_results_count: 5,
        })),
        tx,
        config,
    };

    let app = router(state_settings);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    info!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}
