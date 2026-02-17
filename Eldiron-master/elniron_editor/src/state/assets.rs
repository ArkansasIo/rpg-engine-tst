use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct AssetEntry {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct AssetDb {
    pub assets: Vec<AssetEntry>,
}
