use askama::Template;
use axum::{
    Router,
    extract::{Form, Query, State},
    response::{
        Html,
        sse::{Event, Sse},
    },
    routing::{get, post},
};
use futures::stream::Stream;
use log::{debug, error, info};
use serde::Deserialize;
use std::{
    convert::Infallible,
    env,
    sync::{Arc, RwLock},
    time::Instant,
};
use tokio::{process::Command, sync::broadcast};
use tokio_stream::{StreamExt, wrappers::BroadcastStream};
use tower_http::services::ServeDir;

mod helpers;

#[derive(Deserialize)]
struct IndexQuery {
    q: Option<String>,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    query: String,
}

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
#[template(path = "components/results/index.html")]
struct ResultsTemplate {
    results: Vec<SearchResult>,
}

#[derive(Template)]
#[template(path = "components/settings/index.html")]
struct SettingsTemplate {
    settings: Settings,
}

#[derive(Deserialize, Clone)]
struct Settings {
    search_results_count: u8,
}

#[derive(Clone)]
struct AppState {
    settings: Arc<RwLock<Settings>>,
    tx: broadcast::Sender<String>, // for toast HTML
}

#[derive(Template)]
#[template(path = "components/toast/index.html")]
struct ToastTemplate<'a> {
    message: &'a str,
    toast_type: &'a str, // "is-info", "is-success", "is-danger", "is-error"
    stdout: &'a str,
}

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

    let app = Router::new()
        .route("/", get(index))
        .route("/empty", get(empty))
        .route("/search", post(search))
        .route("/download", post(download))
        .route("/settings", get(get_settings).post(save_settings))
        .route("/events", get(sse_handler))
        .nest_service("/static", ServeDir::new("frontend/static"))
        .with_state(state_settings);

    let host = env::var("HOST").expect("HOST must be set");
    let port = env::var("PORT").expect("PORT must be set");
    let addr = format!("{host}:{port}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    info!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}

async fn index(Query(params): Query<IndexQuery>) -> Html<String> {
    let template = IndexTemplate {
        query: params.q.unwrap_or_default(),
    };
    Html(template.render().unwrap())
}

async fn empty() -> &'static str {
    ""
}

async fn search(State(state): State<AppState>, Form(form): Form<SearchInput>) -> Html<String> {
    info!("Search input:{} ", form.query.clone());

    let results_count = state.settings.read().unwrap().search_results_count;
    let search_input = if form.query.contains("youtube.com") || form.query.contains("youtu.be") {
        info!("youtube.com link entered.");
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

async fn download(state: State<AppState>, Form(form): Form<DownloadRequest>) {
    let start = Instant::now();
    let url = form.url;
    debug!("Downloading this url: {}", url);

    let download_url = env::var("DOWNLOAD_URL").expect("DOWNLOAD_URL must be set");
    if tokio::fs::try_exists(&download_url).await.unwrap_or(false) == false {
        error!("DOWNLOAD_URL path does not exist: {download_url}");
        send_toast(&state, "Download path is misconfigured", "is-danger", "");
        return;
    }

    let archive = env::var("DOWNLOAD_ARCHIVE").expect("DOWNLOAD_ARCHIVE must be set");
    if tokio::fs::try_exists(&archive).await.unwrap_or(false) == false {
        error!("DOWNLOAD_ARCHIVE path does not exist: {archive}");
        send_toast(&state, "Download archive is misconfigured", "is-danger", "");
        return;
    }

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
    debug!("{}", stdout);

    if download.status.success() {
        info!("download succeeded: {url}");
        send_toast(&state, "Download finished", "is-success", &stdout);
    } else {
        let stderr = String::from_utf8_lossy(&download.stderr);
        error!("yt-dlp failed for {url}: {stderr}");
        send_toast(&state, "Download failed", "is-danger", &stderr);
    }
    let elapsed = start.elapsed();

    debug!("Download took: {:.2?}", elapsed);

    let state_clone = state.clone();
    tokio::spawn(async move {
        post_install(&state_clone).await;
    });
}

async fn get_settings(State(state): State<AppState>) -> Html<String> {
    let current_settings = state.settings.read().unwrap().clone();

    let template = SettingsTemplate {
        settings: current_settings,
    };

    Html(template.render().unwrap())
}
async fn save_settings(
    State(state): State<AppState>,
    Form(form): Form<Settings>,
) -> Html<&'static str> {
    let mut settings = state.settings.write().unwrap();
    settings.search_results_count = form.search_results_count;

    debug!("Updated setting: {}", settings.search_results_count);
    // empty div, otherwise it won't close :/
    Html(r#"<div id="settings-modal"></div>"#)
}

async fn sse_handler(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = state.tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| {
        msg.ok()
            .map(|html| Ok(Event::default().event("toast").data(html)))
    });
    Sse::new(stream)
}

fn send_toast(state: &AppState, message: &str, toast_type: &str, stdout: &str) {
    let toast = ToastTemplate {
        message,
        toast_type,
        stdout,
    };
    match toast.render() {
        Ok(html) => {
            if state.tx.send(html).is_err() {
                debug!("no active SSE listeners for toast: {message}");
            }
        }
        Err(e) => error!("failed to render toast template: {e}"),
    }
}

async fn post_install(state: &AppState) {
    let path_script = match env::var("POST_INSTALL_SCRIPT") {
        Ok(path) if !path.is_empty() => path,
        _ => {
            info!("No POST_INSTALL_SCRIPT configured, skipping.");
            return;
        }
    };

    if !tokio::fs::try_exists(&path_script).await.unwrap_or(false) {
        error!("POST_INSTALL_SCRIPT path does not exist: {path_script}");
        send_toast(
            state,
            "Post-install script path is misconfigured",
            "is-danger",
            "",
        );
        return;
    }

    info!("Running post-install script: {path_script}");

    let output = Command::new("sh")
        .arg("-c")
        .arg(&path_script)
        .output()
        .await;

    match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            info!("Post-install script succeeded: {stdout}");
            send_toast(
                state,
                "Post-install script completed",
                "is-success",
                &stdout,
            );
        }
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            error!("Post-install script failed: {stderr}");
            send_toast(state, "Post-install script failed", "is-danger", &stderr);
        }
        Err(e) => {
            error!("Failed to execute post-install process: {e}");
            send_toast(
                state,
                "Failed to run post-install script",
                "is-danger",
                &e.to_string(),
            );
        }
    }
}
