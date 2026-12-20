use app::models::{Router, Setting, SyslogEvent};
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn dashboard_renders_with_kpis_and_events(app: Application) -> laravel::Result<()> {
    let router = Router::factory().create().await?;
    SyslogEvent::factory()
        .state(move |e, _| e.router_ip(router.ip_address.clone()).router_name(router.name.clone()))
        .create()
        .await?;

    let response = app.get("/").await;
    response.assert_ok();
    response
        .assert_inertia()
        .component("Dashboard")
        .has("events")
        .has("stats")
        .has("routers");

    Ok(())
}

#[laravel::test]
async fn routers_crud_works(app: Application) -> laravel::Result<()> {
    let create_resp = app
        .post("/routers")
        .form([
            ("ip_address", "192.0.2.50"),
            ("name", "Edge-RTR"),
            ("zabbix_host", "RTR-EDGE-50"),
            ("is_active", "1"),
        ])
        .await;
    create_resp.assert_redirect();

    let router = Router::query()
        .filter(Router::ip_address.eq("192.0.2.50"))
        .first_or_fail()
        .await?;
    assert_eq!(router.name, "Edge-RTR");

    let update_resp = app
        .put(format!("/routers/{}", router.id))
        .form([
            ("name", "Edge-RTR-Updated"),
            ("zabbix_host", "RTR-EDGE-51"),
            ("is_active", "1"),
        ])
        .await;
    update_resp.assert_redirect();

    let updated = Router::find_or_fail(router.id).await?;
    assert_eq!(updated.name, "Edge-RTR-Updated");

    let delete_resp = app.delete(format!("/routers/{}", router.id)).await;
    delete_resp.assert_redirect();
    app.assert_model_missing(&updated).await;

    Ok(())
}

#[laravel::test]
async fn settings_can_be_saved_and_waha_tested(app: Application) -> laravel::Result<()> {
    let http = client::fake();

    let save_resp = app
        .post("/settings")
        .form([
            ("waha_enabled", "1"),
            ("waha_url", "http://waha.local:3000"),
            ("waha_api_key", "secret-key"),
            ("waha_session", "default"),
            ("waha_group_change", "120363@g.us"),
            ("primary_tz_label", "WIB"),
            ("primary_tz_offset_hours", "7"),
        ])
        .await;
    save_resp.assert_redirect();
    assert_eq!(Setting::get_value("waha_url", "").await?, "http://waha.local:3000");

    let test_resp = app.post("/settings/test-waha").await;
    test_resp.assert_redirect();
    http.assert_sent(|req| req.url() == "http://waha.local:3000/api/sendText");

    Ok(())
}

#[laravel::test]
async fn internal_api_requires_token_and_ingests_events(app: Application) -> laravel::Result<()> {
    app.get("/api/internal/config").await.assert_unauthorized();

    let cfg_resp = app
        .get("/api/internal/config")
        .header("X-Ingest-Token", "test-ingest-token")
        .await;
    cfg_resp.assert_ok();

    let event_resp = app
        .post("/api/internal/events")
        .header("X-Ingest-Token", "test-ingest-token")
        .json(json!({
            "router_ip": "192.0.2.99",
            "router_name": "Branch-RTR",
            "kind": "change",
            "severity": "info",
            "topic": "system,info",
            "actor": "noc",
            "actor_ip": "192.0.2.10",
            "actor_proto": "winbox",
            "title": "Wireguard peer entry changed",
            "command_head": "/interface wireguard peers set *13",
            "menu": "/interface wireguard peers",
            "action": "set",
            "impact": "VPN tunnel/client of this peer may connect, drop or change reachable networks",
            "affects": "peer-x",
            "changed": {},
            "params": {},
            "raw_body": "wireguard peer entry changed by noc",
            "whatsapp_message": "test",
            "occurred_at": "2026-12-20T10:00:00Z"
        }))
        .await;
    event_resp.assert_created();

    app.assert_database_has(
        "routers",
        json!({ "ip_address": "192.0.2.99", "name": "Branch-RTR" }),
    )
    .await;

    Ok(())
}
