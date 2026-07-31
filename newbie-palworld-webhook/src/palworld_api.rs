use crate::palworld_models::{PalworldPlayerList, PalworldServerInfo, PalworldServerMetrics};
use base64::engine::general_purpose;
use base64::Engine;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::{header, Client, Url};
use serde::de::DeserializeOwned;
use std::io::ErrorKind::{ConnectionRefused, InvalidInput};
use std::time::Duration;

pub type PalworldApiResponse<Type> = Result<Type, Box<dyn std::error::Error + Send + Sync>>;

pub struct PalworldApiClient {
    client: Client,
    url: Url,
}

impl PalworldApiClient {
    pub fn new(url: Url, password: String) -> Self {
        let client_builder = Client::builder();
        let mut header = HeaderMap::new();

        header.insert(header::ACCEPT, HeaderValue::from_static("application/json"));
        header.insert(
            header::AUTHORIZATION,
            HeaderValue::from_str(&format!(
                "token {}",
                general_purpose::STANDARD.encode(&format!("admin:{}", password))
            ))
            .unwrap(),
        );

        Self {
            client: client_builder
                .default_headers(header)
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap(),
            url,
        }
    }

    pub async fn is_up(&self) -> bool {
        let result = self.send_get_request::<PalworldServerInfo>("info").await;
        result.is_ok()
    }

    pub async fn get_server_info(&self) -> PalworldApiResponse<PalworldServerInfo> {
        self.send_get_request("info").await
    }

    pub async fn get_metrics(&self) -> PalworldApiResponse<PalworldServerMetrics> {
        self.send_get_request("metrics").await
    }

    pub async fn get_player_list(&self) -> PalworldApiResponse<PalworldPlayerList> {
        self.send_get_request("players").await
    }

    async fn send_get_request<Type>(&self, endpoint: &str) -> PalworldApiResponse<Type>
    where
        Type: DeserializeOwned,
    {
        let mut get_url = self.url.clone();

        get_url
            .path_segments_mut()
            .unwrap()
            .pop_if_empty()
            .push(endpoint);

        let request = self.client.get(get_url).build().unwrap();
        let response = self.client.execute(request).await;

        if response.is_err() {
            return Err(Box::new(std::io::Error::new(
                ConnectionRefused,
                response.err().unwrap(),
            )));
        }

        let response = response.unwrap();

        if response.status().is_success() {
            Ok(serde_json::from_str(response.text().await.unwrap().as_str()).unwrap())
        } else {
            Err(Box::new(std::io::Error::new(
                InvalidInput,
                response.text().await?,
            )))
        }
    }
}
