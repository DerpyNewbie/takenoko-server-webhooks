mod system_metrics_model;

use crate::system_metrics_model::human_readable;
use crate::system_metrics_model::sys_info_embed;
use chrono::Utc;
use crossbeam_channel::select;
use crossbeam_channel::tick;
use crossbeam_channel::{bounded, Receiver};
use newbie_discord_webhook::discord_webhook::{DiscordWebhookClient, WebhookResponse};
use reqwest::Url;
use std::env;
use std::time::Duration;

fn ctrl_channel() -> Result<Receiver<()>, ctrlc::Error> {
    let (sender, receiver) = bounded(100);
    ctrlc::set_handler(move || {
        let _ = sender.send(());
    })?;

    Ok(receiver)
}

#[tokio::main]
async fn main() -> WebhookResponse<()> {
    let webhook_url = Url::parse(env::var("WEBHOOK_URL").unwrap().as_str()).unwrap();
    let message_id = env::var("MESSAGE_ID").unwrap();
    let webhook_interval = env::var("WEBHOOK_INTERVAL")
        .unwrap_or("60".to_string())
        .parse::<u64>()
        .unwrap();

    let alert_webhook_url = Url::parse(env::var("ALERT_WEBHOOK_URL").unwrap().as_str()).unwrap();
    let alert_webhook_header =
        env::var("ALERT_WEBHOOK_HEADER").unwrap_or("<@&1321861447076024433>".to_string());
    let alert_free_memory_threshold = env::var("ALERT_FREE_MEMORY_THRESHOLD")
        .unwrap_or("102400".to_string())
        .parse::<u64>()
        .unwrap();
    let alert_free_memory_interval = env::var("ALERT_FREE_MEMORY_INTERVAL")
        .unwrap_or("1800".to_string())
        .parse::<i64>()
        .unwrap();
    let alert_free_disk_threshold = env::var("ALERT_FREE_DISK_THRESHOLD")
        .unwrap_or("10485760".to_string())
        .parse::<u64>()
        .unwrap();
    let alert_free_disk_interval = env::var("ALERT_FREE_DISK_INTERVAL")
        .unwrap_or("1800".to_string())
        .parse::<i64>()
        .unwrap();

    println!("ALERT_WEBHOOK_URL={alert_webhook_url}");
    println!(
        "ALERT_FREE_MEMORY_THRESHOLD={}/{}",
        alert_free_memory_threshold,
        human_readable(alert_free_memory_threshold)
    );
    println!("ALERT_FREE_MEMORY_INTERVAL={alert_free_memory_interval}");
    println!(
        "ALERT_FREE_DISK_THRESHOLD={}/{}",
        alert_free_disk_threshold,
        human_readable(alert_free_disk_threshold)
    );
    println!("ALERT_FREE_DISK_INTERVAL={alert_free_disk_interval}");
    
    println!("WEBHOOK_URL={webhook_url}");
    println!("WEBHOOK_INTERVAL={webhook_interval}");
    println!("MESSAGE_ID={message_id}");

    println!("Creating Webhook Client...");
    let webhook_client = DiscordWebhookClient::new(webhook_url);
    let alert_webhook_client = DiscordWebhookClient::new(alert_webhook_url);

    let mut last_dsk_alert_time = Utc::now();
    let mut last_mem_alert_time = Utc::now();

    let ctrl_c_events = ctrl_channel()?;
    let ticks = tick(Duration::from_secs(webhook_interval));

    println!("Starting Reporting Loop...");
    loop {
        select! {
            recv(ticks) -> _ => {
                let dsk_info = sys_info::disk_info().unwrap();
                let mem_info = sys_info::mem_info().unwrap();
                let load_avg = sys_info::loadavg().unwrap();

                webhook_client.edit(|message| sys_info_embed(message, &load_avg, &mem_info, &dsk_info), message_id.clone()).await?;

                if dsk_info.free < alert_free_disk_threshold {
                    let now = Utc::now();
                    if alert_free_disk_interval < now.signed_duration_since(last_dsk_alert_time).num_seconds() {
                        println!("Sending disk alert!!");
                        alert_webhook_client.execute(|msg| msg.embed(|alert| alert.title(":rotating_light: ディスク使用量がいっぱいです!")
                            .description(format!("{}", alert_webhook_header).as_str())
                            .field("Threshold", human_readable(alert_free_disk_threshold).as_str(), true)
                            .field("Usage", human_readable(dsk_info.total - dsk_info.free).as_str(), true)
                            .field("Free", human_readable(dsk_info.free).as_str(), true)
                            .color("10824234")
                            .timestamp(now.to_rfc3339().as_str())))
                        .await?;
                        last_dsk_alert_time = now;
                    }
                }

                if mem_info.free < alert_free_memory_threshold {
                    let now = Utc::now();
                    if alert_free_memory_interval < now.signed_duration_since(last_mem_alert_time).num_seconds() {
                        println!("Sending memory alert!!");
                        alert_webhook_client.execute(|msg| msg.embed(|alert| alert.title(":rotating_light: メモリ使用量がいっぱいです!")
                            .description(format!("{}", alert_webhook_header).as_str())
                            .field("Threshold", human_readable(alert_free_memory_threshold).as_str(), true)
                            .field("Usage", human_readable(mem_info.total - mem_info.free).as_str(), true)
                            .field("Free", human_readable(mem_info.free).as_str(), true)
                            .color("10824234")
                            .timestamp(now.to_rfc3339().as_str())))
                        .await?;
                        last_mem_alert_time = now;
                    }
                }

            }
            recv(ctrl_c_events) -> _ => {
                println!("Ctrl-C received! Exiting...");
                break;
            }
        }
    }

    Ok(())
}
