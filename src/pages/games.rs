use askama::Template;
use axum::{
    Form, Router,
    extract::{Multipart, Path, Query, State},
    response::{IntoResponse, Redirect},
    routing::{get, post},
};
use serde::Deserialize;

use super::{App, render};
use crate::{
    day::Day,
    error::Result,
    game::{Game, GameForm, Score, Screenshot, Section, Status},
    media::ImageKind,
    nav::{CurrentUrl, List},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/games", post(create))
        .route("/games/new", get(new))
        .route("/games/{id}", get(show).post(update).delete(delete))
        .route("/games/{id}/edit", get(edit))
        .route("/games/{id}/fav", post(toggle_fav))
        .route("/games/{id}/start", post(start))
        .route("/games/{id}/cover", post(upload_cover))
}

#[derive(Template)]
#[template(path = "game.html")]
struct GamePage {
    list: List,
    game: Game,
    screenshots: Vec<Screenshot>,
}

#[derive(Template)]
#[template(path = "dialog.html")]
struct GameDialog {
    game: Option<Game>,
    status: Status,
}

impl GameDialog {
    fn score(&self) -> Option<Score> {
        self.game.as_ref().and_then(|game| game.score)
    }

    fn started_on(&self) -> Option<Day> {
        self.game.as_ref().and_then(|game| game.started_on)
    }

    fn finished_on(&self) -> Option<Day> {
        self.game.as_ref().and_then(|game| game.finished_on).or_else(|| Some(Day::today()))
    }
}

#[derive(Deserialize)]
struct DialogQuery {
    status: Option<Status>,
}

async fn show(State(app): State<App>, Path(id): Path<i64>, current: CurrentUrl) -> Result<impl IntoResponse> {
    let game = app.store.game(id).await?;
    let screenshots = app.store.screenshots(id).await?;
    let list = current.list().unwrap_or_else(|| game.status.list());
    render(GamePage { list, game, screenshots })
}

async fn new(current: CurrentUrl) -> Result<impl IntoResponse> {
    let status = match current.list() {
        Some(List::Backlog) => Status::Wanted,
        _ => Status::Reviewed,
    };
    render(GameDialog { game: None, status })
}

async fn edit(
    State(app): State<App>,
    Path(id): Path<i64>,
    Query(query): Query<DialogQuery>,
) -> Result<impl IntoResponse> {
    let game = app.store.game(id).await?;
    let status = query.status.unwrap_or(game.status);
    render(GameDialog { game: Some(game), status })
}

async fn create(State(app): State<App>, Form(form): Form<GameForm>) -> Result<Redirect> {
    let id = app.store.create(&form).await?;
    if let Err(error) = fetch_cover(&app, id, &form.name).await {
        eprintln!("no cover for {}: {}", form.name, error.with_causes());
    }
    Ok(Redirect::to(form.status.list().path()))
}

async fn fetch_cover(app: &App, id: i64, name: &str) -> Result<()> {
    if let Some(bytes) = app.steam.cover(name).await? {
        let file = app.media.save(ImageKind::Cover, bytes).await?;
        app.store.set_cover(id, &file).await?;
    }
    Ok(())
}

async fn update(
    State(app): State<App>,
    Path(id): Path<i64>,
    current: CurrentUrl,
    Form(form): Form<GameForm>,
) -> Result<Redirect> {
    let game = app.store.game(id).await?;
    app.store.update(id, &form).await?;
    if form.status == game.status { Ok(current.redirect()) } else { Ok(Redirect::to(&game.path())) }
}

async fn delete(State(app): State<App>, Path(id): Path<i64>) -> Result<Redirect> {
    let game = app.store.game(id).await?;
    let screenshots = app.store.screenshots(id).await?;
    app.store.delete(id).await?;
    for file in screenshots.into_iter().map(|screenshot| screenshot.file).chain(game.cover) {
        app.media.remove(&file).await?;
    }
    Ok(Redirect::to(game.status.list().path()))
}

async fn toggle_fav(State(app): State<App>, Path(id): Path<i64>, current: CurrentUrl) -> Result<Redirect> {
    app.store.toggle_fav(id).await?;
    Ok(current.redirect())
}

async fn start(State(app): State<App>, Path(id): Path<i64>, current: CurrentUrl) -> Result<Redirect> {
    app.store.start(id, Day::today()).await?;
    Ok(current.redirect())
}

async fn upload_cover(
    State(app): State<App>,
    Path(id): Path<i64>,
    current: CurrentUrl,
    mut upload: Multipart,
) -> Result<Redirect> {
    let game = app.store.game(id).await?;
    if let Some(field) = upload.next_field().await? {
        let file = app.media.save(ImageKind::Cover, field.bytes().await?).await?;
        app.store.set_cover(id, &file).await?;
        if let Some(old) = game.cover {
            app.media.remove(&old).await?;
        }
    }
    Ok(current.redirect())
}
