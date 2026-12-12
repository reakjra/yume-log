use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use serde::{Deserialize, Deserializer, de::Error};
use sqlx::FromRow;

use crate::{
    day::Day,
    nav::List,
    string_enum::string_enum,
    system::{Spec, System},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Reviewed,
    Playing,
    Wanted,
}

string_enum!(Status {
    Reviewed => "reviewed",
    Playing => "playing",
    Wanted => "wanted",
});

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Reviewed => "Reviewed",
            Self::Playing => "Playing now",
            Self::Wanted => "Want to play",
        }
    }

    pub fn tally(self, count: usize) -> String {
        let state = match self {
            Self::Reviewed => "reviewed",
            Self::Playing => "playing",
            Self::Wanted => "waiting",
        };
        format!("{count} {state}")
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Reviewed => "note",
            Self::Playing => "campfire",
            Self::Wanted => "bookmark-simple",
        }
    }

    pub fn list(self) -> List {
        match self {
            Self::Reviewed => List::Reviews,
            Self::Playing | Self::Wanted => List::Backlog,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, sqlx::Type)]
#[sqlx(transparent)]
pub struct Score(i64);

impl Score {
    pub const MAX: i64 = 10;

    pub fn all() -> impl Iterator<Item = Self> {
        (1..=Self::MAX).map(Self)
    }

    pub fn is_picked(self, picked: &Option<Self>) -> bool {
        *picked == Some(self)
    }
}

impl Display for Score {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Score {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::all()
            .find(|score| score.to_string() == text)
            .ok_or_else(|| format!("score must be between 1 and {}", Self::MAX))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Review,
    Notes,
}

string_enum!(Section {
    Review => "review",
    Notes => "notes",
});

impl Section {
    pub fn title(self) -> &'static str {
        match self {
            Self::Review => "Review",
            Self::Notes => "Personal notes",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Review => "note",
            Self::Notes => "push-pin",
        }
    }

    pub fn empty(self) -> &'static str {
        match self {
            Self::Review => "No full review yet. The score already counts.",
            Self::Notes => "Nothing noted down yet.",
        }
    }
}

#[derive(Clone, Debug, FromRow)]
pub struct Game {
    pub id: i64,
    pub name: String,
    #[sqlx(try_from = "String")]
    pub status: Status,
    pub score: Option<Score>,
    pub hours: Option<i64>,
    pub started_on: Option<Day>,
    pub finished_on: Option<Day>,
    pub summary: String,
    pub review: String,
    pub notes: String,
    pub fav: bool,
    pub cover: Option<String>,
    pub system_name: String,
    pub system_specs: String,
    pub performance: Option<Score>,
    pub performance_note: String,
}

impl Game {
    pub fn path(&self) -> String {
        format!("/games/{}", self.id)
    }

    pub fn action_path(&self, action: &str) -> String {
        format!("{}/{action}", self.path())
    }

    pub fn section_path(&self, section: Section) -> String {
        self.action_path(&format!("sections/{}", section.as_str()))
    }

    pub fn is_reviewed(&self) -> bool {
        self.status == Status::Reviewed
    }

    pub fn is_played(&self) -> bool {
        self.status != Status::Wanted
    }

    pub fn system(&self) -> System {
        System { name: self.system_name.clone(), specs: self.system_specs.clone() }
    }

    pub fn specs(&self) -> Vec<Spec<'_>> {
        Spec::parse_all(&self.system_specs)
    }

    pub fn dates(&self) -> Option<String> {
        match (self.status, self.started_on, self.finished_on) {
            (Status::Wanted, _, _) | (_, None, None) => None,
            (_, Some(started), Some(finished)) => Some(format!("{started} | {finished}")),
            (_, None, Some(finished)) => Some(finished.to_string()),
            (Status::Playing, Some(started), None) => Some(format!("{started} | now")),
            (Status::Reviewed, Some(started), None) => Some(format!("{started} | ?")),
        }
    }

    pub fn text(&self, section: Section) -> &str {
        match section {
            Section::Review => &self.review,
            Section::Notes => &self.notes,
        }
    }

    pub fn paragraphs(&self, section: Section) -> Vec<&str> {
        self.text(section).split("\n\n").map(str::trim).filter(|text| !text.is_empty()).collect()
    }
}

#[derive(Clone, Debug, FromRow)]
pub struct Screenshot {
    pub id: i64,
    pub game_id: i64,
    pub file: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct GameForm {
    #[serde(deserialize_with = "not_blank")]
    pub name: String,
    pub status: Status,
    #[serde(default, deserialize_with = "blank_as_none")]
    pub score: Option<Score>,
    #[serde(default, deserialize_with = "blank_as_none")]
    pub hours: Option<u32>,
    #[serde(default, deserialize_with = "blank_as_none")]
    pub started_on: Option<Day>,
    #[serde(default, deserialize_with = "blank_as_none")]
    finished_on: Option<Day>,
    #[serde(deserialize_with = "trimmed")]
    pub summary: String,
}

impl GameForm {
    pub fn finished_on(&self) -> Option<Day> {
        self.finished_on.filter(|_| self.status == Status::Reviewed)
    }
}

#[derive(Debug, Deserialize)]
pub struct PerformanceForm {
    #[serde(default, deserialize_with = "blank_as_none")]
    pub score: Option<Score>,
    #[serde(deserialize_with = "trimmed")]
    pub note: String,
}

pub fn trimmed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    Ok(text.replace("\r\n", "\n").trim().to_owned())
}

fn not_blank<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = trimmed(deserializer)?;
    if text.is_empty() {
        return Err(D::Error::custom("can not be blank"));
    }
    Ok(text)
}

pub fn blank_as_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr<Err: Display>,
{
    let text = trimmed(deserializer)?;
    if text.is_empty() {
        return Ok(None);
    }
    text.parse().map(Some).map_err(D::Error::custom)
}
