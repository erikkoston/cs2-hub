//! Maps API response types to domain `Skin` models.

use crate::client::ApiSkin;
use domain::models::Skin;
use uuid::Uuid;

pub fn api_skin_to_domain(api: &ApiSkin) -> Option<Skin> {
    Some(Skin {
        id:        Uuid::new_v4(),
        weapon:    api.weapon.as_ref()?.name.clone()?,
        name:      api.name.clone()?,
        rarity:    api.rarity.as_ref()?.name.clone().unwrap_or_default(),
        image_url: api.image.clone().unwrap_or_default(),
    })
}
