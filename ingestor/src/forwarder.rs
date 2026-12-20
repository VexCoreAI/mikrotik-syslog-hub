use crate::config::{AppEnv, DynamicConfig};
use crate::parser::{EventKind, ParsedEvent};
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
}
