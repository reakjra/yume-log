use askama::Template;
use axum::{
    Form, Router,
    extract::{Path, State},
    response::IntoResponse,
    routing::get,
};

use super::{App, render};
use crate::{
    error::Result,
    game::{Game, PerformanceForm, Score},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/games/{id}/performance", get(show).post(save))
        .route("/games/{id}/performance/edit", get(edit))
}

#[derive(Template)]
#[template(path = "performance.html")]
struct PerformanceView {
    game: Game,
}

#[derive(Template)]
#[template(path = "performance_edit.html")]
struct PerformanceEdit {
    game: Game,
}

async fn show(State(app): State<App>, Path(id): Path<i64>) -> Result<impl IntoResponse> {
    render(PerformanceView { game: app.store.game(id).await? })
}

async fn edit(State(app): State<App>, Path(id): Path<i64>) -> Result<impl IntoResponse> {
    render(PerformanceEdit { game: app.store.game(id).await? })
}

async fn save(
    State(app): State<App>,
    Path(id): Path<i64>,
    Form(form): Form<PerformanceForm>,
) -> Result<impl IntoResponse> {
    app.store.set_performance(id, &form).await?;
    render(PerformanceView { game: app.store.game(id).await? })
}
