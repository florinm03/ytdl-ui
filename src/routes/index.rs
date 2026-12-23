use crate::templates::IndexTemplate;
use crate::{error::AppError, models::IndexQuery};
use askama::Template;
use axum::{extract::Query, response::Html};

pub async fn index(Query(params): Query<IndexQuery>) -> Result<Html<String>, AppError> {
    let template = IndexTemplate {
        query: params.q.unwrap_or_default(),
    };
    Ok(Html(template.render()?))
}

pub async fn empty() -> &'static str {
    ""
}
