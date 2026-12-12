use askama::Template;
use axum::{
    Form, Router,
    extract::{Multipart, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::post,
};

use super::{App, TextForm, render};
use crate::{
    error::Result,
    game::{Game, Screenshot},
    media::ImageKind,
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/games/{id}/screenshots", post(upload))
        .route("/screenshots/{id}", post(describe).delete(delete))
}

#[derive(Template)]
#[template(path = "screenshots.html")]
struct ScreenshotsView {
    game: Game,
    screenshots: Vec<Screenshot>,
}

async fn view(app: &App, game: Game) -> Result<Html<String>> {
    let screenshots = app.store.screenshots(game.id).await?;
    render(ScreenshotsView { game, screenshots })
}

async fn upload(
    State(app): State<App>,
    Path(id): Path<i64>,
    mut upload: Multipart,
) -> Result<impl IntoResponse> {
    let game = app.store.game(id).await?;
    while let Some(field) = upload.next_field().await? {
        let file = app.media.save(ImageKind::Screenshot, field.bytes().await?).await?;
        app.store.add_screenshot(id, &file).await?;
    }
    view(&app, game).await
}

async fn describe(
    State(app): State<App>,
    Path(id): Path<i64>,
    Form(form): Form<TextForm>,
) -> Result<StatusCode> {
    app.store.describe_screenshot(id, &form.text).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete(State(app): State<App>, Path(id): Path<i64>) -> Result<impl IntoResponse> {
    let screenshot = app.store.remove_screenshot(id).await?;
    app.media.remove(&screenshot.file).await?;
    let game = app.store.game(screenshot.game_id).await?;
    view(&app, game).await
}
