use crate::state::assets::{AssetDb, AssetEntry};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Actor {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
    pub tags: Vec<String>,
    pub enabled: bool,
    pub transform: Transform,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub actors: Vec<Actor>,
}

#[derive(Clone)]
pub struct PlaceActorCategory {
    pub name: String,
    pub items: Vec<String>,
}

pub struct OverlayState {
    pub region_grid: bool,
    pub biome_heatmap: bool,
    pub spawn_density: bool,
    pub quest_volumes: bool,
    pub net_interest_zones: bool,
}

pub struct ProjectState {
    pub project_name: String,
    pub map_name: String,
    pub world: WorldState,
    pub assets: AssetDb,
    pub place_actor_categories: Vec<PlaceActorCategory>,
    pub search_place_actors: String,
    pub search_outliner: String,
    pub search_assets: String,
    pub outliner_tag_filter: String,
    pub asset_path: String,
    pub overlay: OverlayState,
    pub active_bottom_tab: usize,
}

impl ProjectState {
    pub fn demo() -> Self {
        let world = WorldState {
            actors: vec![
                Actor {
                    id: Uuid::new_v4(),
                    name: "Persistent".into(),
                    kind: "LevelRoot".into(),
                    tags: vec!["ELN_Region".into()],
                    enabled: true,
                    transform: Transform { x: 0.0, y: 0.0, z: 0.0 },
                },
                Actor {
                    id: Uuid::new_v4(),
                    name: "RegionAnchor_North".into(),
                    kind: "Region Anchor".into(),
                    tags: vec!["ELN_Region".into(), "ELN_POI".into()],
                    enabled: true,
                    transform: Transform { x: 512.0, y: 120.0, z: 0.0 },
                },
                Actor {
                    id: Uuid::new_v4(),
                    name: "SpawnNode_Wolves".into(),
                    kind: "Spawn Node".into(),
                    tags: vec!["ELN_Spawn".into()],
                    enabled: true,
                    transform: Transform { x: 244.0, y: -30.0, z: 0.0 },
                },
                Actor {
                    id: Uuid::new_v4(),
                    name: "QuestTrigger_A1".into(),
                    kind: "Dialogue Trigger".into(),
                    tags: vec!["ELN_Quest".into()],
                    enabled: true,
                    transform: Transform { x: -120.0, y: 340.0, z: 16.0 },
                },
                Actor {
                    id: Uuid::new_v4(),
                    name: "NetZone_CityCenter".into(),
                    kind: "Safe Zone".into(),
                    tags: vec!["ELN_NetZone".into()],
                    enabled: true,
                    transform: Transform { x: 80.0, y: 80.0, z: 0.0 },
                },
            ],
        };

        let assets = AssetDb {
            assets: vec![
                AssetEntry { id: Uuid::new_v4(), name: "ItemsTable".into(), kind: "ELN_DataTables".into() },
                AssetEntry { id: Uuid::new_v4(), name: "MobSpawns".into(), kind: "ELN_DataTables".into() },
                AssetEntry { id: Uuid::new_v4(), name: "QuestMainline".into(), kind: "ELN_DataTables".into() },
                AssetEntry { id: Uuid::new_v4(), name: "WorldSeed_Primary".into(), kind: "ELN_Seeds".into() },
                AssetEntry { id: Uuid::new_v4(), name: "RegionSeed_North".into(), kind: "ELN_Seeds".into() },
                AssetEntry { id: Uuid::new_v4(), name: "StarterFantasyPack".into(), kind: "ELN_ModPacks".into() },
            ],
        };

        let place_actor_categories = vec![
            PlaceActorCategory {
                name: "Basic".into(),
                items: vec!["Empty Actor".into(), "Lights".into(), "Camera".into(), "Volume".into()],
            },
            PlaceActorCategory {
                name: "Elniron: Regions".into(),
                items: vec!["Region Anchor".into(), "Portal Gate".into(), "Dungeon Entrance".into()],
            },
            PlaceActorCategory {
                name: "Elniron: MMO".into(),
                items: vec!["Spawn Node".into(), "Vendor Node".into(), "Patrol Route".into(), "Safe Zone".into()],
            },
            PlaceActorCategory {
                name: "Elniron: ProcGen".into(),
                items: vec!["Biome Emitter".into(), "Noise Field".into(), "Spline Scatter".into()],
            },
            PlaceActorCategory {
                name: "Elniron: Gameplay".into(),
                items: vec!["Interactable".into(), "Loot Spawner".into(), "Dialogue Trigger".into()],
            },
        ];

        Self {
            project_name: "ElnironProject".into(),
            map_name: "ElnironMap".into(),
            world,
            assets,
            place_actor_categories,
            search_place_actors: String::new(),
            search_outliner: String::new(),
            search_assets: String::new(),
            outliner_tag_filter: "All".into(),
            asset_path: "/Game/Elniron".into(),
            overlay: OverlayState {
                region_grid: true,
                biome_heatmap: false,
                spawn_density: false,
                quest_volumes: false,
                net_interest_zones: false,
            },
            active_bottom_tab: 0,
        }
    }
}
