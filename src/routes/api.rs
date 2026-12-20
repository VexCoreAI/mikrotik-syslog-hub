use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::internal_api;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/internal").group(|route| {
        route.get("/config", internal_api::config);
        route.post("/events", internal_api::store_event);
    });
}
