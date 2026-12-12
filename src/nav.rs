use std::{cmp::Reverse, convert::Infallible};

use axum::{
    extract::FromRequestParts,
    http::{Uri, request::Parts},
    response::Redirect,
};

use crate::{game::Game, string_enum::string_enum};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Reviews,
    Favs,
    Backlog,
}

string_enum!(List {
    Reviews => "/reviews",
    Favs => "/favs",
    Backlog => "/backlog",
});

impl List {
    pub fn path(self) -> &'static str {
        self.as_str()
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Reviews => "Reviews",
            Self::Favs => "Favs",
            Self::Backlog => "Backlog",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Reviews => "note",
            Self::Favs => "heart",
            Self::Backlog => "stack",
        }
    }

    pub fn heading(self, count: usize) -> String {
        let title = self.title();
        match count {
            0 => title.to_owned(),
            1 => format!("1 {}", title.to_lowercase().trim_suffix("s")),
            _ => format!("{count} {}", title.to_lowercase()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Added,
    Finished,
    Best,
    Name,
}

string_enum!(Sort {
    Added => "added",
    Finished => "finished",
    Best => "best",
    Name => "name",
});

impl Sort {
    pub fn label(self) -> &'static str {
        match self {
            Self::Added => "Last added",
            Self::Finished => "Last finished",
            Self::Best => "Best first",
            Self::Name => "By name",
        }
    }

    pub fn apply(self, games: &mut [Game]) {
        match self {
            Self::Added => games.sort_by_key(|game| Reverse(game.id)),
            Self::Finished => games.sort_by_key(|game| Reverse(game.finished_on)),
            Self::Best => games.sort_by_key(|game| Reverse(game.score)),
            Self::Name => games.sort_by_key(|game| game.name.to_lowercase()),
        }
    }
}

pub struct CurrentUrl(Uri);

impl CurrentUrl {
    pub fn list(&self) -> Option<List> {
        self.0.path().parse().ok()
    }

    pub fn redirect(&self) -> Redirect {
        Redirect::to(self.0.path_and_query().map_or("/", |path| path.as_str()))
    }
}

impl<S: Sync> FromRequestParts<S> for CurrentUrl {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let current = parts.headers.get("HX-Current-URL").and_then(|url| url.to_str().ok());
        Ok(Self(current.and_then(|url| url.parse().ok()).unwrap_or_default()))
    }
}
