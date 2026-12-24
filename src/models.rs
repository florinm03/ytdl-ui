use serde::Deserialize;

use crate::helpers;

#[derive(Deserialize)]
pub struct IndexQuery {
    pub q: Option<String>,
}

#[derive(Deserialize)]
pub struct SearchInput {
    pub query: String,
}

#[derive(Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    #[serde(rename = "webpage_url")]
    pub url: String,
    pub uploader: String,
    pub duration: u64,
    pub view_count: f64,
    #[serde(default)]
    pub thumbnail: String,
}

#[derive(Deserialize)]
pub struct DownloadRequest {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub urls: String,
}

impl SearchResult {
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn url(&self) -> String {
        self.url.clone()
    }

    pub fn uploader(&self) -> &str {
        &self.uploader
    }

    pub fn duration(&self) -> String {
        helpers::formatters::format_duration(self.duration)
    }

    pub fn formatted_views(&self) -> String {
        helpers::formatters::format_views(self.view_count)
    }
}

#[derive(Deserialize, Clone)]
pub struct Settings {
    pub search_results_count: u8,
}
