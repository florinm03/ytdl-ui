use crate::models::IndexQuery;
use crate::templates::IndexTemplate;
use askama::Template;
use axum::{extract::Query, response::Html};

pub async fn index(Query(params): Query<IndexQuery>) -> Html<String> {
    let template = IndexTemplate {
        query: params.q.unwrap_or_default(),
    };
    Html(template.render().unwrap())
}

pub async fn empty() -> &'static str {
    ""
}
