use std::time::Duration;

use axum::body::Bytes;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

use crate::error::Result;

const SEARCH_URL: &str = "https://store.steampowered.com/api/storesearch/";
const ITEMS_URL: &str = "https://api.steampowered.com/IStoreBrowseService/GetItems/v1";
const ASSETS_URL: &str = "https://shared.fastly.steamstatic.com/store_item_assets";
const TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Deserialize)]
struct SearchResults {
    items: Vec<SearchItem>,
}

#[derive(Deserialize)]
struct SearchItem {
    id: u32,
    name: String,
}

#[derive(Deserialize)]
struct Items {
    response: ItemsResponse,
}

#[derive(Deserialize)]
struct ItemsResponse {
    #[serde(default)]
    store_items: Vec<StoreItem>,
}

#[derive(Deserialize)]
struct StoreItem {
    assets: Option<StoreAssets>,
}

#[derive(Deserialize)]
struct StoreAssets {
    asset_url_format: String,
    library_capsule_2x: Option<String>,
    library_capsule: Option<String>,
}

impl StoreAssets {
    fn cover_url(self) -> Option<String> {
        let file = self.library_capsule_2x.or(self.library_capsule)?;
        Some(format!("{ASSETS_URL}/{}", self.asset_url_format.replace("${FILENAME}", &file)))
    }
}

#[derive(Clone)]
pub struct Steam {
    client: Client,
}

impl Steam {
    pub fn new() -> reqwest::Result<Self> {
        Ok(Self { client: Client::builder().timeout(TIMEOUT).build()? })
    }

    pub async fn cover(&self, name: &str) -> Result<Option<Bytes>> {
        let Some(app_id) = self.app_id(name).await? else {
            return Ok(None);
        };
        let Some(url) = self.cover_url(app_id).await? else {
            return Ok(None);
        };
        let response = self.client.get(url).send().await?.error_for_status()?;
        Ok(Some(response.bytes().await?))
    }

    async fn app_id(&self, name: &str) -> Result<Option<u32>> {
        let query = [("term", name), ("l", "english"), ("cc", "us")];
        let response = self.client.get(SEARCH_URL).query(&query).send().await?.error_for_status()?;
        let results: SearchResults = response.json().await?;
        Ok(closest_title(&results.items, name).map(|item| item.id))
    }

    async fn cover_url(&self, app_id: u32) -> Result<Option<String>> {
        let input = json!({
            "ids": [{ "appid": app_id }],
            "context": { "language": "english", "country_code": "US" },
            "data_request": { "include_assets": true },
        });
        let query = [("input_json", input.to_string())];
        let response = self.client.get(ITEMS_URL).query(&query).send().await?.error_for_status()?;
        let items: Items = response.json().await?;
        Ok(items.response.store_items.into_iter().find_map(|item| item.assets?.cover_url()))
    }
}

fn letters(title: &str) -> String {
    title.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn closest_title<'a>(items: &'a [SearchItem], name: &str) -> Option<&'a SearchItem> {
    let wanted = letters(name);
    items
        .iter()
        .find(|item| letters(&item.name) == wanted)
        .or_else(|| items.iter().find(|item| letters(&item.name).starts_with(&wanted)))
}

#[cfg(test)]
mod tests {
    use super::{SearchItem, closest_title};

    fn closest<'a>(titles: &[&'a str], name: &str) -> Option<&'a str> {
        let items: Vec<_> =
            titles.iter().zip(0..).map(|(title, id)| SearchItem { id, name: title.to_string() }).collect();
        closest_title(&items, name).map(|item| titles[item.id as usize])
    }

    #[test]
    fn symbols_and_case_are_ignored() {
        assert_eq!(closest(&["NieR:Automata™"], "nier automata"), Some("NieR:Automata™"));
    }

    #[test]
    fn exact_title_beats_an_earlier_sequel() {
        let titles = ["Hollow Knight: Silksong", "Hollow Knight"];
        assert_eq!(closest(&titles, "Hollow Knight"), Some("Hollow Knight"));
    }

    #[test]
    fn longer_edition_name_is_the_fallback() {
        let title = "Sekiro™: Shadows Die Twice - GOTY Edition";
        assert_eq!(closest(&[title], "Sekiro"), Some(title));
    }

    #[test]
    fn unrelated_results_are_ignored() {
        assert_eq!(closest(&["Bloodstained"], "Bloodborne"), None);
    }
}
