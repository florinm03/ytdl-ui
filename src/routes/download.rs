use crate::AppState;
use crate::models::DownloadRequest;
use crate::routes::events::send_toast;
use axum::extract::{Form, State};
use log::{debug, error, info};
use std::env;
use std::time::Instant;
use tokio::process::Command;

pub async fn download(state: State<AppState>, Form(form): Form<DownloadRequest>) {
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
