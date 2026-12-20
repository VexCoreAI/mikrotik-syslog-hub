use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Router, SyslogEvent};

#[derive(Serialize)]
#[laravel::query]
pub struct DashboardFilters {
    pub q: Option<String>,
    pub router_ip: Option<String>,
    pub kind: Option<String>,
}

#[derive(Serialize)]
struct DashboardStats {
    total_24h: u64,
    changes_24h: u64,
    critical_24h: u64,
    login_fail_24h: u64,
    routers_count: u64,
}

pub async fn index(Query(filters): Query<DashboardFilters>) -> laravel::Result<Page> {
    let search = filters.q.clone().filter(|s| !s.trim().is_empty());
    let router_ip = filters.router_ip.clone().filter(|s| !s.trim().is_empty());
    let kind = filters.kind.clone().filter(|s| !s.trim().is_empty());

    let events = SyslogEvent::query()
        .filter(SyslogEvent::kind.eq_if_some(kind))
        .filter(SyslogEvent::router_ip.eq_if_some(router_ip))
        .filter(db::any_present([
            SyslogEvent::title.contains_if_some(search.clone()),
            SyslogEvent::affects.contains_if_some(search.clone()),
            SyslogEvent::actor.contains_if_some(search.clone()),
            SyslogEvent::raw_body.contains_if_some(search),
        ]))
        .order_by(SyslogEvent::occurred_at.desc())
        .order_by(SyslogEvent::id.desc())
        .paginate(30)
        .await?;

    let since = laravel::now() - 24.hours();
    let recent = SyslogEvent::query().filter(SyslogEvent::occurred_at.ge(since));

    let stats = DashboardStats {
        total_24h: recent.count().await?,
        changes_24h: recent
            .clone()
            .filter(SyslogEvent::kind.eq("change"))
            .count()
            .await?,
        critical_24h: recent
            .clone()
            .filter(SyslogEvent::kind.eq("critical"))
            .count()
            .await?,
        login_fail_24h: recent
            .filter(SyslogEvent::kind.eq("login_fail"))
            .count()
            .await?,
        routers_count: Router::query()
            .filter(Router::is_active.eq(true))
            .count()
            .await?,
    };

    let routers = Router::query().order_by(Router::name.asc()).get().await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            events,
            stats,
            routers,
            filters,
        },
    ))
}

pub async fn feed(Query(filters): Query<DashboardFilters>) -> laravel::Result<Json<serde_json::Value>> {
    let router_ip = filters.router_ip.filter(|s| !s.trim().is_empty());
    let kind = filters.kind.filter(|s| !s.trim().is_empty());

    let events = SyslogEvent::query()
        .filter(SyslogEvent::kind.eq_if_some(kind))
        .filter(SyslogEvent::router_ip.eq_if_some(router_ip))
        .order_by(SyslogEvent::occurred_at.desc())
        .order_by(SyslogEvent::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(serde_json::json!({ "events": events })))
}
