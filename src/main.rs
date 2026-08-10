use askama::Template;
use axum::{
    Router,
    extract::{Form, State},
    response::Html,
    routing::{get, post},
};
use serde::Deserialize;
use std::{
    env,
    sync::{Arc, RwLock},
    time::Instant,
};
use tokio::process::Command;
use tower_http::services::ServeDir;

mod helpers;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

#[derive(Deserialize)]
struct SearchInput {
    query: String,
}
#[derive(Deserialize)]
struct SearchResult {
    id: String,
    title: String,
    #[serde(rename = "webpage_url")]
    url: String,
    uploader: String,
    duration: u64,
    view_count: f64,
    #[serde(default)]
    thumbnail: String,
}

#[derive(Deserialize)]
struct DownloadRequest {
    url: String,
}

impl SearchResult {
    fn title(&self) -> &str {
        &self.title
    }

    fn url(&self) -> String {
        self.url.clone()
    }

    fn uploader(&self) -> &str {
        &self.uploader
    }

    fn duration(&self) -> String {
        helpers::formatters::format_duration(self.duration)
    }

    fn formatted_views(&self) -> String {
        helpers::formatters::format_views(self.view_count)
    }
}

#[derive(Template)]
#[template(path = "results.html")]
struct ResultsTemplate {
    results: Vec<SearchResult>,
}

#[derive(Template)]
#[template(path = "settings.html")]
struct SettingsTemplate {
    settings: Settings,
}

#[derive(Deserialize, Clone)]
struct Settings {
    search_results_count: u8,
}

#[derive(Clone)]
struct AppStateSettings {
    settings: Arc<RwLock<Settings>>,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().expect("loading the .env failed");

    let state_settings = AppStateSettings {
        settings: Arc::new(RwLock::new(Settings {
            search_results_count: 5,
        })),
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/search", post(search))
        .route("/download", post(download))
        .route("/settings", get(get_settings).post(save_settings))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state_settings);

    let host = env::var("HOST").expect("HOST must be set");
    let port = env::var("PORT").expect("PORT must be set");
    let addr = format!("{host}:{port}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}

async fn index() -> Html<String> {
    Html(IndexTemplate.render().unwrap())
}

async fn search(
    State(state): State<AppStateSettings>,
    Form(form): Form<SearchInput>,
) -> Html<String> {
    println!("Search input:{} ", form.query.clone());

    let results_count = state.settings.read().unwrap().search_results_count;
    let search_input = if form.query.contains("youtube.com") || form.query.contains("youtu.be") {
        println!("youtube.com");
        form.query.clone()
    } else {
        format!("ytsearch{}:{}", results_count, form.query)
    };

    let search = Command::new("yt-dlp")
        .args(&["--dump-json", &search_input])
        .output()
        .await
        .unwrap();

    let stdout_str = String::from_utf8_lossy(&search.stdout);
    let results: Vec<SearchResult> = stdout_str
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|line| {
            let mut res: SearchResult = serde_json::from_str(line).ok()?;
            res.thumbnail = format!("https://img.youtube.com/vi/{}/hqdefault.jpg", res.id);

            Some(res)
        })
        .collect();

    let template = ResultsTemplate { results };
    Html(template.render().unwrap())
}

async fn download(Form(form): Form<DownloadRequest>) {
    let start = Instant::now();

    let url = form.url;
    println!("Downloading this url: {}", url);
    let download_url = env::var("DOWNLOAD_URL").expect("DOWNLOAD_URL must be set");
    tokio::fs::try_exists(download_url.clone())
        .await
        .expect("DOWNLOAD_URL is not valid");

    let archive = env::var("DOWNLOAD_ARCHIVE").expect("DOWNLOAD_ARCHIVE must be set");
    tokio::fs::try_exists(archive.clone())
        .await
        .expect("DOWNLOAD_ARCHIVE is not valid");

    let download = Command::new("yt-dlp")
        .args(&[
            &url,
            "--output",
            &format!("{}%(title)s.%(ext)s", download_url.clone()),
            "--extract-audio",
            "--audio-format",
            "mp3",
            "--audio-quality",
            "0",
            "--concurrent-fragments",
            "4",
            "--embed-thumbnail",
            "--embed-chapters",
            "--download-archive",
            &archive,
            "--add-metadata",
        ])
        .output()
        .await
        .unwrap();

    let stdout = String::from_utf8_lossy(&download.stdout);
    println!("{}", stdout);

    if download.status.success() {
        println!("Success");
    } else {
        println!("nope");
    }
    let elapsed = start.elapsed();
    println!("Download took: {:.2?}", elapsed);
}

async fn get_settings(State(state): State<AppStateSettings>) -> Html<String> {
    let current_settings = state.settings.read().unwrap().clone();

    let template = SettingsTemplate {
        settings: current_settings,
    };

    Html(template.render().unwrap())
}
async fn save_settings(
    State(state): State<AppStateSettings>,
    Form(form): Form<Settings>,
) -> Html<&'static str> {
    let mut settings = state.settings.write().unwrap();
    settings.search_results_count = form.search_results_count;

    println!("Updated setting: {}", settings.search_results_count);

    // empty div, otherwise it won't close :/
    Html(r#"<div id="settings-modal"></div>"#)
}
