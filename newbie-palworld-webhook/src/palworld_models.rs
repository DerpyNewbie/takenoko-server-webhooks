use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct PalworldServerInfo {
    pub version: String,
    #[serde(rename = "servername")]
    pub server_name: String,
    pub description: String,
    #[serde(rename = "worldguid")]
    pub world_guid: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PalworldServerMetrics {
    #[serde(rename = "serverfps")]
    pub server_fps: i32,
    #[serde(rename = "currentplayernum")]
    pub current_players: i32,
    #[serde(rename = "serverframetime")]
    pub server_frame_time: f64,
    #[serde(rename = "maxplayernum")]
    pub max_players: i32,
    pub uptime: i64,
    pub days: i64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PalworldPlayerList {
    pub players: Vec<PalworldPlayer>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PalworldPlayer {
    pub name: String,
    #[serde(rename = "accountName")]
    pub account_name: String,
    #[serde(rename = "playerId")]
    pub player_id: String,
    #[serde(rename = "userId")]
    pub user_id: String,
    pub ip: String,
    pub ping: f64,
    pub location_x: f64,
    pub location_y: f64,
    pub level: i32,
    pub building_count: i32,
}
