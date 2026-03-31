use std::sync::Arc;

use tokio::sync::RwLock;

use crate::models::Rkey;

#[derive(Clone)]
pub struct AppState {
    pub latest: Arc<RwLock<Option<Rkey>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            latest: Arc::new(RwLock::new(None)),
        }
    }
}
