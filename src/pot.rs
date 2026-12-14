//! Desktop PO-Token coordinator bridging `cobham_core::po_token` with optional
//! local `bgutil-ytdlp-pot-provider` servers (`COBHAM_POT_PROVIDER_URL`), env
//! overrides (`COBHAM_PO_TOKEN`), and native `wry` WebView minting.

use std::time::Duration;

use cobham_core::po_token::{
    self, DEFAULT_PO_TOKEN_TTL_SECS, PoTokenEntry, PoTokenSource, PoTokenStatus,
    normalize_pot_provider_url, parse_bgutil_response,
};
use serde_json::{Value, json};

/// Embedded shared HTML/JS WebView PO-Token bridge (identical contract on Desktop, iOS, Android).
#[allow(dead_code)]
pub const POT_BRIDGE_HTML: &str = include_str!("../assets/pot/pot-bridge.html");

/// Returns the active PO-Token if already cached in `cobham_core::po_token`, or attempts
/// a fast async hydration from `COBHAM_POT_PROVIDER_URL` when configured.
pub async fn active_or_hydrate(
    http: &reqwest::Client,
    visitor_data: Option<&str>,
) -> Option<PoTokenEntry> {
    if let Some(entry) = po_token::global_store().get() {
        return Some(entry);
    }
    let raw_url = std::env::var("COBHAM_POT_PROVIDER_URL").ok()?;
    let endpoint = normalize_pot_provider_url(&raw_url).ok()?;
    let mut body = json!({});
    if let Some(vd) = visitor_data.map(str::trim).filter(|s| !s.is_empty()) {
        body["content_binding"] = Value::String(vd.to_owned());
    }
    let resp = http
        .post(&endpoint)
        .timeout(Duration::from_secs(4))
        .json(&body)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let payload: Value = resp.json().await.ok()?;
    let (token, vd) = parse_bgutil_response(&payload).ok()?;
    match po_token::global_store().set(
        &token,
        &vd,
        DEFAULT_PO_TOKEN_TTL_SECS,
        PoTokenSource::LocalProvider,
    ) {
        Ok(entry) => {
            log::info!("hydrated session PO-Token from local provider");
            Some(entry)
        }
        Err(e) => {
            log::warn!("local PO-Token provider returned invalid token: {e}");
            None
        }
    }
}

/// Stores a PO-Token minted by Desktop `wry` WebView into the shared core cache.
#[allow(dead_code)]
pub fn ingest_webview_token(
    po_token: &str,
    visitor_data: &str,
    ttl_secs: u64,
) -> Result<PoTokenStatus, String> {
    po_token::global_store().set(po_token, visitor_data, ttl_secs, PoTokenSource::WebView)?;
    Ok(po_token::global_store().status())
}

/// Returns whether a valid PO-Token is currently active in the shared core cache.
pub fn has_active_token() -> bool {
    po_token::global_store().get().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_pot_bridge_supports_desktop_ios_and_android_channels() {
        assert!(POT_BRIDGE_HTML.contains("window.ipc.postMessage"));
        assert!(POT_BRIDGE_HTML.contains("window.webkit.messageHandlers.cobhamPot"));
        assert!(POT_BRIDGE_HTML.contains("window.CobhamPot.onToken"));
        assert!(POT_BRIDGE_HTML.contains("cobhamMintPoToken"));
    }

    #[test]
    fn desktop_ingest_updates_shared_core_po_token_store() {
        po_token::global_store().clear();
        assert!(!has_active_token());
        let st = ingest_webview_token("MnS-desktop_test_pot", "Cgt2aXNpdG9y", 600).unwrap();
        assert!(st.active);
        assert!(has_active_token());
        po_token::global_store().clear();
    }
}
