use anyhow::{anyhow, Result};
use async_trait::async_trait;
use chrono::Local;
use reqwest::Client;

use crate::{
    config::AppConfig,
    models::{NapcatResponse, Rkey},
    providers::RkeyProvider,
};

#[derive(Clone)]
pub struct NapcatProvider {
    client: Client,
    base_url: String,
    token: String,
}

impl NapcatProvider {
    pub fn new(cfg: AppConfig) -> Result<Self> {
        let base_url = format!("http://{}:{}", cfg.napcat_host, cfg.napcat_port);

        if cfg.napcat_token.trim().is_empty() {
            return Err(anyhow!("NAPCAT_TOKEN is empty"));
        }

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(4))
            .build()?;

        Ok(Self {
            client,
            base_url,
            token: cfg.napcat_token,
        })
    }

    async fn fetch_raw(&self) -> Result<NapcatResponse> {
        let url = format!("{}/get_rkey", self.base_url);

        tracing::trace!(url = %url, "napcat request");

        let resp = self
            .client
            .post(url)
            .bearer_auth(&self.token)
            .json(&serde_json::json!({}))
            .send()
            .await?
            .error_for_status()?
            .json::<NapcatResponse>()
            .await?;

        Ok(resp)
    }
}

#[async_trait]
impl RkeyProvider for NapcatProvider {
    fn name(&self) -> &'static str {
        "napcat"
    }

    async fn fetch_rkey(&self) -> Result<Rkey> {
        let resp = self.fetch_raw().await?;

        if resp.retcode != 0 || resp.status.to_lowercase() != "ok" {
            return Err(anyhow!(
                "napcat bad response: status={}, retcode={}, message={}",
                resp.status,
                resp.retcode,
                resp.message
            ));
        }

        let private = resp.data.iter().find(|e| e.entry_type == "private");
        let group = resp.data.iter().find(|e| e.entry_type == "group");
        let (private, group) = match (private, group) {
            (Some(p), Some(g)) => (p, g),
            _ => return Err(anyhow!("napcat response missing private/group rkey")),
        };

        let private_exp = private.created_at.saturating_add(private.ttl as u64);
        let group_exp = group.created_at.saturating_add(group.ttl as u64);
        let expired_time = private_exp.min(group_exp);

        Ok(Rkey {
            private_rkey: private.rkey.clone(),
            group_rkey: group.rkey.clone(),
            expired_time,
            updated_time: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        })
    }
}
