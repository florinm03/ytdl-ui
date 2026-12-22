use crate::AppState;
use crate::models::Settings;
use crate::templates::SettingsTemplate;
use askama::Template;
use axum::{
    extract::{Form, State},
    response::Html,
};
use log::debug;

pub async fn get_settings(State(state): State<AppState>) -> Html<String> {
    let current_settings = state.settings.read().unwrap().clone();

    let template = SettingsTemplate {
        settings: current_settings,
    };

    Html(template.render().unwrap())
}

pub async fn save_settings(
    State(state): State<AppState>,
    Form(form): Form<Settings>,
) -> Html<&'static str> {
    let mut settings = state.settings.write().unwrap();
    settings.search_results_count = form.search_results_count;

    debug!("Updated setting: {}", settings.search_results_count);
    // empty div, otherwise it won't close :/
    Html(r#"<div id="settings-modal"></div>"#)
}
