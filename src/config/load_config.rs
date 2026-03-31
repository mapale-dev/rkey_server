use std::env;

#[derive(Debug, Clone)]
pub enum RkeyServerType {
    Napcat,
    Other(String),
}

impl RkeyServerType {
    pub fn parse(v: String) -> Self {
        match v.to_lowercase().as_str() {
            "napcat" => Self::Napcat,
            _ => Self::Other(v),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Napcat => "napcat",
            Self::Other(v) => v.as_str(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub rkey_server_type: RkeyServerType,

    pub napcat_host: String,
    pub napcat_port: u16,
    pub napcat_token: String,

    pub poll_interval_secs: u64,

    pub bind_host: String,
    pub bind_port: u16,
}

fn env_string(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_u16(key: &str, default: u16) -> u16 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(default)
}

fn env_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(default)
}

pub fn load_config() -> AppConfig {
    // Optional: load from .env if present.
    let _ = dotenvy::dotenv();

    AppConfig {
        rkey_server_type: RkeyServerType::parse(env_string("R_KEY_SERVER_TYPE", "napcat")),

        napcat_host: env_string("NAPCAT_HOST", "localhost"),
        napcat_port: env_u16("NAPCAT_PORT", 6234),
        napcat_token: env_string("NAPCAT_TOKEN", ""),

        poll_interval_secs: env_u64("POLL_INTERVAL_SECS", 5),

        bind_host: env_string("BIND_HOST", "0.0.0.0"),
        bind_port: env_u16("BIND_PORT", 3000),
    }
}
