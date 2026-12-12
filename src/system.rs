use serde::Deserialize;
use sqlx::FromRow;

use crate::game::trimmed;

pub struct Spec<'a> {
    pub label: &'a str,
    pub value: &'a str,
}

impl<'a> Spec<'a> {
    pub fn parse_all(text: &'a str) -> Vec<Self> {
        text.lines().map(str::trim).filter(|line| !line.is_empty()).map(Self::parse).collect()
    }

    fn parse(line: &'a str) -> Self {
        match line.split_once(':') {
            Some((label, value)) => Self { label: label.trim(), value: value.trim() },
            None => Self { label: "", value: line },
        }
    }

    pub fn icon(&self) -> &'static str {
        match self.label.to_lowercase().as_str() {
            "cpu" => "cpu",
            "gpu" => "graphics-card",
            "driver" => "wrench",
            "ram" => "memory",
            "distro" | "os" => "linux-logo",
            "kernel" => "terminal-window",
            "desktop" => "desktop",
            _ => "dot-outline",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, FromRow)]
pub struct System {
    #[serde(deserialize_with = "trimmed")]
    pub name: String,
    #[serde(deserialize_with = "trimmed")]
    pub specs: String,
}

#[derive(Clone, Debug, FromRow)]
pub struct SystemProfile {
    pub id: i64,
    #[sqlx(flatten)]
    pub system: System,
}

#[cfg(test)]
mod tests {
    use super::Spec;

    #[test]
    fn only_the_first_colon_splits() {
        let spec = &Spec::parse_all("GPU: RX 9070 XT: OC")[0];
        assert_eq!((spec.label, spec.value), ("GPU", "RX 9070 XT: OC"));
    }

    #[test]
    fn lines_without_a_label_are_kept() {
        let specs = Spec::parse_all("CPU: i5\n\n  undervolted  ");
        assert_eq!((specs[1].label, specs[1].value), ("", "undervolted"));
    }
}
