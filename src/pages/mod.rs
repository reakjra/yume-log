mod games;
mod lists;
mod performance;
mod screenshots;
mod sections;
mod system;

use askama::Template;
use axum::{
    Router,
    extract::{DefaultBodyLimit, Request},
    http::Method,
    middleware::{self, Next},
    response::{Html, Response},
    routing::get,
};
use serde::Deserialize;
use tower_http::services::ServeDir;

use crate::{
    assets,
    error::{AppError, Result},
    game::trimmed,
    media::Media,
    steam::Steam,
    store::Store,
};

const MAX_UPLOAD: usize = 200 * 1024 * 1024;

#[derive(Clone)]
pub struct App {
    pub store: Store,
    pub media: Media,
    pub steam: Steam,
}

#[derive(Deserialize)]
struct TextForm {
    #[serde(deserialize_with = "trimmed")]
    text: String,
}

pub fn router(app: App) -> Router {
    Router::new()
        .merge(lists::routes())
        .merge(games::routes())
        .merge(sections::routes())
        .merge(screenshots::routes())
        .merge(system::routes())
        .merge(performance::routes())
        .route("/static/{*path}", get(assets::serve))
        .nest_service("/media", ServeDir::new(app.media.dir()))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD))
        .layer(middleware::from_fn(refuse_cross_site))
        .with_state(app)
}

async fn refuse_cross_site(request: Request, next: Next) -> Result<Response> {
    let foreign =
        request.headers().get("Sec-Fetch-Site").is_some_and(|site| site != "same-origin" && site != "none");
    if foreign && request.method() != Method::GET {
        return Err(AppError::CrossSite);
    }
    Ok(next.run(request).await)
}

fn render(template: impl Template) -> Result<Html<String>> {
    Ok(Html(template.render()?))
}
