use anyhow::Context;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::fs;
use std::{collections::HashSet, sync::RwLock};
use tracing::info;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub clickhouse_url: String,
    pub clickhouse_db: String,
    pub clickhouse_username: Option<String>,
    pub clickhouse_password: Option<String>,
    #[serde(default = "clickhouse_flush_interval")]
    pub clickhouse_flush_interval: u64,
    #[serde(default = "default_listen_address")]
    pub listen_address: String,
    pub channels: RwLock<HashSet<String>>,
    #[serde(rename = "clientID")]
    pub client_id: String,
    pub client_secret: String,
    pub admins: Vec<String>,
    #[serde(default)]
    pub opt_out: DashMap<String, bool>,
    #[serde(rename = "adminAPIKey")]
    pub admin_api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit: Option<RateLimitConfig>,
    #[serde(skip)]
    config_path: Option<std::path::PathBuf>,
}

impl Config {
    pub fn load(config_path: &std::path::Path) -> anyhow::Result<Self> {
        let contents = fs::read_to_string(config_path)
            .with_context(|| format!("Failed to load config from {}", config_path.display()))?;
        let mut s: Self = serde_json::from_str(&contents).context("Config deserializtion error")?;
        s.config_path = Some(config_path.to_owned());
        Ok(s)
    }

    pub fn save(&self) -> anyhow::Result<()> {
        info!("Updating config");
        let json = serde_json::to_string_pretty(self)?;
        fs::write(self.config_path.as_ref().expect("config path should always be available"), json)?;

        Ok(())
    }
}

fn default_listen_address() -> String {
    String::from("0.0.0.0:8025")
}

fn clickhouse_flush_interval() -> u64 {
    10
}

/// Per-client request limit kept in Redis. A client that goes over
/// `max_requests` in `window_seconds` is banned; each further offense within
/// `strike_memory_seconds` moves it to the next, longer entry of `ban_seconds`.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitConfig {
    pub redis_url: String,
    #[serde(default = "rate_limit_key_prefix")]
    pub key_prefix: String,
    #[serde(default = "rate_limit_window_seconds")]
    pub window_seconds: u64,
    #[serde(default = "rate_limit_max_requests")]
    pub max_requests: u64,
    #[serde(default = "rate_limit_ban_seconds")]
    pub ban_seconds: Vec<u64>,
    #[serde(default = "rate_limit_strike_memory_seconds")]
    pub strike_memory_seconds: u64,
    /// Take the client address from `CF-Connecting-IP`. Only enable this when
    /// the server can't be reached except through Cloudflare.
    #[serde(default)]
    pub trust_cloudflare: bool,
    /// IPv6 clients are grouped by this prefix length.
    #[serde(default = "rate_limit_ipv6_prefix")]
    pub ipv6_prefix: u8,
    /// Addresses or CIDR ranges that are never limited.
    #[serde(default)]
    pub allowlist: Vec<String>,
    /// Path prefixes that are never limited.
    #[serde(default = "rate_limit_exempt_paths")]
    pub exempt_paths: Vec<String>,
    /// How long to wait for Redis before letting the request through.
    #[serde(default = "rate_limit_redis_timeout_ms")]
    pub redis_timeout_ms: u64,
}

fn rate_limit_key_prefix() -> String {
    String::from("rustlog:ratelimit")
}

fn rate_limit_window_seconds() -> u64 {
    60
}

fn rate_limit_max_requests() -> u64 {
    60
}

fn rate_limit_ban_seconds() -> Vec<u64> {
    // 1 hour, 1 day, 1 week, 30 days
    vec![3_600, 86_400, 604_800, 2_592_000]
}

fn rate_limit_strike_memory_seconds() -> u64 {
    2_592_000
}

fn rate_limit_ipv6_prefix() -> u8 {
    64
}

fn rate_limit_exempt_paths() -> Vec<String> {
    [
        "/assets",
        "/docs",
        "/openapi.json",
        "/metrics",
        "/capabilities",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

fn rate_limit_redis_timeout_ms() -> u64 {
    250
}
