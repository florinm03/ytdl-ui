use crate::models::DownloadRequest;
use crate::routes::events::send_toast;
use crate::{AppState, error::AppError};
use axum::extract::{Form, State};
use log::{debug, error, info};
use std::time::Instant;
use tokio::process::Command;

pub async fn download(
    state: State<AppState>,
    Form(form): Form<DownloadRequest>,
) -> Result<(), AppError> {
    let start = Instant::now();
    let url = form.url;
    debug!("Downloading this url: {}", url);

    let output_template = state.config.download_dir.join("%(title)s.%(ext)s");
    let archive = state.config.download_archive.to_string_lossy();

    let download = Command::new("yt-dlp")
        .args(&[
            &url,
            "--output",
            &output_template.to_string_lossy(),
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
        .await?;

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

    Ok(())
}

pub async fn download_all(
    state: State<AppState>,
    Form(form): Form<DownloadRequest>,
) -> Result<(), AppError> {
    info!("running download all");
    let urls: Vec<String> = form
        .urls
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();

    tokio::spawn(async move {
        for url in urls {
            let req = DownloadRequest {
                url,
                urls: String::new(),
            };
            if let Err(e) = download(state.clone(), Form(req)).await {
                error!("download failed: {e:?}");
            }
        }
    });

    Ok(())
}

async fn post_install(state: &AppState) {
    let Some(path_script) = &state.config.post_install_script else {
        info!("No POST_INSTALL_SCRIPT configured, skipping.");
        return;
    };
    info!("Running post-install script: {}", path_script.display());

    let output = Command::new("sh").arg("-c").arg(path_script).output().await;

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
