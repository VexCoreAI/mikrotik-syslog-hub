use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Router;

#[laravel::input(fills = Router)]
#[validate(anyone)]
pub struct StoreRouter {
    #[validate(required, ip, unique(Router::ip_address))]
    pub ip_address: String,
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(max_length(120))]
    pub zabbix_host: Option<String>,
    #[validate(max_length(500))]
    pub notes: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

#[laravel::input(fills = Router)]
#[validate(anyone)]
pub struct UpdateRouter {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(max_length(120))]
    pub zabbix_host: Option<String>,
    #[validate(max_length(500))]
    pub notes: Option<String>,
    #[serde(default)]
    pub is_active: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let routers = Router::query().order_by(Router::name.asc()).get().await?;

    Ok(inertia::render("Routers", props! { routers }))
}

pub async fn store(Valid(input): Valid<StoreRouter>) -> laravel::Result<Redirect> {
    create!(Router { ..input }).await?;

    inertia::flash("status", "Router added. Ingestor syncs within 15s.")?;

    Ok(redirect!(index))
}

pub async fn update(mut router: Router, Valid(input): Valid<UpdateRouter>) -> laravel::Result<Redirect> {
    let name = input.name.clone();
    update!(router { ..input }).await?;

    inertia::flash("status", format!("Updated {name}."))?;

    Ok(redirect!(index))
}

pub async fn destroy(router: Router) -> laravel::Result<Redirect> {
    router.delete().await?;

    inertia::flash("status", "Router removed.")?;

    Ok(redirect!(index))
}
