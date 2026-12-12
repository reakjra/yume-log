use askama::Template;
use axum::{
    Form, Router,
    extract::{Path, Query, State},
    response::IntoResponse,
    routing::{delete, get, post},
};
use serde::Deserialize;

use super::{App, render};
use crate::{
    error::{AppError, Result},
    game::{Game, blank_as_none},
    system::{System, SystemProfile},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/games/{id}/system", get(show).post(save))
        .route("/games/{id}/system/edit", get(edit))
        .route("/games/{id}/system/profiles", post(save_profile))
        .route("/games/{id}/system/profiles/{profile}", delete(delete_profile))
}

#[derive(Template)]
#[template(path = "system.html")]
struct SystemView {
    game: Game,
}

#[derive(Template)]
#[template(path = "system_edit.html")]
struct SystemEdit {
    game: Game,
    profiles: Vec<SystemProfile>,
    system: System,
}

impl SystemEdit {
    fn new(game: Game, profiles: Vec<SystemProfile>, picked: Option<i64>) -> Self {
        let system = profiles
            .iter()
            .find(|profile| Some(profile.id) == picked)
            .map_or_else(|| game.system(), |profile| profile.system.clone());
        Self { game, profiles, system }
    }

    fn is_picked(&self, profile: &SystemProfile) -> bool {
        profile.system == self.system
    }

    fn picked(&self) -> Option<&SystemProfile> {
        self.profiles.iter().find(|profile| self.is_picked(profile))
    }
}

#[derive(Deserialize)]
struct SystemQuery {
    #[serde(default, deserialize_with = "blank_as_none")]
    profile: Option<i64>,
}

async fn show(State(app): State<App>, Path(id): Path<i64>) -> Result<impl IntoResponse> {
    render(SystemView { game: app.store.game(id).await? })
}

async fn edit(
    State(app): State<App>,
    Path(id): Path<i64>,
    Query(query): Query<SystemQuery>,
) -> Result<impl IntoResponse> {
    let game = app.store.game(id).await?;
    render(SystemEdit::new(game, app.store.system_profiles().await?, query.profile))
}

async fn save(
    State(app): State<App>,
    Path(id): Path<i64>,
    Form(system): Form<System>,
) -> Result<impl IntoResponse> {
    app.store.set_system(id, &system).await?;
    render(SystemView { game: app.store.game(id).await? })
}

async fn save_profile(
    State(app): State<App>,
    Path(id): Path<i64>,
    Form(system): Form<System>,
) -> Result<impl IntoResponse> {
    if system.name.is_empty() {
        return Err(AppError::UnnamedProfile);
    }
    app.store.save_system_profile(&system).await?;
    app.store.set_system(id, &system).await?;
    render(SystemView { game: app.store.game(id).await? })
}

async fn delete_profile(
    State(app): State<App>,
    Path((id, profile)): Path<(i64, i64)>,
) -> Result<impl IntoResponse> {
    app.store.delete_system_profile(profile).await?;
    let game = app.store.game(id).await?;
    render(SystemEdit::new(game, app.store.system_profiles().await?, None))
}
