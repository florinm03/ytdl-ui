use crate::models::{SearchResult, Settings};
use askama::Template;

#[derive(Template)]
#[template(path = "components/results/index.html")]
pub struct ResultsTemplate {
    pub results: Vec<SearchResult>,
    pub is_collection: bool,
}

#[derive(Template)]
#[template(path = "components/settings/index.html")]
pub struct SettingsTemplate {
    pub settings: Settings,
}

#[derive(Template)]
#[template(path = "components/toast/index.html")]
pub struct ToastTemplate<'a> {
    pub message: &'a str,
    pub toast_type: &'a str, // "is-info", "is-success", "is-danger", "is-error"
    pub stdout: &'a str,
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub query: String,
}
