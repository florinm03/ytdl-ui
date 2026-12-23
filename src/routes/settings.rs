use crate::models::Settings;
use crate::templates::SettingsTemplate;
use crate::{AppState, error::AppError};
use askama::Template;
use axum::{
    extract::{Form, State},
    response::Html,
};
use log::debug;

pub async fn get_settings(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let current_settings = state.settings.read().map_err(|_| AppError::Lock)?.clone();

    let template = SettingsTemplate {
        settings: current_settings,
    };

    Ok(Html(template.render()?))
}

pub async fn save_settings(
    State(state): State<AppState>,
    Form(form): Form<Settings>,
) -> Result<Html<&'static str>, AppError> {
    let mut settings = state.settings.write().map_err(|_| AppError::Lock)?;
    settings.search_results_count = form.search_results_count;

    debug!("Updated setting: {}", settings.search_results_count);
    // empty div, otherwise it won't close :/
    Ok(Html(r#"<div id="settings-modal"></div>"#))
}
