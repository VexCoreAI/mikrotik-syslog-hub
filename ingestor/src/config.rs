use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct AppEnv {
    pub udp_addr: String,
    pub tcp_addr: String,
    pub hub_api_url: String,
    pub ingest_token: String,
    pub state_dir: PathBuf,
    pub config_sync_secs: u64,
}

impl AppEnv {
    pub fn from_env() -> Self {
        Self {
            udp_addr: env::var("SYSLOG_UDP_ADDR").unwrap_or_else(|_| "0.0.0.0:5514".into()),
            tcp_addr: env::var("SYSLOG_TCP_ADDR").unwrap_or_else(|_| "0.0.0.0:5514".into()),
            hub_api_url: env::var("HUB_API_URL")
                .unwrap_or_else(|_| "http://web:8000".into())
                .trim_end_matches('/')
                .to_string(),
            ingest_token: env::var("INGEST_TOKEN").unwrap_or_else(|_| "changeme-ingest-token".into()),
            state_dir: PathBuf::from(
                env::var("STATE_DIR").unwrap_or_else(|_| "/var/lib/mikrotik-syslog-hub".into()),
            ),
            config_sync_secs: env::var("CONFIG_SYNC_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(15),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RouterConfig {
    pub name: String,
    #[serde(default)]
    pub zabbix_host: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WahaGroups {
    #[serde(default)]
    pub critical: String,
    #[serde(default)]
    pub config_change: String,
    #[serde(default)]
    pub login_fail: String,
    #[serde(default)]
    pub syslog: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WahaConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_session")]
    pub session: String,
    #[serde(default)]
    pub groups: WahaGroups,
    #[serde(default = "default_dedup")]
    pub dedup_seconds: u64,
}

fn default_session() -> String {
    "default".into()
}

fn default_dedup() -> u64 {
    120
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ZabbixConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_zabbix_port")]
    pub port: u16,
}

fn default_zabbix_port() -> u16 {
    10051
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub token: String,
    #[serde(default = "default_gateway_kinds")]
    pub kinds: String,
}

fn default_gateway_kinds() -> String {
    "critical,login_fail".into()
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            url: String::new(),
            token: String::new(),
            kinds: default_gateway_kinds(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicConfig {
    #[serde(default)]
    pub routers: HashMap<String, RouterConfig>,
    #[serde(default)]
    pub waha: WahaConfig,
    #[serde(default)]
    pub zabbix: ZabbixConfig,
    #[serde(default)]
    pub gateway: GatewayConfig,
    #[serde(default = "default_tz_primary")]
    pub primary_tz_label: String,
    #[serde(default = "default_tz_primary_offset")]
    pub primary_tz_offset_hours: i32,
    #[serde(default)]
    pub secondary_tz_label: Option<String>,
    #[serde(default)]
    pub secondary_tz_offset_hours: Option<i32>,
}

fn default_tz_primary() -> String {
    "WIB".into()
}

fn default_tz_primary_offset() -> i32 {
    7
}

impl Default for DynamicConfig {
    fn default() -> Self {
        Self {
            routers: HashMap::new(),
            waha: WahaConfig::default(),
            zabbix: ZabbixConfig::default(),
            gateway: GatewayConfig::default(),
            primary_tz_label: default_tz_primary(),
            primary_tz_offset_hours: default_tz_primary_offset(),
            secondary_tz_label: Some("WIT".into()),
            secondary_tz_offset_hours: Some(9),
        }
    }
}
