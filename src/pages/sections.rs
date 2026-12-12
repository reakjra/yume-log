use askama::Template;
use axum::{
    Form, Router,
    extract::{Path, State},
    response::IntoResponse,
    routing::get,
};

use super::{App, TextForm, render};
use crate::{
    error::Result,
    game::{Game, Section},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/games/{id}/sections/{section}", get(show).post(save))
        .route("/games/{id}/sections/{section}/edit", get(edit))
}

#[derive(Template)]
#[template(path = "section.html")]
struct SectionView {
    game: Game,
    section: Section,
}

#[derive(Template)]
#[template(path = "section_edit.html")]
struct SectionEdit {
    game: Game,
    section: Section,
}

async fn show(
    State(app): State<App>,
    Path((id, section)): Path<(i64, Section)>,
) -> Result<impl IntoResponse> {
    render(SectionView { game: app.store.game(id).await?, section })
}

async fn edit(
    State(app): State<App>,
    Path((id, section)): Path<(i64, Section)>,
) -> Result<impl IntoResponse> {
    render(SectionEdit { game: app.store.game(id).await?, section })
}

async fn save(
    State(app): State<App>,
    Path((id, section)): Path<(i64, Section)>,
    Form(form): Form<TextForm>,
) -> Result<impl IntoResponse> {
    app.store.set_text(id, section, &form.text).await?;
    render(SectionView { game: app.store.game(id).await?, section })
}
