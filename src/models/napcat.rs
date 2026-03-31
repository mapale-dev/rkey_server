use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Response {
    pub status: String,
    pub retcode: i32,
    pub data: Vec<Entry>,
    pub message: String,
    pub wording: String,
    pub echo: Option<serde_json::Value>,
    #[serde(rename = "stream")]
    pub stream_type: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Entry {
    #[serde(rename = "type")]
    pub entry_type: String, // "private" 或 "group"
    pub rkey: String,
    #[serde(rename = "created_at")]
    pub created_at: u64,
    pub ttl: u32,
}
