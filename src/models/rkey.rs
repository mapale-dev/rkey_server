use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Rkey {
    pub private_rkey: String,
    pub group_rkey: String,
    pub expired_time: u64,
    pub updated_time: String,
}
