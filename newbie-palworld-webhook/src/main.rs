mod palserver_info;
mod palworld_api;
mod palworld_models;

use crate::palserver_info::{pal_player_list, pal_server_info, pal_server_offline};
use crate::palworld_api::PalworldApiClient;
use crossbeam_channel::{bounded, select, tick, Receiver};
use newbie_discord_webhook::discord_webhook::DiscordWebhookClient;
use newbie_discord_webhook::discord_webhook::WebhookResponse;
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
    let palworld_rest_api_url = env::var("PALWORLD_REST_API_URL").unwrap();
    let palworld_rest_api_password = env::var("PALWORLD_REST_API_PASSWORD").unwrap();

    println!("PALWORLD_REST_API URL: {palworld_rest_api_url}");
    println!("PALWORLD_REST_API_PASSWORD: [REDACTED]");

    let raw_webhook_url = env::var("WEBHOOK_URL").unwrap();
    let webhook_url = Url::parse(&raw_webhook_url).unwrap();

    let palworld_api_client = PalworldApiClient::new(
        Url::parse(palworld_rest_api_url.as_str()).unwrap(),
        palworld_rest_api_password,
    );

    let raw_message_id = env::var("MESSAGE_ID").unwrap();
    let webhook_interval = env::var("WEBHOOK_INTERVAL")
        .unwrap()
        .parse::<u64>()
        .unwrap();

    println!("WEBHOOK_URL: {raw_webhook_url}");
    println!("MESSAGE_ID: {raw_message_id}");
    println!("WEBHOOK_INTERVAL: {webhook_interval}");

    let discord_webhook_client: DiscordWebhookClient = DiscordWebhookClient::new(webhook_url);

    let ctrl_c_events = ctrl_channel()?;
    let ticks = tick(Duration::from_secs(webhook_interval));
    loop {
        select! {
            recv(ticks) -> _ => {
                let is_up = palworld_api_client.is_up().await;
                if is_up {
                    let server_info = palworld_api_client.get_server_info().await?;
                    let server_metrics = palworld_api_client.get_metrics().await?;
                    let player_list = palworld_api_client.get_player_list().await?;

                    discord_webhook_client
                        .edit(|message| {
                            message
                                .embed(|x| pal_server_info(x, &server_info, &server_metrics))
                                .embed(|x| pal_player_list(x, &player_list))
                        }, raw_message_id.clone(),
                    ).await?;
                }
                else {
                    discord_webhook_client.edit(|message| {
                        message.embed(|x| pal_server_offline(x))
                    }, raw_message_id.clone()).await?;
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
