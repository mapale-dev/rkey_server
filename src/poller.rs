use std::{sync::Arc, time::Duration};

use tokio::task::JoinHandle;

use crate::{providers::RkeyProvider, state::AppState};

pub fn spawn(state: AppState, provider: Arc<dyn RkeyProvider>, interval_secs: u64) -> JoinHandle<()> {
    tokio::spawn(async move {
        tracing::info!(
            provider = provider.name(),
            interval_secs,
            "rkey polling started"
        );

        let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs));
        loop {
            ticker.tick().await;

            match provider.fetch_rkey().await {
                Ok(rkey) => {
                    *state.latest.write().await = Some(rkey);
                    tracing::debug!(provider = provider.name(), "rkey updated");
                }
                Err(err) => {
                    tracing::warn!(provider = provider.name(), error = %err, "rkey fetch failed");
                }
            }
        }
    })
}
