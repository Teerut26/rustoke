//! The browser services the page needs: storage, timers and HTTP.

use js_sys::{Function, Math, Promise, Reflect};
use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Request, RequestInit, Response, Storage, Window};

pub fn window() -> Window {
    web_sys::window().expect("runs in a browser window")
}

/// `None` in private modes that forbid storage.
fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

pub fn load(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

pub fn save(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

/// `crypto.randomUUID` only exists on secure origins, and the LAN address is
/// plain HTTP.
pub fn new_client_id() -> String {
    let uuid = Reflect::get(&window(), &"crypto".into())
        .ok()
        .and_then(|crypto| {
            let make = Reflect::get(&crypto, &"randomUUID".into()).ok()?;
            make.dyn_ref::<Function>()?.call0(&crypto).ok()?.as_string()
        });
    uuid.unwrap_or_else(|| {
        format!(
            "c-{:x}-{:x}",
            js_sys::Date::now() as u64,
            (Math::random() * 1e15) as u64
        )
    })
}

/// `text` as a value in the query of an address.
pub fn encode(text: &str) -> String {
    js_sys::encode_uri_component(text).into()
}

pub fn after(ms: i32, run: impl FnOnce() + 'static) {
    let callback = Closure::once_into_js(run);
    let _ = window()
        .set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), ms);
}

pub fn every(ms: i32, run: impl FnMut() + 'static) {
    let callback = Closure::<dyn FnMut()>::new(run).into_js_value();
    let _ = window()
        .set_interval_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), ms);
}

pub fn confirm(message: &str) -> bool {
    window().confirm_with_message(message).unwrap_or(false)
}

pub fn is_visible() -> bool {
    window()
        .document()
        .is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Visible)
}

const NETWORK_ERROR: &str = "เชื่อมต่อเครื่องหลักไม่ได้";

async fn send<T: DeserializeOwned>(
    path: &str,
    options: &RequestInit,
    json: bool,
) -> Result<T, String> {
    let network = |_: JsValue| NETWORK_ERROR.to_string();
    let request =
        Request::new_with_str_and_init(&format!("/api{path}"), options).map_err(network)?;
    if json {
        request
            .headers()
            .set("Content-Type", "application/json")
            .map_err(network)?;
    }
    let response: Response = JsFuture::from(window().fetch_with_request(&request))
        .await
        .map_err(network)?
        .unchecked_into();
    let text: Promise = response.text().map_err(network)?;
    let text = JsFuture::from(text)
        .await
        .map_err(network)?
        .as_string()
        .unwrap_or_default();
    if !response.ok() {
        let message = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v.get("error")?.as_str().map(str::to_string));
        return Err(message.unwrap_or_else(|| format!("เกิดข้อผิดพลาด ({})", response.status())));
    }
    serde_json::from_str(&text).map_err(|_| "เครื่องหลักตอบกลับผิดรูปแบบ".to_string())
}

pub async fn get<T: DeserializeOwned>(path: &str, timeout_ms: i32) -> Result<T, String> {
    let options = RequestInit::new();
    let abort = AbortController::new().map_err(|_| NETWORK_ERROR.to_string())?;
    options.set_signal(Some(&abort.signal()));
    after(timeout_ms, move || abort.abort());
    send(path, &options, false).await
}

pub async fn post<T: DeserializeOwned>(path: &str, body: &serde_json::Value) -> Result<T, String> {
    let options = RequestInit::new();
    options.set_method("POST");
    options.set_body(&JsValue::from_str(&body.to_string()));
    send(path, &options, true).await
}
