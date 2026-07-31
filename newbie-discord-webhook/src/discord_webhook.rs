use crate::discord_models::{EditMessage, Message};
use reqwest::{Client, Response, Url};
use std::io::ErrorKind::InvalidInput;
use std::time::Duration;

type Snowflake = String;

pub type WebhookResponse<Type> = Result<Type, Box<dyn std::error::Error + Send + Sync>>;

pub struct DiscordWebhookClient {
    client: Client,
    webhook_url: Url,
}

impl DiscordWebhookClient {
    pub fn new(webhook_url: Url) -> Self {
        let client_builder = Client::builder();

        Self {
            client: client_builder
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap(),
            webhook_url,
        }
    }

    pub async fn execute<Func>(&self, function: Func) -> WebhookResponse<bool>
    where
        Func: Fn(&mut Message) -> &mut Message,
    {
        let mut message = Message::new();
        function(&mut message);

        let body = serde_json::to_string(&message)?;
        let request = self
            .client
            .post(self.webhook_url.clone())
            .header("content-type", "application/json")
            .body(body)
            .build()?;

        let response = self.client.execute(request).await?;
        if response.status().is_success() {
            Ok(true)
        } else {
            Err(Box::new(std::io::Error::new(
                InvalidInput,
                response.text().await?,
            )))
        }
    }

    pub async fn get(&self, id: Snowflake) -> WebhookResponse<Message> {
        let mut get_url = self.webhook_url.clone();

        get_url
            .path_segments_mut()
            .unwrap()
            .pop_if_empty()
            .push("messages")
            .push(id.as_str());

        let request = self.client.get(get_url).build()?;

        let response = self.client.execute(request).await?;
        Self::message_response(response).await
    }

    pub async fn edit<Func>(&self, function: Func, id: Snowflake) -> WebhookResponse<Message>
    where
        Func: Fn(&mut EditMessage) -> &mut EditMessage,
    {
        let mut message = EditMessage::new();
        function(&mut message);

        let body = serde_json::to_string(&message)?;
        println!("{}", body.clone());

        let mut edit_url = self.webhook_url.clone();

        edit_url
            .path_segments_mut()
            .unwrap()
            .pop_if_empty()
            .push("messages")
            .push(id.as_str());

        let request = self
            .client
            .patch(edit_url)
            .header("content-type", "application/json")
            .body(body)
            .build()?;

        let response = self.client.execute(request).await?;
        Self::message_response(response).await
    }

    async fn message_response(response: Response) -> WebhookResponse<Message> {
        if response.status().is_success() {
            Ok(serde_json::from_str(&response.text().await?)?)
        } else {
            Err(Box::new(std::io::Error::new(
                InvalidInput,
                response.text().await?,
            )))
        }
    }
}
