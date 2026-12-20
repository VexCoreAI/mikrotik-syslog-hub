use laravel::config::Section;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::config::services::Ingestor;
use crate::models::{IngestorConfig, Router, Setting, SyslogEvent};

#[laravel::input]
#[validate(anyone)]
pub struct StoreSyslogEvent {
    #[validate(required, max_length(64))]
    pub router_ip: String,
    #[validate(required, max_length(120))]
    pub router_name: String,
    #[validate(required, max_length(32))]
    pub kind: String,
    #[validate(required, max_length(24))]
    pub severity: String,
    #[validate(required, max_length(64))]
    pub topic: String,
    #[validate(max_length(120))]
    pub actor: Option<String>,
    #[validate(max_length(64))]
    pub actor_ip: Option<String>,
    #[validate(max_length(32))]
    pub actor_proto: Option<String>,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub command_head: Option<String>,
    #[validate(max_length(120))]
    pub menu: Option<String>,
    #[validate(max_length(32))]
    pub action: Option<String>,
    pub impact: Option<String>,
    pub affects: Option<String>,
    pub changed: Option<serde_json::Value>,
    pub params: Option<serde_json::Value>,
    #[validate(required)]
    pub raw_body: String,
    pub whatsapp_message: Option<String>,
    pub occurred_at: Timestamp,
}

fn authorize_ingestor(request: &Request, ingestor: &Ingestor) -> laravel::Result<()> {
    let expected = ingestor.token.as_deref().unwrap_or("");
    let provided = request.header("x-ingest-token").unwrap_or("");
    if expected.is_empty() || !constant_time_eq(expected.as_bytes(), provided.as_bytes()) {
        return Err(laravel::abort(401));
    }
    Ok(())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub async fn config(
    ingestor: Section<Ingestor>,
    request: Request,
) -> laravel::Result<Json<IngestorConfig>> {
    authorize_ingestor(&request, &ingestor)?;

    Ok(Json(Setting::as_ingestor_config().await?))
}

pub async fn store_event(
    ingestor: Section<Ingestor>,
    request: Request,
) -> laravel::Result<(StatusCode, Json<serde_json::Value>)> {
    authorize_ingestor(&request, &ingestor)?;
    let input: StoreSyslogEvent = request.parse()?;

    let existing = Router::query()
        .filter(Router::ip_address.eq(&input.router_ip))
        .first()
        .await?;

    if existing.is_none() {
        create!(Router {
            ip_address: input.router_ip.clone(),
            name: input.router_name.clone(),
            zabbix_host: None::<String>,
            is_active: true,
            notes: None::<String>,
        })
        .await?;
    }

    let event = create!(SyslogEvent {
        router_ip: input.router_ip,
        router_name: input.router_name,
        kind: input.kind,
        severity: input.severity,
        topic: input.topic,
        actor: input.actor,
        actor_ip: input.actor_ip,
        actor_proto: input.actor_proto,
        title: input.title,
        command_head: input.command_head,
        menu: input.menu,
        action: input.action,
        impact: input.impact,
        affects: input.affects,
        changed_json: Some(input.changed.unwrap_or_else(|| json!({}))),
        params_json: Some(input.params.unwrap_or_else(|| json!({}))),
        raw_body: input.raw_body,
        whatsapp_message: input.whatsapp_message,
        occurred_at: input.occurred_at,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": event.id }))))
}
