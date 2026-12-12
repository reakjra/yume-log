use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use chrono::{Local, NaiveDate, ParseError};

const FORMAT: &str = "%d-%m-%Y";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, sqlx::Type)]
#[sqlx(transparent)]
pub struct Day(NaiveDate);

impl Day {
    pub fn today() -> Self {
        Self(Local::now().date_naive())
    }
}

impl Display for Day {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.format(FORMAT).fmt(f)
    }
}

impl FromStr for Day {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        NaiveDate::parse_from_str(&text.replace(['/', '.'], "-"), FORMAT).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    #[test]
    fn day_comes_before_month() {
        let day: Day = "31/10/2026".parse().unwrap();
        assert_eq!(day.to_string(), "31-10-2026");
    }

    #[test]
    fn month_first_is_refused() {
        assert!("10-31-2026".parse::<Day>().is_err());
    }
}
