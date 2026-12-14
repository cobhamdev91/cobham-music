//! Cross-platform YouTube PO-Token (Proof-of-Origin) cache and provider contract.
//!
//! Shared as a single source of truth by Desktop (`wry` / local `bgutil`),
//! iOS (`WKWebView`), and Android (`WebView`). Tokens are minted inside a real
//! browser DOM (via `BgUtils` BotGuard attestation) or an optional local
//! `bgutil-ytdlp-pot-provider` server, cached in memory with bounded TTL, and
//! attached to InnerTube `/player` requests and `googlevideo.com` stream URLs.

use std::sync::{LazyLock, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Default session PO-Token time-to-live (6 hours, matching typical BotGuard session life).
pub const DEFAULT_PO_TOKEN_TTL_SECS: u64 = 6 * 60 * 60;
/// Minimum accepted TTL to avoid thrashing WebView minting loops.
pub const MIN_PO_TOKEN_TTL_SECS: u64 = 60;
/// Maximum accepted TTL (24 hours) so stale tokens always rotate.
pub const MAX_PO_TOKEN_TTL_SECS: u64 = 24 * 60 * 60;
/// Upper bound on accepted token / visitorData byte length to reject malformed input.
pub const MAX_TOKEN_BYTES: usize = 2048;

/// Origin of the active PO-Token for diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PoTokenSource {
    WebView,
    EnvOverride,
    LocalProvider,
}

/// Cached Proof-of-Origin token and its paired `visitorData`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoTokenEntry {
    pub po_token: String,
    pub visitor_data: String,
    pub source: PoTokenSource,
    pub minted_at_unix: u64,
    pub expires_at_unix: u64,
}

impl PoTokenEntry {
    /// Returns true if the token has not expired at `now_unix`.
    pub fn is_valid_at(&self, now_unix: u64) -> bool {
        !self.po_token.is_empty() && now_unix < self.expires_at_unix
    }
}

/// Public diagnostic status exposed to Desktop, iOS, and Android clients.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoTokenStatus {
    pub active: bool,
    pub has_visitor_data: bool,
    pub source: Option<PoTokenSource>,
    pub expires_in_secs: u64,
}

/// Thread-safe in-memory PO-Token cache with deterministic clock helpers for testing.
#[derive(Default)]
pub struct PoTokenStore {
    inner: RwLock<Option<PoTokenEntry>>,
}

static GLOBAL_PO_TOKEN_STORE: LazyLock<PoTokenStore> = LazyLock::new(|| {
    let store = PoTokenStore::default();
    store.load_from_env();
    store
});

/// Returns the process-wide PO-Token store shared by Desktop and Mobile resolvers.
pub fn global_store() -> &'static PoTokenStore {
    &GLOBAL_PO_TOKEN_STORE
}

/// Validates a PO-Token string before storing or embedding it in URLs/JSON.
pub fn is_valid_po_token(raw: &str) -> bool {
    let s = raw.trim();
    !s.is_empty()
        && s.len() <= MAX_TOKEN_BYTES
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'+' | b'/' | b'=')
        })
}

/// Validates an optional `visitorData` string (empty is allowed when unpaired).
pub fn is_valid_visitor_data(raw: &str) -> bool {
    let s = raw.trim();
    s.len() <= MAX_TOKEN_BYTES
        && s.bytes()
            .all(|b| !b.is_ascii_control() && !b.is_ascii_whitespace())
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl PoTokenStore {
    /// Creates an empty isolated store (useful for unit tests).
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads `COBHAM_PO_TOKEN` (and optional `COBHAM_VISITOR_DATA`) if configured in env.
    pub fn load_from_env(&self) {
        let Ok(token) = std::env::var("COBHAM_PO_TOKEN") else {
            return;
        };
        let visitor = std::env::var("COBHAM_VISITOR_DATA").unwrap_or_default();
        let _ = self.set_at(
            &token,
            &visitor,
            DEFAULT_PO_TOKEN_TTL_SECS,
            PoTokenSource::EnvOverride,
            unix_now(),
        );
    }

    /// Stores a validated PO-Token using the current wall clock.
    pub fn set(
        &self,
        po_token: &str,
        visitor_data: &str,
        ttl_secs: u64,
        source: PoTokenSource,
    ) -> Result<PoTokenEntry, String> {
        self.set_at(po_token, visitor_data, ttl_secs, source, unix_now())
    }

    /// Stores a validated PO-Token at an explicit Unix timestamp (deterministic for tests).
    pub fn set_at(
        &self,
        po_token: &str,
        visitor_data: &str,
        ttl_secs: u64,
        source: PoTokenSource,
        now_unix: u64,
    ) -> Result<PoTokenEntry, String> {
        let tok = po_token.trim();
        let vd = visitor_data.trim();
        if !is_valid_po_token(tok) {
            return Err("invalid PO token format".to_owned());
        }
        if !is_valid_visitor_data(vd) {
            return Err("invalid visitorData format".to_owned());
        }
        let clamped_ttl = if ttl_secs == 0 {
            DEFAULT_PO_TOKEN_TTL_SECS
        } else {
            ttl_secs.clamp(MIN_PO_TOKEN_TTL_SECS, MAX_PO_TOKEN_TTL_SECS)
        };
        let entry = PoTokenEntry {
            po_token: tok.to_owned(),
            visitor_data: vd.to_owned(),
            source,
            minted_at_unix: now_unix,
            expires_at_unix: now_unix.saturating_add(clamped_ttl),
        };
        if let Ok(mut guard) = self.inner.write() {
            *guard = Some(entry.clone());
        }
        Ok(entry)
    }

    /// Returns the active, non-expired token entry if present.
    pub fn get(&self) -> Option<PoTokenEntry> {
        self.get_at(unix_now())
    }

    /// Returns the active token entry at `now_unix`, or `None` if empty/expired.
    pub fn get_at(&self, now_unix: u64) -> Option<PoTokenEntry> {
        let guard = self.inner.read().ok()?;
        let entry = guard.as_ref()?;
        entry.is_valid_at(now_unix).then(|| entry.clone())
    }

    /// Clears any cached token.
    pub fn clear(&self) {
        if let Ok(mut guard) = self.inner.write() {
            *guard = None;
        }
    }

    /// Returns structured diagnostic status without exposing raw token material.
    pub fn status(&self) -> PoTokenStatus {
        self.status_at(unix_now())
    }

    /// Returns diagnostic status evaluated at `now_unix`.
    pub fn status_at(&self, now_unix: u64) -> PoTokenStatus {
        match self.get_at(now_unix) {
            Some(entry) => PoTokenStatus {
                active: true,
                has_visitor_data: !entry.visitor_data.is_empty(),
                source: Some(entry.source),
                expires_in_secs: entry.expires_at_unix.saturating_sub(now_unix),
            },
            None => PoTokenStatus {
                active: false,
                has_visitor_data: false,
                source: None,
                expires_in_secs: 0,
            },
        }
    }
}

/// Validates a `COBHAM_POT_PROVIDER_URL` (e.g. `http://127.0.0.1:4416`) and returns
/// the normalized `/get_pot` endpoint URL.
pub fn normalize_pot_provider_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    let parsed =
        reqwest::Url::parse(trimmed).map_err(|e| format!("invalid POT provider URL: {e}"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("POT provider URL must use http or https".to_owned());
    }
    if parsed.path().ends_with("/get_pot") {
        Ok(trimmed.to_owned())
    } else {
        Ok(format!("{trimmed}/get_pot"))
    }
}

/// Parses a `bgutil-ytdlp-pot-provider` `/get_pot` JSON response into `(po_token, visitor_data)`.
pub fn parse_bgutil_response(json: &Value) -> Result<(String, String), String> {
    let token = json
        .get("poToken")
        .or_else(|| json.get("po_token"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| is_valid_po_token(s))
        .ok_or_else(|| "POT provider response missing valid poToken".to_owned())?;
    let visitor = json
        .get("contentBinding")
        .or_else(|| json.get("visitorData"))
        .or_else(|| json.get("visitor_data"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| is_valid_visitor_data(s))
        .unwrap_or_default();
    Ok((token.to_owned(), visitor.to_owned()))
}

/// Attempts to hydrate the global store from an optional local `COBHAM_POT_PROVIDER_URL`
/// (compatible with `Brainicism/bgutil-ytdlp-pot-provider`) using blocking HTTP.
pub fn try_hydrate_from_local_provider_blocking(
    http: &reqwest::blocking::Client,
    visitor_data: Option<&str>,
) -> Option<PoTokenEntry> {
    if let Some(existing) = global_store().get() {
        return Some(existing);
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
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let payload: Value = resp.json().ok()?;
    let (token, vd) = parse_bgutil_response(&payload).ok()?;
    global_store()
        .set(
            &token,
            &vd,
            DEFAULT_PO_TOKEN_TTL_SECS,
            PoTokenSource::LocalProvider,
        )
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_expires_po_token_deterministically() {
        let store = PoTokenStore::new();
        assert!(!store.status_at(1_000).active);

        let entry = store
            .set_at(
                "MnS-valid_PoToken12345==",
                "Cgt2aXNpdG9yMTIz",
                300,
                PoTokenSource::WebView,
                1_000,
            )
            .unwrap();
        assert_eq!(entry.expires_at_unix, 1_300);

        let status = store.status_at(1_100);
        assert!(status.active);
        assert!(status.has_visitor_data);
        assert_eq!(status.source, Some(PoTokenSource::WebView));
        assert_eq!(status.expires_in_secs, 200);

        assert!(store.get_at(1_299).is_some());
        assert!(store.get_at(1_300).is_none());
        assert!(!store.status_at(1_300).active);
    }

    #[test]
    fn rejects_invalid_tokens_and_clamps_ttl() {
        let store = PoTokenStore::new();
        assert!(
            store
                .set_at("", "", 600, PoTokenSource::WebView, 10)
                .is_err()
        );
        assert!(
            store
                .set_at("bad token with spaces", "", 600, PoTokenSource::WebView, 10)
                .is_err()
        );
        assert!(
            store
                .set_at(
                    "valid_token",
                    "bad\nvisitor",
                    600,
                    PoTokenSource::WebView,
                    10
                )
                .is_err()
        );

        let short = store
            .set_at("valid_token", "", 5, PoTokenSource::WebView, 100)
            .unwrap();
        assert_eq!(short.expires_at_unix, 100 + MIN_PO_TOKEN_TTL_SECS);

        let huge = store
            .set_at("valid_token", "", 999_999, PoTokenSource::WebView, 100)
            .unwrap();
        assert_eq!(huge.expires_at_unix, 100 + MAX_PO_TOKEN_TTL_SECS);
    }

    #[test]
    fn normalizes_and_parses_bgutil_provider() {
        assert_eq!(
            normalize_pot_provider_url("http://127.0.0.1:4416/").unwrap(),
            "http://127.0.0.1:4416/get_pot"
        );
        assert_eq!(
            normalize_pot_provider_url("http://127.0.0.1:4416/get_pot").unwrap(),
            "http://127.0.0.1:4416/get_pot"
        );
        assert!(normalize_pot_provider_url("file:///etc/passwd").is_err());

        let (tok, vd) = parse_bgutil_response(&json!({
            "poToken": "abcDEF_12345-xyz",
            "contentBinding": "Cgt2aXNpdG9y"
        }))
        .unwrap();
        assert_eq!(tok, "abcDEF_12345-xyz");
        assert_eq!(vd, "Cgt2aXNpdG9y");
    }
}
