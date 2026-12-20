use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::json;

#[model]
pub struct SyslogEvent {
    pub id: i64,
    pub router_ip: String,
    pub router_name: String,
    pub kind: String,
    #[default]
    pub severity: String,
    #[default]
    pub topic: String,
    pub actor: Option<String>,
    pub actor_ip: Option<String>,
    pub actor_proto: Option<String>,
    pub title: String,
    pub command_head: Option<String>,
    pub menu: Option<String>,
    pub action: Option<String>,
    pub impact: Option<String>,
    pub affects: Option<String>,
    pub changed_json: Option<serde_json::Value>,
    pub params_json: Option<serde_json::Value>,
    pub raw_body: String,
    pub whatsapp_message: Option<String>,
    pub occurred_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(SyslogEvent)]
pub struct SyslogEventFactory;

impl SyslogEventFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SyslogEvent> {
        create!(SyslogEvent {
            router_ip: fake.ipv4(),
            router_name: "Core-RTR".to_string(),
            kind: "change".to_string(),
            severity: "info".to_string(),
            topic: "system,info".to_string(),
            actor: Some("noc".to_string()),
            actor_ip: Some("192.0.2.10".to_string()),
            actor_proto: Some("winbox".to_string()),
            title: "Wireguard peer entry changed".to_string(),
            command_head: Some("/interface wireguard peers set *13".to_string()),
            menu: Some("/interface wireguard peers".to_string()),
            action: Some("set".to_string()),
            impact: Some("VPN tunnel/client of this peer may connect, drop or change reachable networks".to_string()),
            affects: Some("peer-x · allowed-address=10.0.0.0/30".to_string()),
            changed_json: Some(json!({})),
            params_json: Some(json!({})),
            raw_body: "wireguard peer entry changed by noc".to_string(),
            whatsapp_message: Some("🛠️ *CONFIG CHANGE*".to_string()),
            occurred_at: laravel::now(),
        })
    }
}
