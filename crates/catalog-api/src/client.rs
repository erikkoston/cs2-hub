//! HTTP client for the ByMykel CSGO-API (community skin catalog).
//!
//! API docs: https://bymykel.github.io/CSGO-API/

use serde::Deserialize;

const API_BASE: &str = "https://bymykel.github.io/CSGO-API/api/en";

#[derive(Debug, Deserialize)]
pub struct ApiSkin {
    pub id:     Option<String>,
    pub name:   Option<String>,
    pub rarity: Option<ApiRarity>,
    pub weapon: Option<ApiWeapon>,
    pub image:  Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApiRarity {
    pub id:   Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApiWeapon {
    pub id:   Option<String>,
    pub name: Option<String>,
}

/// Fetch all skins from the community API.
pub async fn fetch_all_skins() -> anyhow::Result<Vec<ApiSkin>> {
    let url = format!("{}/skins.json", API_BASE);
    let skins: Vec<ApiSkin> = reqwest::get(&url).await?.json().await?;
    Ok(skins)
}
