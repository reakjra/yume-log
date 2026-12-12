use askama::Template;
use axum::{
    Router,
    extract::{Query, State},
    response::{IntoResponse, Redirect},
    routing::get,
};
use serde::Deserialize;

use super::{App, render};
use crate::{
    error::Result,
    game::{Game, Score, Status},
    nav::{List, Sort},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/", get(|| async { Redirect::to(List::Reviews.path()) }))
        .route(List::Reviews.path(), get(reviews))
        .route(List::Favs.path(), get(favs))
        .route(List::Backlog.path(), get(backlog))
}

#[derive(Template)]
#[template(path = "reviews.html")]
struct ReviewsPage {
    list: List,
    sort: Sort,
    games: Vec<Game>,
}

#[derive(Template)]
#[template(path = "favs.html")]
struct FavsPage {
    list: List,
    sort: Sort,
    games: Vec<Game>,
}

#[derive(Template)]
#[template(path = "backlog.html")]
struct BacklogPage {
    list: List,
    shelves: [(Status, Vec<Game>); 2],
}

impl BacklogPage {
    fn heading(&self) -> String {
        let filled = self.shelves.iter().filter(|(_, games)| !games.is_empty());
        let tallies: Vec<_> = filled.map(|(status, games)| status.tally(games.len())).collect();
        if tallies.is_empty() { self.list.title().to_owned() } else { tallies.join(" | ") }
    }
}

#[derive(Deserialize)]
struct ListQuery {
    #[serde(default)]
    sort: Sort,
}

async fn reviews(State(app): State<App>, Query(query): Query<ListQuery>) -> Result<impl IntoResponse> {
    let mut games = app.store.with_status(Status::Reviewed).await?;
    query.sort.apply(&mut games);
    render(ReviewsPage { list: List::Reviews, sort: query.sort, games })
}

async fn favs(State(app): State<App>, Query(query): Query<ListQuery>) -> Result<impl IntoResponse> {
    let mut games = app.store.favs().await?;
    query.sort.apply(&mut games);
    render(FavsPage { list: List::Favs, sort: query.sort, games })
}

async fn backlog(State(app): State<App>) -> Result<impl IntoResponse> {
    let shelves = [
        (Status::Playing, app.store.with_status(Status::Playing).await?),
        (Status::Wanted, app.store.with_status(Status::Wanted).await?),
    ];
    render(BacklogPage { list: List::Backlog, shelves })
}
