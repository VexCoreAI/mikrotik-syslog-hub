use crate::config::DynamicConfig;
use crate::state::{ObjectStore, SessionStore};
use chrono::{DateTime, FixedOffset, Utc};
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Critical,
    Change,
    LoginFail,
    LoginOk,
    Logout,
    Syslog,
}

impl EventKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::Change => "change",
            Self::LoginFail => "login_fail",
            Self::LoginOk => "login_ok",
            Self::Logout => "logout",
            Self::Syslog => "syslog",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ParsedEvent {
    pub router_ip: String,
    pub router_name: String,
    pub zabbix_host: String,
    pub kind: EventKind,
    pub severity: String,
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
    pub changed: BTreeMap<String, (String, String)>,
    pub params: BTreeMap<String, String>,
    pub raw_body: String,
    pub whatsapp_message: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

struct Regexes {
    syslog_prefix: Regex,
    login_ok: Regex,
    logout: Regex,
    login_fail: Regex,
    change: Regex,
    critical: Regex,
    cmd_head: Regex,
    param: Regex,
    actor_detail: Regex,
}

fn rx() -> &'static Regexes {
    static RX: OnceLock<Regexes> = OnceLock::new();
    RX.get_or_init(|| Regexes {
        syslog_prefix: Regex::new(
            r"^(?:<\d+>)?(?:[A-Z][a-z]{2}\s+\d+\s+\d{2}:\d{2}:\d{2}|\d{4}-\d{2}-\d{2}T\S+)\s+(?P<source>\S+)\s+(?P<topic>[a-z0-9,._-]+)\s+(?P<body>.+)$",
        )
        .unwrap(),
        login_ok: Regex::new(
            r"(?i)user\s+(?P<user>\S+)\s+logged in from\s+(?P<ip>\S+)\s+via\s+(?P<proto>\S+)",
        )
        .unwrap(),
        logout: Regex::new(
            r"(?i)user\s+(?P<user>\S+)\s+logged out from\s+(?P<ip>\S+)\s+via\s+(?P<proto>\S+)",
        )
        .unwrap(),
        login_fail: Regex::new(
            r"(?i)login failure for user\s+(?P<user>\S+)\s+from\s+(?P<ip>\S+)\s+via\s+(?P<proto>\S+)",
        )
        .unwrap(),
        change: Regex::new(
            r"(?i)(?:changed|added|removed|created|modified|moved|set|enabled|disabled)\s+by\s+(?P<actor>\S+)|(?P<upgrade>upgraded)",
        )
        .unwrap(),
        critical: Regex::new(
            r"(?i)(?:system|router)\s+(?:was\s+)?rebooted|kernel\s+failure|out\s+of\s+memory|watchdog\s+reboot",
        )
        .unwrap(),
        cmd_head: Regex::new(
            r"\((?:(?P<added_id>\*\w+)\s*=\s*)?(?P<menu>/[a-z0-9-]+(?:\s+[a-z0-9-]+)*?)\s+(?P<action>add|set|remove|enable|disable|move)(?:\s+(?P<ids>\*\w+(?:,\*\w+)*))?(?P<rest>.*)\)$",
        )
        .unwrap(),
        param: Regex::new(
            r#"(?P<name>[a-zA-Z0-9_.-]+)=(?P<value>"(?:[^"\\]|\\.)*"|"(?:[^"\\]|\\.)*$|\S+)"#,
        )
        .unwrap(),
        actor_detail: Regex::new(
            r"^(?P<proto>[^:/]+)(?:[^:]*):(?P<user>[^@]+)@(?P<ip>[^/]+)",
        )
        .unwrap(),
    })
}

const SECRET_KEYS: &[&str] = &[
    "password",
    "secret",
    "private-key",
    "preshared-key",
    "token",
    "api-key",
    "passphrase",
    "community",
    "source",
    "on-event",
    "script",
];

const IMPACT_BY_MENU: &[(&str, &str)] = &[
    ("wireguard peers", "VPN tunnel/client of this peer may connect, drop or change reachable networks"),
    ("wireguard", "All VPN peers on this interface may be affected"),
    ("firewall", "Traffic filtering/NAT changes immediately; access may be blocked or opened"),
    ("/ip route", "Routing changes; sites or networks may become unreachable"),
    ("/routing", "BGP/routing changes; upstream and public IP reachability may be affected"),
    ("/ip address", "IP reachability of that interface changes"),
    ("/ip service", "Management access to the router changes"),
    ("/user", "Who can access the router changes"),
    ("/queue", "Bandwidth limits change"),
    ("/ip dns", "Name resolution for clients may change"),
    ("/ip dhcp", "Client IP assignment may change"),
    ("/system scheduler", "Automated jobs on the router change"),
    ("/system script", "Automated jobs on the router change"),
    ("/interface", "Link on this interface may go up or down"),
];

const AFFECTS_FIELDS: &[(&str, &[&str])] = &[
    ("wireguard peers", &["name", "comment", "interface", "allowed-address"]),
    ("wireguard", &["name", "listen-port", "comment"]),
    ("firewall", &["chain", "action", "src-address", "dst-address", "in-interface", "out-interface", "dst-port", "comment"]),
    ("/ip route", &["dst-address", "gateway", "routing-table", "comment"]),
    ("/routing", &["name", "remote.address", "local.address", "dst-address", "comment"]),
    ("/ip address", &["address", "interface", "comment"]),
    ("/ip service", &["name", "port", "address"]),
    ("/user", &["name", "group", "address", "comment"]),
    ("/queue", &["name", "target", "max-limit", "comment"]),
    ("/ip dns", &["servers"]),
    ("/ip dhcp", &["name", "interface", "address-pool", "comment"]),
    ("/system scheduler", &["name", "comment"]),
    ("/system script", &["name", "comment"]),
    ("/interface", &["name", "interface", "comment"]),
];

const DEFAULT_AFFECTS_FIELDS: &[&str] = &["name", "comment", "interface", "address", "dst-address", "target"];

fn clean_val(v: &str) -> String {
    v.trim_matches('"').to_string()
}

fn is_secret_key(menu: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    if SECRET_KEYS.iter().any(|k| lower.contains(k)) {
        return true;
    }
    menu.to_lowercase().contains("snmp community") && lower == "name"
}

fn param_order(name: &str) -> usize {
    match name {
        "name" => 0,
        "comment" => 1,
        "interface" => 2,
        "allowed-address" => 3,
        "public-key" => 99,
        _ => 50,
    }
}

pub fn describe_impact(menu: &str, action: &str) -> &'static str {
    let lower = menu.to_lowercase();
    for &(key, text) in IMPACT_BY_MENU {
        if lower.contains(key) {
            return match (key, action) {
                ("wireguard peers", "remove") | ("wireguard peers", "disable") => {
                    "VPN tunnel/client of this peer disconnects"
                }
                ("wireguard peers", "add") => "A new VPN peer can connect",
                _ => text,
            };
        }
    }
    "Not assessed, confirm with the person who made the change"
}

pub fn describe_affects(menu: &str, effective: &BTreeMap<String, String>) -> String {
    let lower = menu.to_lowercase();
    let fields = AFFECTS_FIELDS
        .iter()
        .find(|(k, _)| lower.contains(k))
        .map(|(_, f)| *f)
        .unwrap_or(DEFAULT_AFFECTS_FIELDS);

    let name = effective
        .get("name")
        .filter(|_| fields.contains(&"name"))
        .map(|v| clean_val(v))
        .filter(|v| !v.is_empty() && v != "***");
    let comment = effective
        .get("comment")
        .filter(|_| fields.contains(&"comment"))
        .map(|v| clean_val(v))
        .filter(|v| !v.is_empty() && v != "***");

    let mut parts = Vec::new();
    match (name, comment) {
        (Some(n), Some(c)) => parts.push(format!("{n} ({c})")),
        (Some(n), None) => parts.push(n),
        (None, Some(c)) => parts.push(c),
        (None, None) => {}
    }
    for &field in fields {
        if field == "name" || field == "comment" {
            continue;
        }
        if let Some(v) = effective.get(field) {
            let cv = clean_val(v);
            if !cv.is_empty() && cv != "***" {
                parts.push(format!("{field}={cv}"));
            }
        }
    }
    parts.join(" · ")
}

struct ParsedCmd {
    head: String,
    menu: String,
    action: String,
    ids: Vec<String>,
    params: Vec<(String, String)>,
}

fn parse_command(body: &str) -> Option<ParsedCmd> {
    let caps = rx().cmd_head.captures(body)?;
    let menu = caps.name("menu")?.as_str().to_string();
    let action = caps.name("action")?.as_str().to_string();
    let mut ids: Vec<String> = caps
        .name("ids")
        .map(|m| m.as_str().split(',').map(|s| s.to_string()).collect())
        .unwrap_or_default();
    if ids.is_empty() {
        if let Some(added_id) = caps.name("added_id") {
            ids.push(added_id.as_str().to_string());
        }
    }
    let rest = caps.name("rest").map(|m| m.as_str()).unwrap_or("");
    let head = if ids.is_empty() {
        format!("{menu} {action}")
    } else {
        format!("{menu} {action} {}", ids.join(","))
    };

    let mut params = Vec::new();
    for p in rx().param.captures_iter(rest) {
        let name = p.name("name").unwrap().as_str().to_string();
        let mut value = p.name("value").unwrap().as_str().to_string();
        if is_secret_key(&menu, &name) {
            value = "***".to_string();
        } else if value.len() > 160 {
            value.truncate(157);
            value.push_str("...");
        }
        params.push((name, value));
    }

    Some(ParsedCmd {
        head,
        menu,
        action,
        ids,
        params,
    })
}

fn param_rows(params: &[(String, String)]) -> Vec<String> {
    let mut ordered: Vec<&(String, String)> = params.iter().collect();
    ordered.sort_by_key(|(k, _)| param_order(k));

    let mut rows = Vec::new();
    let mut empty = Vec::new();
    for (name, val) in ordered {
        let cv = clean_val(val);
        if cv.is_empty() {
            empty.push(name.as_str());
        } else {
            rows.push(format!("• {name}: {cv}"));
        }
    }
    if !empty.is_empty() {
        rows.push(format!("• empty: {}", empty.join(", ")));
    }
    rows
}

fn change_title(body: &str) -> String {
    let prefix = body.split(" by ").next().unwrap_or(body).trim();
    if prefix.is_empty() {
        "Config changed".into()
    } else {
        let mut c = prefix.chars();
        match c.next() {
            None => "Config changed".into(),
            Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        }
    }
}

fn format_timestamp(now: DateTime<Utc>, cfg: &DynamicConfig) -> String {
    let p_offset = FixedOffset::east_opt(cfg.primary_tz_offset_hours * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(7 * 3600).unwrap());
    let p_dt = now.with_timezone(&p_offset);
    let p_str = format!("{} {}", p_dt.format("%d %b %H:%M"), cfg.primary_tz_label);

    if let (Some(sec_label), Some(sec_off)) = (&cfg.secondary_tz_label, cfg.secondary_tz_offset_hours) {
        if let Some(s_offset) = FixedOffset::east_opt(sec_off * 3600) {
            let s_dt = now.with_timezone(&s_offset);
            let s_fmt = if s_dt.date_naive() == p_dt.date_naive() {
                format!("{} {}", s_dt.format("%H:%M"), sec_label)
            } else {
                format!("{} {}", s_dt.format("%d %b %H:%M"), sec_label)
            };
            return format!("{p_str} / {s_fmt}");
        }
    }
    p_str
}

pub fn parse_syslog_line(
    raw: &str,
    fallback_source: &str,
    now: DateTime<Utc>,
    cfg: &DynamicConfig,
    sessions: &mut SessionStore,
    objects: &mut ObjectStore,
) -> Option<ParsedEvent> {
    let line = raw.trim();
    if line.is_empty() {
        return None;
    }

    let (source, topic, body) = if let Some(caps) = rx().syslog_prefix.captures(line) {
        (
            caps.name("source").unwrap().as_str().to_string(),
            caps.name("topic").unwrap().as_str().to_string(),
            caps.name("body").unwrap().as_str().to_string(),
        )
    } else {
        (
            fallback_source.to_string(),
            "system,info".to_string(),
            line.to_string(),
        )
    };

    let router_cfg = cfg.routers.get(&source);
    let router_name = router_cfg
        .map(|r| r.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| source.clone());
    let zabbix_host = router_cfg
        .map(|r| r.zabbix_host.clone())
        .filter(|z| !z.is_empty())
        .unwrap_or_else(|| router_name.clone());

    let host_line = if source != router_name {
        format!("*{router_name}* · {source}")
    } else {
        format!("*{router_name}*")
    };
    let ts_line = format_timestamp(now, cfg);

    // 1. Critical / Reboot
    if rx().critical.is_match(&body) {
        objects.forget_router(&router_name);
        let msg = format!("🔴 *CRITICAL*\n{host_line}\n\n{body}\n\n{ts_line}");
        return Some(ParsedEvent {
            router_ip: source,
            router_name,
            zabbix_host,
            kind: EventKind::Critical,
            severity: "critical".into(),
            topic,
            actor: None,
            actor_ip: None,
            actor_proto: None,
            title: body.clone(),
            command_head: None,
            menu: None,
            action: None,
            impact: Some("Router rebooted or critical system failure; stored entry IDs reset".into()),
            affects: None,
            changed: BTreeMap::new(),
            params: BTreeMap::new(),
            raw_body: body,
            whatsapp_message: Some(msg),
            occurred_at: now,
        });
    }

    // 2. Login OK
    if let Some(caps) = rx().login_ok.captures(&body) {
        let user = caps.name("user").unwrap().as_str().to_string();
        let ip = caps.name("ip").unwrap().as_str().to_string();
        let proto = caps.name("proto").unwrap().as_str().to_string();
        sessions.record_login(&router_name, &user, &ip, &proto, now.timestamp());
        return Some(ParsedEvent {
            router_ip: source,
            router_name,
            zabbix_host,
            kind: EventKind::LoginOk,
            severity: "info".into(),
            topic,
            actor: Some(user.clone()),
            actor_ip: Some(ip),
            actor_proto: Some(proto),
            title: format!("User {user} logged in"),
            command_head: None,
            menu: None,
            action: None,
            impact: None,
            affects: None,
            changed: BTreeMap::new(),
            params: BTreeMap::new(),
            raw_body: body,
            whatsapp_message: None,
            occurred_at: now,
        });
    }

    // 3. Logout
    if let Some(caps) = rx().logout.captures(&body) {
        let user = caps.name("user").unwrap().as_str().to_string();
        let ip = caps.name("ip").unwrap().as_str().to_string();
        let proto = caps.name("proto").unwrap().as_str().to_string();
        return Some(ParsedEvent {
            router_ip: source,
            router_name,
            zabbix_host,
            kind: EventKind::Logout,
            severity: "info".into(),
            topic,
            actor: Some(user.clone()),
            actor_ip: Some(ip),
            actor_proto: Some(proto),
            title: format!("User {user} logged out"),
            command_head: None,
            menu: None,
            action: None,
            impact: None,
            affects: None,
            changed: BTreeMap::new(),
            params: BTreeMap::new(),
            raw_body: body,
            whatsapp_message: None,
            occurred_at: now,
        });
    }

    // 4. Login Fail
    if let Some(caps) = rx().login_fail.captures(&body) {
        let user = caps.name("user").unwrap().as_str().to_string();
        let ip = caps.name("ip").unwrap().as_str().to_string();
        let proto = caps.name("proto").unwrap().as_str().to_string();
        let msg = format!(
            "⚠️ *LOGIN FAIL*\n{host_line}\n\nUser: `{user}`\nFrom: `{ip}` via `{proto}`\n\n{ts_line}"
        );
        return Some(ParsedEvent {
            router_ip: source,
            router_name,
            zabbix_host,
            kind: EventKind::LoginFail,
            severity: "warning".into(),
            topic,
            actor: Some(user.clone()),
            actor_ip: Some(ip),
            actor_proto: Some(proto),
            title: format!("Login failure for {user}"),
            command_head: None,
            menu: None,
            action: None,
            impact: None,
            affects: None,
            changed: BTreeMap::new(),
            params: BTreeMap::new(),
            raw_body: body,
            whatsapp_message: Some(msg),
            occurred_at: now,
        });
    }

    // 5. Config Change
    if let Some(caps) = rx().change.captures(&body) {
        let raw_actor = caps
            .name("actor")
            .map(|m| m.as_str())
            .unwrap_or("system");

        let (actor, actor_ip, actor_proto, by_line) =
            if let Some(ac) = rx().actor_detail.captures(raw_actor) {
                let p = ac.name("proto").unwrap().as_str().to_string();
                let u = ac.name("user").unwrap().as_str().to_string();
                let i = ac.name("ip").unwrap().as_str().to_string();
                (
                    Some(u.clone()),
                    Some(i.clone()),
                    Some(p.clone()),
                    format!("{u} · {p} · {i}"),
                )
            } else if let Some(sess) = sessions.lookup(&router_name, raw_actor) {
                (
                    Some(raw_actor.to_string()),
                    Some(sess.ip.clone()),
                    Some(sess.proto.clone()),
                    format!("{raw_actor} · {} · {}", sess.proto, sess.ip),
                )
            } else {
                (
                    Some(raw_actor.to_string()),
                    None,
                    None,
                    raw_actor.to_string(),
                )
            };

        let title = change_title(&body);
        if let Some(cmd) = parse_command(&body) {
            let mut impact = describe_impact(&cmd.menu, &cmd.action).to_string();
            let mut sections: Vec<Vec<String>> = Vec::new();
            let mut label_only: Vec<bool> = Vec::new();
            let mut affects_list: Vec<String> = Vec::new();
            let mut changed_map: BTreeMap<String, (String, String)> = BTreeMap::new();
            let param_map: BTreeMap<String, String> = cmd.params.iter().cloned().collect();

            for item_id in &cmd.ids {
                let known = objects.get(&router_name, &cmd.menu, item_id);
                let eff = if cmd.action == "remove" {
                    known.clone()
                } else {
                    let mut m = known.clone();
                    for (k, v) in &param_map {
                        m.insert(k.clone(), v.clone());
                    }
                    m
                };
                let scope = describe_affects(&cmd.menu, &eff);
                if !scope.is_empty() && !affects_list.contains(&scope) {
                    affects_list.push(scope);
                }

                if cmd.action == "remove" {
                    if !known.is_empty() {
                        let pairs: Vec<(String, String)> =
                            known.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                        let mut sec = vec!["*Removed entry* (last recorded)".to_string()];
                        sec.extend(param_rows(&pairs));
                        sections.push(sec);
                    } else {
                        sections.push(vec![format!("Entry {item_id}: name not recorded")]);
                    }
                    objects.drop_entry(&router_name, &cmd.menu, item_id);
                    continue;
                }

                if cmd.action == "set" && !known.is_empty() {
                    let mut before = known.clone();
                    if before.contains_key("name") && !before.contains_key("comment") {
                        before.insert("comment".into(), String::new());
                    }
                    let mut changed_lines = Vec::new();
                    for (k, new_v) in &cmd.params {
                        if let Some(old_v) = before.get(k) {
                            if old_v != new_v {
                                let o_disp = clean_val(old_v);
                                let n_disp = clean_val(new_v);
                                changed_map.insert(
                                    k.clone(),
                                    (
                                        if o_disp.is_empty() { "(empty)".into() } else { o_disp.clone() },
                                        if n_disp.is_empty() { "(empty)".into() } else { n_disp.clone() },
                                    ),
                                );
                                changed_lines.push(format!(
                                    "• {k}: {} → {}",
                                    if o_disp.is_empty() { "(empty)" } else { &o_disp },
                                    if n_disp.is_empty() { "(empty)" } else { &n_disp }
                                ));
                            }
                        }
                    }
                    if !changed_lines.is_empty() {
                        let mut sec = vec!["*Changed*".to_string()];
                        sec.extend(changed_lines);
                        sections.push(sec);
                    }
                    label_only.push(cmd.params.iter().all(|(k, v)| {
                        k == "name"
                            || k == "comment"
                            || (v != "***" && known.get(k).map(|kv| kv == v).unwrap_or(false))
                    }));
                }

                if cmd.action != "add" {
                    let shown: HashMap<&str, bool> =
                        cmd.params.iter().map(|(k, _)| (k.as_str(), true)).collect();
                    let mut id_pairs = Vec::new();
                    for key in ["name", "comment"] {
                        if let Some(val) = known.get(key) {
                            if !shown.contains_key(key) {
                                id_pairs.push((key.to_string(), val.clone()));
                            }
                        }
                    }
                    if !id_pairs.is_empty() {
                        let mut sec = vec!["*Entry* (recorded)".to_string()];
                        sec.extend(param_rows(&id_pairs));
                        sections.push(sec);
                    } else if known.is_empty()
                        && !shown.contains_key("name")
                        && !shown.contains_key("comment")
                    {
                        sections.push(vec![format!("Entry {item_id}: name not recorded")]);
                    }
                }

                if !cmd.params.is_empty() {
                    objects.update(&router_name, &cmd.menu, item_id, &cmd.params);
                }
            }

            if !label_only.is_empty()
                && label_only.len() == cmd.ids.len()
                && label_only.iter().all(|&b| b)
            {
                impact = "Name/comment only, no traffic impact".into();
            }

            if !cmd.params.is_empty() {
                let heading = if cmd.action == "add" {
                    "*New entry*"
                } else {
                    "*Settings*"
                };
                let mut sec = vec![heading.to_string()];
                sec.extend(param_rows(&cmd.params));
                sections.push(sec);
            }

            let affects = if affects_list.is_empty() {
                None
            } else {
                Some(affects_list.join("; "))
            };

            let mut lines = vec![
                "🛠️ *CONFIG CHANGE*".to_string(),
                host_line,
                String::new(),
                format!("*{title}*"),
                format!("By {by_line}"),
                String::new(),
                format!("*Impact:* {impact}"),
            ];
            if let Some(ref aff) = affects {
                lines.push(format!("*Affects:* {aff}"));
            }
            for sec in sections {
                lines.push(String::new());
                lines.extend(sec);
            }
            lines.push(String::new());
            lines.push(format!("```{}```", cmd.head));
            lines.push(String::new());
            lines.push(ts_line);

            let mut clean_params = BTreeMap::new();
            for (k, v) in cmd.params {
                clean_params.insert(k, clean_val(&v));
            }

            return Some(ParsedEvent {
                router_ip: source,
                router_name,
                zabbix_host,
                kind: EventKind::Change,
                severity: "info".into(),
                topic,
                actor,
                actor_ip,
                actor_proto,
                title,
                command_head: Some(cmd.head),
                menu: Some(cmd.menu),
                action: Some(cmd.action),
                impact: Some(impact),
                affects,
                changed: changed_map,
                params: clean_params,
                raw_body: body,
                whatsapp_message: Some(lines.join("\n")),
                occurred_at: now,
            });
        }

        let msg = format!("🛠️ *CONFIG CHANGE*\n{host_line}\n\n*{title}*\nBy {by_line}\n\n{ts_line}");
        return Some(ParsedEvent {
            router_ip: source,
            router_name,
            zabbix_host,
            kind: EventKind::Change,
            severity: "info".into(),
            topic,
            actor,
            actor_ip,
            actor_proto,
            title,
            command_head: None,
            menu: None,
            action: None,
            impact: None,
            affects: None,
            changed: BTreeMap::new(),
            params: BTreeMap::new(),
            raw_body: body,
            whatsapp_message: Some(msg),
            occurred_at: now,
        });
    }

    // 6. Generic syslog event
    let msg = format!("📝 *EVENT*\n{host_line}\n\n```{body}```\n\n{ts_line}");
    Some(ParsedEvent {
        router_ip: source,
        router_name,
        zabbix_host,
        kind: EventKind::Syslog,
        severity: if topic.contains("error") {
            "error"
        } else if topic.contains("warning") {
            "warning"
        } else {
            "info"
        }
        .into(),
        topic,
        actor: None,
        actor_ip: None,
        actor_proto: None,
        title: body.chars().take(120).collect(),
        command_head: None,
        menu: None,
        action: None,
        impact: None,
        affects: None,
        changed: BTreeMap::new(),
        params: BTreeMap::new(),
        raw_body: body,
        whatsapp_message: Some(msg),
        occurred_at: now,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_secrets_and_formats_monospace() {
        let mut sessions = SessionStore::default();
        let mut objects = ObjectStore::default();
        let cfg = DynamicConfig::default();
        let line = r#"Dec 20 13:31:30 192.0.2.1 system,info wireguard peer entry changed by winbox-3.43/tcp-msg(winbox):noc@192.0.2.10/terminal (/interface wireguard peers set *13 allowed-address=10.0.0.0/30 comment="a (b)" private-key="SECRET")"#;
        let ev = parse_syslog_line(line, "192.0.2.1", Utc::now(), &cfg, &mut sessions, &mut objects).unwrap();
        let msg = ev.whatsapp_message.unwrap();
        assert!(!msg.contains("SECRET"));
        assert!(msg.contains("• private-key: ***"));
        assert!(msg.contains("```/interface wireguard peers set *13```"));
        assert!(msg.contains("*Affects:* a (b) · allowed-address=10.0.0.0/30"));
    }

    #[test]
    fn tracks_add_set_remove_with_affects_and_diff() {
        let mut sessions = SessionStore::default();
        let mut objects = ObjectStore::default();
        let cfg = DynamicConfig::default();
        let by = "winbox-3.43/tcp-msg(winbox):noc@192.0.2.10";

        let add = parse_syslog_line(
            &format!("Dec 20 13:31:12 192.0.2.1 system,info wireguard peer entry added by {by} (*18 = /interface wireguard peers add name=peer-x interface=wg0 allowed-address=10.0.0.0/30 public-key=PUBKEY)"),
            "192.0.2.1",
            Utc::now(),
            &cfg,
            &mut sessions,
            &mut objects,
        ).unwrap();
        assert!(add.whatsapp_message.unwrap().contains("*Impact:* A new VPN peer can connect"));

        let set_comment = parse_syslog_line(
            &format!(r#"Dec 20 13:31:30 192.0.2.1 system,info wireguard peer entry changed by {by} (/interface wireguard peers set *18 name=peer-x comment="TUNNEL X" interface=wg0 allowed-address=10.0.0.0/30 public-key=PUBKEY)"#),
            "192.0.2.1",
            Utc::now(),
            &cfg,
            &mut sessions,
            &mut objects,
        ).unwrap();
        let set_msg = set_comment.whatsapp_message.unwrap();
        assert!(set_msg.contains("*Impact:* Name/comment only, no traffic impact"));
        assert!(set_msg.contains("• comment: (empty) → TUNNEL X"));
        assert!(set_msg.contains("*Affects:* peer-x (TUNNEL X) · interface=wg0 · allowed-address=10.0.0.0/30"));

        let rem = parse_syslog_line(
            &format!("Dec 20 13:32:00 192.0.2.1 system,info wireguard peer entry removed by {by} (/interface wireguard peers remove *18)"),
            "192.0.2.1",
            Utc::now(),
            &cfg,
            &mut sessions,
            &mut objects,
        ).unwrap();
        let rem_msg = rem.whatsapp_message.unwrap();
        assert!(rem_msg.contains("*Impact:* VPN tunnel/client of this peer disconnects"));
        assert!(rem_msg.contains("*Removed entry* (last recorded)"));
        assert!(rem_msg.contains("*Affects:* peer-x (TUNNEL X) · interface=wg0 · allowed-address=10.0.0.0/30"));
    }
}
