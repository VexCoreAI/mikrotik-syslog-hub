use laravel::prelude::*;

use crate::http::handlers::{dashboard, routers, settings, waha_tests};

pub fn routes(route: &mut Router) {
    route.get("/", dashboard::index);
    route.get("/feed", dashboard::feed);

    route.get("/routers", routers::index);
    route.post("/routers", routers::store);
    route.put("/routers/{router}", routers::update);
    route.delete("/routers/{router}", routers::destroy);

    route.get("/settings", settings::index);
    route.post("/settings", settings::update);
    route.post("/settings/test-waha", waha_tests::store);
    route.post("/settings/test-gateway", settings::test_gateway);

    route.fallback(async || laravel::abort(404));
}
