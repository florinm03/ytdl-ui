use crate::AppState;
use crate::templates::ToastTemplate;
use askama::Template;
use axum::{
    extract::State,
    response::sse::{Event, Sse},
};
use log::{debug, error};
use std::convert::Infallible;
use tokio_stream::{Stream, StreamExt, wrappers::BroadcastStream};

pub async fn sse_handler(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = state.tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| {
        msg.ok()
            .map(|html| Ok(Event::default().event("toast").data(html)))
    });
    Sse::new(stream)
}

pub fn send_toast(state: &AppState, message: &str, toast_type: &str, stdout: &str) {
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
