use crate::{config::Config, models::Settings};
use std::sync::{Arc, RwLock};
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<RwLock<Settings>>,
    pub tx: broadcast::Sender<String>, // for toast HTML
    pub config: Config,
}
