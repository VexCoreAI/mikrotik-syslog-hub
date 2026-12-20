use crate::config::{AppEnv, DynamicConfig};
use crate::parser::{EventKind, ParsedEvent};
use chrono::FixedOffset;
use reqwest::Client;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tracing::{debug, warn};

pub struct Forwarder {
    client: Client,
    env: AppEnv,
    dedup: Arc<Mutex<HashMap<String, Instant>>>,
}

impl Forwarder {
    pub fn new(env: AppEnv) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(8))
            .build()
            .expect("reqwest client");
        Self {
            client,
            env,
            dedup: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn fetch_config(&self) -> Option<DynamicConfig> {
        let url = format!("{}/api/internal/config", self.env.hub_api_url);
        let resp = self
            .client
            .get(&url)
            .header("X-Ingest-Token", &self.env.ingest_token)
            .send()
            .await
            .ok()?;
        if !resp.status().is_success() {
            return None;
        }
        resp.json::<DynamicConfig>().await.ok()
    }

    pub async fn dispatch(&self, event: ParsedEvent, cfg: DynamicConfig) {
        self.send_to_hub(&event).await;
        if let Some(ref msg) = event.whatsapp_message {
            self.send_to_waha(&event.kind, msg, &cfg).await;
        }
        if cfg.zabbix.enabled && !cfg.zabbix.host.is_empty() {
            self.send_to_zabbix(&event, &cfg).await;
        }
        if cfg.gateway.enabled && !cfg.gateway.url.is_empty() {
            self.send_to_gateway(&event, &cfg).await;
        }
    }

    async fn send_to_hub(&self, event: &ParsedEvent) {
        let url = format!("{}/api/internal/events", self.env.hub_api_url);
        match self
            .client
            .post(&url)
            .header("X-Ingest-Token", &self.env.ingest_token)
            .json(event)
            .send()
            .await
        {
            Ok(r) if !r.status().is_success() => {
                warn!("hub ingest returned {}", r.status());
            }
            Err(e) => debug!("hub ingest skipped/offline: {e}"),
            _ => {}
        }
    }

    async fn send_to_waha(&self, kind: &EventKind, text: &str, cfg: &DynamicConfig) {
        if !cfg.waha.enabled || cfg.waha.url.is_empty() {
            return;
        }
        let chat_id = match kind {
            EventKind::Critical => &cfg.waha.groups.critical,
            EventKind::Change => &cfg.waha.groups.config_change,
            EventKind::LoginFail => &cfg.waha.groups.login_fail,
            EventKind::Syslog => &cfg.waha.groups.syslog,
            EventKind::LoginOk | EventKind::Logout => return,
        };
        if chat_id.is_empty() {
            return;
        }

        // Dedup key ignores the last timestamp line
        let dedup_key = format!(
            "{}:{chat_id}:{}",
            kind.as_str(),
            text.lines().take(text.lines().count().saturating_sub(1)).collect::<Vec<_>>().join("\n")
        );
        {
            let mut map = self.dedup.lock().await;
            let now = Instant::now();
            map.retain(|_, t| now.duration_since(*t).as_secs() < cfg.waha.dedup_seconds.max(10));
            if map.contains_key(&dedup_key) {
                debug!("waha dedup hit for {}", kind.as_str());
                return;
            }
            map.insert(dedup_key, now);
        }

        let url = format!("{}/api/sendText", cfg.waha.url.trim_end_matches('/'));
        let mut req = self.client.post(&url).json(&json!({
            "session": cfg.waha.session,
            "chatId": chat_id,
            "text": text,
        }));
        if !cfg.waha.api_key.is_empty() {
            req = req.header("X-Api-Key", &cfg.waha.api_key);
        }
        if let Err(e) = req.send().await {
            warn!("waha send failed: {e}");
        }
    }

    async fn send_to_zabbix(&self, event: &ParsedEvent, cfg: &DynamicConfig) {
        let key = match event.kind {
            EventKind::Critical | EventKind::LoginFail => "mikrotik.syslog.alert",
            _ => "mikrotik.syslog.event",
        };
        let payload = json!({
            "request": "sender data",
            "data": [{
                "host": event.zabbix_host,
                "key": key,
                "value": format!("[{}] {}", event.topic, event.raw_body),
                "clock": event.occurred_at.timestamp(),
            }]
        })
        .to_string();

        let bytes = payload.as_bytes();
        let mut frame = Vec::with_capacity(13 + bytes.len());
        frame.extend_from_slice(b"ZBXD\x01");
        frame.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        frame.extend_from_slice(bytes);

        let addr = format!("{}:{}", cfg.zabbix.host, cfg.zabbix.port);
        match tokio::time::timeout(Duration::from_secs(4), TcpStream::connect(&addr)).await {
            Ok(Ok(mut stream)) => {
                if stream.write_all(&frame).await.is_ok() {
                    let mut buf = [0u8; 256];
                    let _ = stream.read(&mut buf).await;
                }
            }
            Ok(Err(e)) => warn!("zabbix connect {addr} failed: {e}"),
            Err(_) => warn!("zabbix connect {addr} timeout"),
        }
    }

    async fn send_to_gateway(&self, event: &ParsedEvent, cfg: &DynamicConfig) {
        if !gateway_accepts_kind(&cfg.gateway.kinds, &event.kind) {
            return;
        }

        let url = format!("{}/zabbix", cfg.gateway.url.trim().trim_end_matches('/'));
        let payload = build_gateway_payload(event, cfg);

        let mut req = self.client.post(&url).json(&payload);
        if !cfg.gateway.token.is_empty() {
            req = req.bearer_auth(&cfg.gateway.token);
        }

        match req.send().await {
            Ok(resp) if !resp.status().is_success() => {
                warn!("asa gateway returned {}", resp.status());
            }
            Err(e) => warn!("asa gateway send failed: {e}"),
            _ => {}
        }
    }
}

pub fn gateway_accepts_kind(kinds_csv: &str, kind: &EventKind) -> bool {
    let target = kind.as_str();
    kinds_csv
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .any(|k| k.eq_ignore_ascii_case(target))
}

pub fn build_gateway_payload(event: &ParsedEvent, cfg: &DynamicConfig) -> serde_json::Value {
    let (severity, nseverity) = match event.kind {
        EventKind::Critical => ("High", 4),
        EventKind::LoginFail => ("Warning", 2),
        EventKind::Change | EventKind::Syslog | EventKind::LoginOk | EventKind::Logout => {
            if event.severity.eq_ignore_ascii_case("critical") {
                ("High", 4)
            } else if event.severity.eq_ignore_ascii_case("error")
                || event.severity.eq_ignore_ascii_case("warning")
            {
                ("Warning", 2)
            } else {
                ("Information", 1)
            }
        }
    };

    let item = match event.kind {
        EventKind::Critical | EventKind::LoginFail => "mikrotik.syslog.alert",
        _ => "mikrotik.syslog.event",
    };

    let host = if event.zabbix_host.is_empty() {
        &event.router_name
    } else {
        &event.zabbix_host
    };

    let offset = FixedOffset::east_opt(cfg.primary_tz_offset_hours * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());
    let local_dt = event.occurred_at.with_timezone(&offset);

    let mut tags = vec![
        json!({ "tag": "source", "value": "mikrotik-syslog-hub" }),
        json!({ "tag": "kind", "value": event.kind.as_str() }),
    ];
    if let Some(ref actor) = event.actor {
        if !actor.is_empty() {
            tags.push(json!({ "tag": "actor", "value": actor }));
        }
    }
    if let Some(ref menu) = event.menu {
        if !menu.is_empty() {
            tags.push(json!({ "tag": "menu", "value": menu }));
        }
    }

    json!({
        "event_id": format!("syslog-{}", event.occurred_at.timestamp_millis()),
        "event_name": event.title,
        "severity": severity,
        "nseverity": nseverity,
        "status": "PROBLEM",
        "host": host,
        "host_ip": event.router_ip,
        "trigger": event.title,
        "item": item,
        "value": "1",
        "date": local_dt.format("%Y-%m-%d").to_string(),
        "time": local_dt.format("%H:%M:%S").to_string(),
        "tags": tags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use std::collections::BTreeMap;

    fn sample_event(kind: EventKind, severity: &str) -> ParsedEvent {
        ParsedEvent {
            router_ip: "192.0.2.10".into(),
            router_name: "edge-rtr-01".into(),
            zabbix_host: "EDGE-RTR-01".into(),
            kind,
            severity: severity.into(),
            topic: "system,error,critical".into(),
            actor: Some("admin".into()),
            actor_ip: Some("198.51.100.5".into()),
            actor_proto: Some("winbox".into()),
            title: "Router rebooted unexpectedly".into(),
            command_head: None,
            menu: Some("/system".into()),
            action: None,
            impact: None,
            affects: None,
            changed: BTreeMap::new(),
            params: BTreeMap::new(),
            raw_body: "router was rebooted without proper shutdown".into(),
            whatsapp_message: None,
            occurred_at: chrono::Utc.with_ymd_and_hms(2026, 12, 20, 10, 15, 30).unwrap(),
        }
    }

    #[test]
    fn gateway_kind_filtering_matches_csv_trimmed() {
        assert!(gateway_accepts_kind("critical, login_fail", &EventKind::Critical));
        assert!(gateway_accepts_kind("critical, login_fail", &EventKind::LoginFail));
        assert!(!gateway_accepts_kind("critical, login_fail", &EventKind::Change));
        assert!(!gateway_accepts_kind("", &EventKind::Critical));
        assert!(gateway_accepts_kind("CRITICAL", &EventKind::Critical));
    }

    #[test]
    fn gateway_payload_maps_severity_item_host_and_tags() {
        let cfg = DynamicConfig::default();

        let crit = sample_event(EventKind::Critical, "critical");
        let payload = build_gateway_payload(&crit, &cfg);
        assert_eq!(payload["severity"], "High");
        assert_eq!(payload["nseverity"], 4);
        assert_eq!(payload["status"], "PROBLEM");
        assert_eq!(payload["host"], "EDGE-RTR-01");
        assert_eq!(payload["host_ip"], "192.0.2.10");
        assert_eq!(payload["item"], "mikrotik.syslog.alert");
        assert_eq!(payload["value"], "1");
        assert_eq!(payload["date"], "2026-12-20");
        assert_eq!(payload["time"], "17:15:30"); // UTC+7 default
        assert!(payload["event_id"].as_str().unwrap().starts_with("syslog-"));
        let tags = payload["tags"].as_array().unwrap();
        assert_eq!(tags.len(), 4);
        assert_eq!(tags[0]["tag"], "source");
        assert_eq!(tags[1]["tag"], "kind");
        assert_eq!(tags[1]["value"], "critical");
        assert_eq!(tags[2]["tag"], "actor");
        assert_eq!(tags[3]["tag"], "menu");

        let login_fail = sample_event(EventKind::LoginFail, "warning");
        let lf_payload = build_gateway_payload(&login_fail, &cfg);
        assert_eq!(lf_payload["severity"], "Warning");
        assert_eq!(lf_payload["nseverity"], 2);
        assert_eq!(lf_payload["item"], "mikrotik.syslog.alert");

        let mut change = sample_event(EventKind::Change, "info");
        change.zabbix_host = String::new();
        change.actor = None;
        change.menu = None;
        let ch_payload = build_gateway_payload(&change, &cfg);
        assert_eq!(ch_payload["severity"], "Information");
        assert_eq!(ch_payload["nseverity"], 1);
        assert_eq!(ch_payload["item"], "mikrotik.syslog.event");
        assert_eq!(ch_payload["host"], "edge-rtr-01");
        assert_eq!(ch_payload["tags"].as_array().unwrap().len(), 2);
    }
}
