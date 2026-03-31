mod napcat;

use std::sync::Arc;

use anyhow::{anyhow, Result};
use async_trait::async_trait;

use crate::{config::AppConfig, models::Rkey};

pub use napcat::NapcatProvider;

#[async_trait]
pub trait RkeyProvider: Send + Sync {
    fn name(&self) -> &'static str;
    async fn fetch_rkey(&self) -> Result<Rkey>;
}

pub fn build_provider(cfg: &AppConfig) -> Result<Arc<dyn RkeyProvider>> {
    match &cfg.rkey_server_type {
        crate::config::RkeyServerType::Napcat => Ok(Arc::new(NapcatProvider::new(cfg.clone())?)),
        crate::config::RkeyServerType::Other(v) => Err(anyhow!(
            "unsupported R_KEY_SERVER_TYPE={}; supported: napcat",
            v
        )),
    }
}
