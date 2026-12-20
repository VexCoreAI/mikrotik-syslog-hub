use laravel::http::client;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::Setting;

#[laravel::input]
#[validate(anyone)]
pub struct UpdateSettings {
    #[serde(default)]
    pub waha_enabled: bool,
    pub waha_url: Option<String>,
    pub waha_api_key: Option<String>,
    pub waha_session: Option<String>,
    pub waha_dedup_seconds: Option<i64>,
    pub waha_group_critical: Option<String>,
    pub waha_group_change: Option<String>,
    pub waha_group_login_fail: Option<String>,
    pub waha_group_syslog: Option<String>,
    #[serde(default)]
    pub zabbix_enabled: bool,
    pub zabbix_host: Option<String>,
    pub zabbix_port: Option<i64>,
    #[serde(default)]
    pub gateway_enabled: bool,
    pub gateway_url: Option<String>,
    pub gateway_token: Option<String>,
    pub gateway_kinds: Option<String>,
    pub primary_tz_label: Option<String>,
    pub primary_tz_offset_hours: Option<i64>,
    pub secondary_tz_label: Option<String>,
    pub secondary_tz_offset_hours: Option<i64>,
}

pub async fn index() -> laravel::Result<Page> {
    let settings = Setting::all_map().await?;

    Ok(inertia::render("Settings", props! { settings }))
}

pub async fn update(Valid(input): Valid<UpdateSettings>) -> laravel::Result<Redirect> {
    Setting::set_value("waha_enabled", if input.waha_enabled { "1" } else { "0" }).await?;
    Setting::set_value("zabbix_enabled", if input.zabbix_enabled { "1" } else { "0" }).await?;
    Setting::set_value("gateway_enabled", if input.gateway_enabled { "1" } else { "0" }).await?;

    let pairs: [(&str, String); 17] = [
        ("waha_url", input.waha_url.unwrap_or_default()),
        ("waha_api_key", input.waha_api_key.unwrap_or_default()),
        ("waha_session", input.waha_session.unwrap_or_default()),
        (
            "waha_dedup_seconds",
            input
                .waha_dedup_seconds
                .map(|v| v.to_string())
                .unwrap_or_default(),
        ),
        ("waha_group_critical", input.waha_group_critical.unwrap_or_default()),
        ("waha_group_change", input.waha_group_change.unwrap_or_default()),
        ("waha_group_login_fail", input.waha_group_login_fail.unwrap_or_default()),
        ("waha_group_syslog", input.waha_group_syslog.unwrap_or_default()),
        ("zabbix_host", input.zabbix_host.unwrap_or_default()),
        (
            "zabbix_port",
            input.zabbix_port.map(|v| v.to_string()).unwrap_or_default(),
        ),
        ("gateway_url", input.gateway_url.unwrap_or_default()),
        ("gateway_token", input.gateway_token.unwrap_or_default()),
        ("gateway_kinds", input.gateway_kinds.unwrap_or_default()),
        ("primary_tz_label", input.primary_tz_label.unwrap_or_default()),
        (
            "primary_tz_offset_hours",
            input
                .primary_tz_offset_hours
                .map(|v| v.to_string())
                .unwrap_or_default(),
        ),
        ("secondary_tz_label", input.secondary_tz_label.unwrap_or_default()),
        (
            "secondary_tz_offset_hours",
            input
                .secondary_tz_offset_hours
                .map(|v| v.to_string())
                .unwrap_or_default(),
        ),
    ];

    for (key, value) in pairs {
        Setting::set_value(key, value).await?;
    }

    inertia::flash("status", "Settings saved. Rust ingestor syncs automatically.")?;

    Ok(redirect!(index))
}

pub async fn test_gateway() -> laravel::Result<Redirect> {
    let url = Setting::get_value("gateway_url", "").await?;
    let url = url.trim().trim_end_matches('/').to_string();

    if url.is_empty() {
        inertia::flash("error", "ASA Gateway URL is required.")?;
        return Ok(redirect!(index));
    }

    let token = Setting::get_value("gateway_token", "").await?;
    let mut req = client::get(format!("{url}/health")).timeout(6.seconds());
    if !token.is_empty() {
        req = req.header("Authorization", format!("Bearer {token}"));
    }

    match req.await {
        Ok(resp) if resp.successful() => {
            inertia::flash("status", "ASA Gateway health check succeeded.")?;
        }
        Ok(resp) => {
            inertia::flash(
                "error",
                format!("ASA Gateway returned HTTP {}", resp.status().as_u16()),
            )?;
        }
        Err(err) => {
            inertia::flash("error", format!("ASA Gateway request failed: {err}"))?;
        }
    }

    Ok(redirect!(index))
}
