use crate::AppState;
use crate::error::AppError;
use crate::models::{SearchInput, SearchResult};
use crate::templates::ResultsTemplate;
use askama::Template;
use axum::{
    extract::{Form, State},
    response::Html,
};
use log::info;
use tokio::process::Command;

pub async fn search(
    State(state): State<AppState>,
    Form(form): Form<SearchInput>,
) -> Result<Html<String>, AppError> {
    info!("Search input:{} ", form.query.clone());

    let results_count = state
        .settings
        .read()
        .map_err(|_| AppError::Lock)?
        .search_results_count;

    let mut is_collection = false;

    let search_input = if form.query.contains("youtube.com") || form.query.contains("youtu.be") {
        info!("youtube.com link entered.");
        if form.query.contains("/album/") || form.query.contains("playlist?list=") {
            info!("collection detected");
            is_collection = true;
        }
        form.query.clone()
    } else {
        format!("ytsearch{}:{}", results_count, form.query)
    };

    let search = Command::new("yt-dlp")
        .args(&[
            "-s",
            "--flat-playlist",
            "--print",
            "%(.{id,title,webpage_url,uploader,duration,view_count,thumbnail})j",
            &search_input,
        ])
        .output()
        .await?;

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

    let template = ResultsTemplate {
        results,
        is_collection,
    };
    Ok(Html(template.render()?))
}
