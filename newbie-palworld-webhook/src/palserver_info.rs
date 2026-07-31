use crate::palworld_models::{PalworldPlayerList, PalworldServerInfo, PalworldServerMetrics};
use chrono::{TimeDelta, Utc};
use newbie_discord_webhook::discord_models::Embed;
use std::time::Duration;
use string_builder::Builder;

fn duration_to_string(dur: TimeDelta) -> String {
    let total_secs = dur.num_seconds();

    let secs = dur.num_seconds() % 60;
    if dur.num_minutes() <= 0 {
        return format!("{total_secs}s");
    }

    let mins = dur.num_minutes() % 60;
    if dur.num_hours() <= 0 {
        return format!("{mins}m {secs}s");
    }

    let hours = dur.num_hours() % 24;
    if dur.num_days() <= 0 {
        return format!("{hours}h {mins}m {secs}s");
    }

    let days = dur.num_days();
    format!("{days}d {hours}h {mins}m {secs}s")
}

pub fn pal_server_info<'a>(
    embed: &'a mut Embed,
    info: &PalworldServerInfo,
    metrics: &PalworldServerMetrics,
) -> &'a mut Embed {
    embed
        .title("Palworld Server Information")
        .field("Server Name", info.server_name.as_str(), true)
        .field("Version", info.version.as_str(), true)
        .field(
            "Uptime",
            duration_to_string(
                TimeDelta::from_std(Duration::from_secs(metrics.uptime as u64)).unwrap(),
            )
            .as_str(),
            true,
        )
        .field(
            "Server FPS",
            format!("{:.1}", metrics.server_fps).as_str(),
            true,
        )
        .field(
            "Current Players",
            format!("{}/{}", metrics.current_players, metrics.max_players).as_str(),
            true,
        )
        .field(
            "In-Game Time",
            format!("{} days", metrics.days).as_str(),
            true,
        )
        .timestamp(Utc::now().to_rfc3339().as_str())
}

pub fn pal_player_list<'a>(embed: &'a mut Embed, list: &PalworldPlayerList) -> &'a mut Embed {
    let mut builder = Builder::default();
    for player in &list.players {
        builder.append("- ");
        builder.append(player.name.as_str());
        builder.append(" (Lv ");
        builder.append(player.level.to_string().as_str());
        builder.append(")");
        builder.append("\n");
    }

    if list.players.len() == 0 {
        builder.append("誰もいません... :pleading_face:");
    }

    embed
        .title("Palworld Server Online Players")
        .description(builder.string().unwrap().as_str())
        .timestamp(Utc::now().to_rfc3339().as_str())
}

pub fn pal_server_offline<'a>(embed: &'a mut Embed) -> &'a mut Embed {
    let mut builder = Builder::default();
    builder.append("サーバーがオフラインです... :pleading_face:");
    embed
        .title("Server is Offline!")
        .description(builder.string().unwrap().as_str())
        .timestamp(Utc::now().to_rfc3339().as_str())
}
