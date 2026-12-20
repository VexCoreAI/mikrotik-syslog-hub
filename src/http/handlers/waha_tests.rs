use laravel::http::client;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::settings;
use crate::models::Setting;

#[laravel::input]
#[validate(anyone)]
pub struct TestWahaInput {
    pub chat_id: Option<String>,
}

pub async fn store(Valid(input): Valid<TestWahaInput>) -> laravel::Result<Redirect> {
    let url = Setting::get_value("waha_url", "").await?;
    let url = url.trim_end_matches('/').to_string();

    let chat_id = match input.chat_id.filter(|s| !s.trim().is_empty()) {
        Some(id) => id,
        None => Setting::get_value("waha_group_change", "").await?,
    };

    if url.is_empty() || chat_id.is_empty() {
        inertia::flash("error", "WAHA URL and target group chat ID are required.")?;
        return Ok(redirect!(settings::index));
    }

    let api_key = Setting::get_value("waha_api_key", "").await?;
    let session = Setting::get_value("waha_session", "default").await?;

    let mut req = client::post(format!("{url}/api/sendText"))
        .timeout(6.seconds())
        .json(json!({
            "session": session,
            "chatId": chat_id,
            "text": "✅ *MikroTik Syslog Hub*\nTest notification from Web Settings.",
        }));

    if !api_key.is_empty() {
        req = req.header("X-Api-Key", api_key);
    }

    match req.await {
        Ok(resp) if resp.successful() => {
            inertia::flash("status", "Test WAHA message sent.")?;
        }
        Ok(resp) => {
            inertia::flash("error", format!("WAHA returned HTTP {}", resp.status().as_u16()))?;
        }
        Err(err) => {
            inertia::flash("error", format!("WAHA request failed: {err}"))?;
        }
    }

    Ok(redirect!(settings::index))
}
