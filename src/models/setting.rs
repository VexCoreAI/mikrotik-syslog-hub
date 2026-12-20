use std::collections::HashMap;

use laravel::model::{create, model, update};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Router;

#[model]
pub struct Setting {
    #[key]
    pub key: String,
    pub value: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize)]
pub struct IngestorRouterConfig {
    pub name: String,
    pub zabbix_host: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WahaGroupsConfig {
    pub critical: String,
    pub config_change: String,
    pub login_fail: String,
    pub syslog: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WahaConfig {
    pub enabled: bool,
    pub url: String,
    pub api_key: String,
    pub session: String,
    pub dedup_seconds: i64,
    pub groups: WahaGroupsConfig,
}

#[derive(Debug, Clone, Serialize)]
pub struct ZabbixConfig {
    pub enabled: bool,
    pub host: String,
    pub port: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GatewayConfig {
    pub enabled: bool,
    pub url: String,
    pub token: String,
    pub kinds: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct IngestorConfig {
    pub routers: HashMap<String, IngestorRouterConfig>,
    pub waha: WahaConfig,
    pub zabbix: ZabbixConfig,
    pub gateway: GatewayConfig,
    pub primary_tz_label: String,
    pub primary_tz_offset_hours: i64,
    pub secondary_tz_label: Option<String>,
    pub secondary_tz_offset_hours: Option<i64>,
}

impl Setting {
    pub async fn all_map() -> laravel::Result<HashMap<String, String>> {
        let rows = Self::query().get().await?;
        let mut map = HashMap::with_capacity(rows.len());
        for row in rows {
            if let Some(value) = row.value {
                map.insert(row.key, value);
            }
        }
        Ok(map)
    }

    pub async fn get_value(key: &str, default: &str) -> laravel::Result<String> {
        let found = Self::find(key.to_string()).await?;
        Ok(found
            .and_then(|s| s.value)
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| default.to_string()))
    }

    pub async fn set_value(key: &str, value: impl Into<String>) -> laravel::Result<()> {
        let val = value.into();
        if let Some(mut existing) = Self::find(key.to_string()).await? {
            update!(existing { value: Some(val) }).await?;
        } else {
            create!(Setting {
                key: key.to_string(),
                value: Some(val),
            })
            .await?;
        }
        Ok(())
    }

    pub async fn as_ingestor_config() -> laravel::Result<IngestorConfig> {
        let all = Self::all_map().await?;
        let active_routers = Router::query()
            .filter(Router::is_active.eq(true))
            .get()
            .await?;

        let mut routers = HashMap::with_capacity(active_routers.len());
        for router in active_routers {
            let zabbix_host = router
                .zabbix_host
                .clone()
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| router.name.clone());
            routers.insert(
                router.ip_address,
                IngestorRouterConfig {
                    name: router.name,
                    zabbix_host,
                },
            );
        }

        let get = |k: &str, d: &str| -> String {
            all.get(k).cloned().unwrap_or_else(|| d.to_string())
        };

        let secondary_tz_label = all
            .get("secondary_tz_label")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| (!all.contains_key("secondary_tz_label")).then(|| "WIT".to_string()));

        let secondary_tz_offset_hours = match all.get("secondary_tz_offset_hours") {
            Some(v) if !v.trim().is_empty() => v.trim().parse::<i64>().ok(),
            Some(_) => None,
            None => Some(9),
        };

        Ok(IngestorConfig {
            routers,
            waha: WahaConfig {
                enabled: get("waha_enabled", "0") == "1",
                url: get("waha_url", ""),
                api_key: get("waha_api_key", ""),
                session: {
                    let s = get("waha_session", "default");
                    if s.is_empty() { "default".to_string() } else { s }
                },
                dedup_seconds: get("waha_dedup_seconds", "120").parse().unwrap_or(120),
                groups: WahaGroupsConfig {
                    critical: get("waha_group_critical", ""),
                    config_change: get("waha_group_change", ""),
                    login_fail: get("waha_group_login_fail", ""),
                    syslog: get("waha_group_syslog", ""),
                },
            },
            zabbix: ZabbixConfig {
                enabled: get("zabbix_enabled", "0") == "1",
                host: get("zabbix_host", ""),
                port: get("zabbix_port", "10051").parse().unwrap_or(10051),
            },
            gateway: GatewayConfig {
                enabled: get("gateway_enabled", "0") == "1",
                url: get("gateway_url", ""),
                token: get("gateway_token", ""),
                kinds: {
                    let k = get("gateway_kinds", "critical,login_fail");
                    if k.is_empty() {
                        "critical,login_fail".to_string()
                    } else {
                        k
                    }
                },
            },
            primary_tz_label: {
                let l = get("primary_tz_label", "WIB");
                if l.is_empty() { "WIB".to_string() } else { l }
            },
            primary_tz_offset_hours: get("primary_tz_offset_hours", "7").parse().unwrap_or(7),
            secondary_tz_label,
            secondary_tz_offset_hours,
        })
    }
}
