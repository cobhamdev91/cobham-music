//! Spotify account connection, playlist/album/track import, and YouTube Music matching/sync engine.
//!
//! Uses the exact web-player protocol proven in the desktop client (`src/transfer/spotify.rs`):
//! 1. Fetches `open.spotify.com` for `sp_t` device_id, `appServerConfig` (`clientVersion`), and
//!    the `web-player` JS bundle URL.
//! 2. Mints a TOTP-gated `accessToken` via `https://open.spotify.com/api/token` using the latest
//!    obfuscated secret (`secretDict.json` with version 61 fallback) and Spotify server time.
//! 3. Requests a `Client-Token` from `https://clienttoken.spotify.com/v1/clienttoken`.
//! 4. Resolves persisted GraphQL query hashes (`fetchPlaylist`, `fetchLibraryTracks`, `libraryV3`,
//!    `profileAttributes`) from the web-player bundle (cached in memory + temp dir) and executes
//!    Pathfinder queries (`https://api-partner.spotify.com/pathfinder/v1/query`).
//! 5. Works both signed-in (with `sp_dc` cookie for private playlists, Liked Songs, and profile)
//!    and anonymously (for public playlist links, with `__NEXT_DATA__` embed fallback for albums/tracks).

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha1::Sha1;

use crate::api::{Client, Filter, HttpClient, Item};

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";
const SECRETS_URL: &str =
    "https://code.thetadev.de/ThetaDev/spotify-secrets/raw/branch/main/secrets/secretDict.json";
/// Fallback TOTP secret when `SECRETS_URL` cannot be reached (SpotAPI version 61).
const FALLBACK_SECRET: (u32, &[u8]) = (
    61,
    &[
        44, 55, 47, 42, 70, 40, 34, 114, 76, 74, 50, 111, 120, 97, 75, 76, 94, 102, 43, 69, 49,
        120, 118, 80, 64, 78,
    ],
);
const CDN: &str = "https://open.spotifycdn.com/cdn/build/web-player/";
const OPERATIONS: [&str; 4] = [
    "fetchPlaylist",
    "fetchLibraryTracks",
    "libraryV3",
    "profileAttributes",
];
const PAGE: usize = 343;
const LIBRARY_PAGE: usize = 50;
const MAX_IMPORT_TRACKS: usize = 200;
const MAX_SYNC_TRACKS: usize = 50;
const SESSION_TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpotifyProfile {
    pub id: String,
    pub name: String,
    pub email: String,
    pub avatar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpotifyCollection {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub owner: String,
    pub cover: String,
    pub track_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpotifyTrack {
    pub title: String,
    pub artists: String,
    pub album: String,
    pub duration_ms: u64,
    pub cover: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpotifyPlaylistTracks {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub cover: String,
    pub tracks: Vec<SpotifyTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpotifySyncResult {
    pub playlist_id: String,
    pub playlist_title: String,
    pub matched_count: usize,
    pub total_count: usize,
    pub items: Vec<Item>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct QueryHashes {
    bundle: String,
    ops: BTreeMap<String, String>,
}

#[derive(Clone)]
struct SpotifySession {
    sp_dc_key: Option<String>,
    access_token: String,
    client_token: String,
    client_version: String,
    hashes: QueryHashes,
    created_at: Instant,
}

fn session_cache() -> &'static Mutex<Option<SpotifySession>> {
    static CACHE: OnceLock<Mutex<Option<SpotifySession>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn hash_mem_cache() -> &'static Mutex<Option<QueryHashes>> {
    static CACHE: OnceLock<Mutex<Option<QueryHashes>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn invalidate_session_cache() {
    if let Ok(mut guard) = session_cache().lock() {
        *guard = None;
    }
}

fn between<'a>(s: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let i = s.find(start)? + start.len();
    let rest = &s[i..];
    let j = rest.find(end)?;
    Some(&rest[..j])
}

/// Parses a Spotify URL, URI, bare 22-char playlist ID, or shorthand (`"liked"`) into `(kind, id)`.
pub fn parse_spotify_target(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("liked") || trimmed.ends_with("/collection/tracks") {
        return Some(("liked".to_owned(), "liked".to_owned()));
    }

    // spotify:playlist:37i9dQZF1DXcBWIGoYBM5M
    if let Some(rest) = trimmed.strip_prefix("spotify:") {
        let mut parts = rest.split(':');
        let kind = parts.next()?.to_ascii_lowercase();
        let id = parts.next()?.trim();
        if matches!(kind.as_str(), "playlist" | "album" | "track") && !id.is_empty() {
            return Some((kind, id.to_owned()));
        }
    }

    // https://open.spotify.com/(intl-xx/)?(playlist|album|track)/<id>?si=...
    let no_query = trimmed.split(['?', '#']).next().unwrap_or(trimmed);
    let segments: Vec<&str> = no_query.split('/').filter(|s| !s.is_empty()).collect();
    for window in segments.windows(2) {
        let k = window[0].to_ascii_lowercase();
        if matches!(k.as_str(), "playlist" | "album" | "track") {
            let id = window[1].trim();
            if !id.is_empty() {
                return Some((k, id.to_owned()));
            }
        }
    }

    // Bare 22-character Spotify playlist ID
    if trimmed.len() == 22 && trimmed.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Some(("playlist".to_owned(), trimmed.to_owned()));
    }

    None
}

/// Normalizes a raw `sp_dc` token, `sp_dc=...` pair, or full `Cookie: ...` header into the bare `sp_dc` value.
/// Mirrors `src/ui/account.rs::normalize_spotify_sp_dc`.
fn extract_sp_dc(cred: &str) -> Option<String> {
    let mut trimmed = cred.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("Bearer ") || trimmed.starts_with("bearer ") {
        return None;
    }
    if let Some(rest) = trimmed
        .strip_prefix("Cookie:")
        .or_else(|| trimmed.strip_prefix("cookie:"))
    {
        trimmed = rest.trim();
    }
    if trimmed.contains("sp_dc=") {
        for part in trimmed.split(';') {
            let p = part.trim();
            if let Some(val) = p.strip_prefix("sp_dc=") {
                let clean = val.trim();
                if !clean.is_empty() {
                    return Some(clean.to_owned());
                }
            }
        }
        return None;
    }
    if !trimmed.contains(' ') && !trimmed.contains(';') {
        return Some(trimmed.to_owned());
    }
    None
}

fn totp(secret: &[u8], unix: u64) -> String {
    let key: String = secret
        .iter()
        .enumerate()
        .map(|(i, b)| (b ^ ((i % 33) as u8 + 9)).to_string())
        .collect();
    let mut mac = Hmac::<Sha1>::new_from_slice(key.as_bytes()).expect("HMAC takes any key length");
    mac.update(&(unix / 30).to_be_bytes());
    let hash = mac.finalize().into_bytes();
    let offset = (hash[19] & 0x0f) as usize;
    let code = u32::from_be_bytes(hash[offset..offset + 4].try_into().unwrap()) & 0x7fff_ffff;
    format!("{:06}", code % 1_000_000)
}

fn fetch_totp_secret(http: &HttpClient) -> (u32, Vec<u8>) {
    let fetched = (|| -> Option<(u32, Vec<u8>)> {
        let resp = http
            .get(SECRETS_URL)
            .header("User-Agent", UA)
            .timeout(Duration::from_secs(5))
            .send()
            .ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let secrets: serde_json::Map<String, Value> = resp.json().ok()?;
        let (version, list) = secrets
            .iter()
            .filter_map(|(k, v)| Some((k.parse::<u32>().ok()?, v.as_array()?)))
            .max_by_key(|(k, _)| *k)?;
        let bytes = list
            .iter()
            .map(|n| n.as_u64().map(|x| x as u8))
            .collect::<Option<Vec<u8>>>()?;
        Some((version, bytes))
    })();
    fetched.unwrap_or_else(|| (FALLBACK_SECRET.0, FALLBACK_SECRET.1.to_vec()))
}

fn fetch_server_time(http: &HttpClient) -> u64 {
    let fetched = (|| -> Option<u64> {
        let resp = http
            .get("https://open.spotify.com/api/server-time")
            .header("User-Agent", UA)
            .timeout(Duration::from_secs(5))
            .send()
            .ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let body: Value = resp.json().ok()?;
        body.get("serverTime").and_then(Value::as_u64)
    })();
    fetched.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    })
}

fn script_srcs(html: &str) -> impl Iterator<Item = &str> {
    html.split("<script")
        .skip(1)
        .filter_map(|tag| between(tag.split('>').next()?, "src=\"", "\""))
}

fn find_hash(js: &str, operation: &str) -> Option<String> {
    let hash = between(js, &format!(r#""{operation}","query",""#), "\"")?;
    (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hash.to_owned())
}

fn parse_id_map(s: &str) -> Option<Vec<(&str, &str)>> {
    let body = &s[1..s.find('}')?];
    let mut out = Vec::new();
    for entry in body.split(',') {
        let (id, value) = entry.split_once(':')?;
        let value = value.strip_prefix('"')?.strip_suffix('"')?;
        if id.is_empty()
            || !id.bytes().all(|b| b.is_ascii_digit())
            || value.is_empty()
            || value.contains('"')
        {
            return None;
        }
        out.push((id, value));
    }
    (out.len() > 1).then_some(out)
}

fn chunk_urls(js: &str) -> Vec<String> {
    let maps: Vec<Vec<(&str, &str)>> = js
        .match_indices('{')
        .filter_map(|(i, _)| parse_id_map(&js[i..]))
        .collect();
    let is_hash = |v: &str| v.len() == 8 && v.bytes().all(|b| b.is_ascii_hexdigit());
    let mut urls = Vec::new();
    for names in maps.iter().filter(|m| m.iter().any(|(_, v)| !is_hash(v))) {
        for hashes in maps.iter().filter(|m| m.iter().all(|(_, v)| is_hash(v))) {
            for (id, name) in names {
                if let Some((_, hash)) = hashes.iter().find(|(k, _)| k == id) {
                    urls.push(format!("{CDN}{name}.{hash}.js"));
                }
            }
        }
    }
    urls.sort();
    urls.dedup();
    urls
}

fn load_query_hashes(http: &HttpClient, bundle: &str) -> Result<QueryHashes, String> {
    if let Ok(guard) = hash_mem_cache().lock()
        && let Some(h) = guard.as_ref()
        && h.bundle == bundle
        && h.ops.contains_key("fetchPlaylist")
    {
        return Ok(h.clone());
    }

    let disk_path = std::env::temp_dir().join("cobham_spotify_queries.json");
    if let Ok(bytes) = std::fs::read(&disk_path)
        && let Ok(h) = serde_json::from_slice::<QueryHashes>(&bytes)
        && h.bundle == bundle
        && h.ops.contains_key("fetchPlaylist")
    {
        if let Ok(mut guard) = hash_mem_cache().lock() {
            *guard = Some(h.clone());
        }
        return Ok(h);
    }

    let js = http
        .get(bundle)
        .header("User-Agent", UA)
        .timeout(Duration::from_secs(20))
        .send()
        .map_err(|e| format!("Failed to fetch Spotify web-player bundle: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Spotify web-player bundle HTTP error: {e}"))?
        .text()
        .map_err(|e| format!("Failed to read Spotify bundle: {e}"))?;

    let mut ops = BTreeMap::new();
    let scan = |ops: &mut BTreeMap<String, String>, text: &str| {
        for op in OPERATIONS {
            if !ops.contains_key(op)
                && let Some(h) = find_hash(text, op)
            {
                ops.insert(op.to_owned(), h);
            }
        }
    };
    scan(&mut ops, &js);

    if ops.len() < OPERATIONS.len() {
        for url in chunk_urls(&js) {
            if let Ok(resp) = http
                .get(&url)
                .header("User-Agent", UA)
                .timeout(Duration::from_secs(10))
                .send()
                && let Ok(chunk) = resp.text()
            {
                scan(&mut ops, &chunk);
                if ops.len() == OPERATIONS.len() {
                    break;
                }
            }
        }
    }

    if !ops.contains_key("fetchPlaylist") {
        return Err("Could not resolve Spotify persisted query hashes".to_owned());
    }

    let hashes = QueryHashes {
        bundle: bundle.to_owned(),
        ops,
    };
    if let Ok(mut guard) = hash_mem_cache().lock() {
        *guard = Some(hashes.clone());
    }
    let _ = std::fs::write(&disk_path, serde_json::to_vec(&hashes).unwrap_or_default());
    Ok(hashes)
}

fn mint_access_token(
    http: &HttpClient,
    sp_dc: Option<&str>,
    device_id: &str,
) -> Result<(String, String), String> {
    let (version, secret) = fetch_totp_secret(http);
    let now = fetch_server_time(http);
    let code = totp(&secret, now);
    let ver_str = version.to_string();

    let mut cookie = format!("sp_t={device_id}");
    if let Some(dc) = sp_dc {
        cookie.push_str(&format!("; sp_dc={dc}"));
    }

    let resp = http
        .get("https://open.spotify.com/api/token")
        .header("User-Agent", UA)
        .header("Cookie", cookie)
        .header("Accept", "application/json")
        .query(&[
            ("reason", "init"),
            ("productType", "web-player"),
            ("totp", code.as_str()),
            ("totpServer", code.as_str()),
            ("totpVer", ver_str.as_str()),
        ])
        .timeout(Duration::from_secs(15))
        .send()
        .map_err(|e| format!("Spotify token network error: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Spotify refused access token (HTTP {})",
            resp.status()
        ));
    }
    let body: Value = resp
        .json()
        .map_err(|e| format!("Invalid Spotify token JSON: {e}"))?;

    if sp_dc.is_some() && body["isAnonymous"] != Value::Bool(false) {
        return Err("Spotify session expired; please reconnect your Spotify account".to_owned());
    }
    let token = body["accessToken"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Spotify returned no access token".to_owned())?
        .to_owned();
    let client_id = body["clientId"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Spotify returned no client id".to_owned())?
        .to_owned();
    Ok((token, client_id))
}

fn mint_client_token(
    http: &HttpClient,
    client_version: &str,
    client_id: &str,
    device_id: &str,
) -> Result<String, String> {
    let body = json!({
        "client_data": {
            "client_version": client_version,
            "client_id": client_id,
            "js_sdk_data": {
                "device_brand": "unknown",
                "device_model": "unknown",
                "os": "windows",
                "os_version": "NT 10.0",
                "device_id": device_id,
                "device_type": "computer",
            },
        }
    });
    let resp = http
        .post("https://clienttoken.spotify.com/v1/clienttoken")
        .header("User-Agent", UA)
        .header("Accept", "application/json")
        .json(&body)
        .timeout(Duration::from_secs(15))
        .send()
        .map_err(|e| format!("Spotify client-token network error: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Spotify refused client token (HTTP {})",
            resp.status()
        ));
    }
    let v: Value = resp
        .json()
        .map_err(|e| format!("Invalid Spotify client-token JSON: {e}"))?;
    if v["response_type"] != "RESPONSE_GRANTED_TOKEN_RESPONSE" {
        return Err(format!(
            "Spotify refused client token: {}",
            v["response_type"]
        ));
    }
    v["granted_token"]["token"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "Spotify returned empty client token".to_owned())
}

impl SpotifySession {
    fn connect(http: &HttpClient, sp_dc: Option<&str>, force_fresh: bool) -> Result<Self, String> {
        let key = sp_dc.map(str::to_owned);
        if !force_fresh
            && let Ok(guard) = session_cache().lock()
            && let Some(cached) = guard.as_ref()
            && cached.sp_dc_key == key
            && cached.created_at.elapsed() < SESSION_TTL
        {
            return Ok(cached.clone());
        }

        let resp = http
            .get("https://open.spotify.com")
            .header("User-Agent", UA)
            .timeout(Duration::from_secs(20))
            .send()
            .map_err(|e| format!("Failed to reach open.spotify.com: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("open.spotify.com returned HTTP {}", resp.status()));
        }
        let device_id = resp
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| {
                v.to_str()
                    .ok()?
                    .strip_prefix("sp_t=")?
                    .split(';')
                    .next()
                    .map(str::to_owned)
            })
            .next()
            .unwrap_or_default();
        let html = resp
            .text()
            .map_err(|e| format!("Failed to read open.spotify.com HTML: {e}"))?;

        let cfg_b64 = between(
            &html,
            r#"<script id="appServerConfig" type="text/plain">"#,
            "</script>",
        )
        .ok_or_else(|| "open.spotify.com is missing appServerConfig".to_owned())?;
        let cfg_bytes = base64::engine::general_purpose::STANDARD
            .decode(cfg_b64.trim())
            .map_err(|e| format!("Invalid appServerConfig base64: {e}"))?;
        let cfg: Value = serde_json::from_slice(&cfg_bytes)
            .map_err(|e| format!("Invalid appServerConfig JSON: {e}"))?;
        let client_version = cfg["clientVersion"]
            .as_str()
            .ok_or_else(|| "appServerConfig missing clientVersion".to_owned())?
            .to_owned();
        let bundle = script_srcs(&html)
            .find(|s| s.contains("web-player/web-player") && s.ends_with(".js"))
            .ok_or_else(|| "open.spotify.com missing web-player bundle".to_owned())?
            .to_owned();

        let (access_token, client_id) = mint_access_token(http, sp_dc, &device_id)?;
        let hashes = load_query_hashes(http, &bundle)?;
        let client_token = mint_client_token(http, &client_version, &client_id, &device_id)?;

        let session = Self {
            sp_dc_key: key,
            access_token,
            client_token,
            client_version,
            hashes,
            created_at: Instant::now(),
        };
        if let Ok(mut guard) = session_cache().lock() {
            *guard = Some(session.clone());
        }
        Ok(session)
    }

    fn hash(&self, operation: &str) -> Result<&str, String> {
        self.hashes
            .ops
            .get(operation)
            .map(String::as_str)
            .ok_or_else(|| format!("Spotify query hash not found for {operation}"))
    }

    fn query_once(
        &self,
        http: &HttpClient,
        operation: &str,
        variables: &Value,
    ) -> Result<Value, (Option<u16>, String)> {
        let hash = self.hash(operation).map_err(|e| (None, e))?;
        let extensions = json!({"persistedQuery": {"version": 1, "sha256Hash": hash}});
        let vars_str = variables.to_string();
        let ext_str = extensions.to_string();

        let mut tries = 0u64;
        loop {
            tries += 1;
            let resp = http
                .post("https://api-partner.spotify.com/pathfinder/v1/query")
                .header("User-Agent", UA)
                .header("Authorization", format!("Bearer {}", self.access_token))
                .header("Client-Token", &self.client_token)
                .header("Spotify-App-Version", &self.client_version)
                .header("Accept-Language", "en")
                .header("Content-Length", "0")
                .query(&[
                    ("operationName", operation),
                    ("variables", vars_str.as_str()),
                    ("extensions", ext_str.as_str()),
                ])
                .timeout(Duration::from_secs(20))
                .send();

            match resp {
                Ok(r) if r.status().is_success() => {
                    return r
                        .json()
                        .map_err(|e| (None, format!("Spotify {operation} decode error: {e}")));
                }
                Ok(r) => {
                    let code = r.status().as_u16();
                    if tries < 3 && (code >= 500 || code == 429) {
                        std::thread::sleep(Duration::from_millis(500 * tries));
                        continue;
                    }
                    return Err((
                        Some(code),
                        format!("Spotify {operation} failed (HTTP {code})"),
                    ));
                }
                Err(e) => {
                    if tries < 3 {
                        std::thread::sleep(Duration::from_millis(500 * tries));
                        continue;
                    }
                    return Err((None, format!("Spotify {operation} network error: {e}")));
                }
            }
        }
    }

    fn query(
        &mut self,
        http: &HttpClient,
        operation: &str,
        variables: Value,
    ) -> Result<Value, String> {
        match self.query_once(http, operation, &variables) {
            Ok(v) => Ok(v),
            Err((Some(401 | 403), _)) => {
                // Token may have expired: refresh once and retry
                invalidate_session_cache();
                if let Ok(fresh) = Self::connect(http, self.sp_dc_key.as_deref(), true) {
                    *self = fresh;
                    return self
                        .query_once(http, operation, &variables)
                        .map_err(|(_, e)| e);
                }
                Err(format!(
                    "Spotify {operation} rejected (401/403); please sign in again"
                ))
            }
            Err((_, e)) => Err(e),
        }
    }
}

fn spotify_web_api_get(
    http: &HttpClient,
    token: &str,
    client_token: Option<&str>,
    url: &str,
) -> Result<Value, String> {
    let mut req = http
        .get(url)
        .header("Authorization", format!("Bearer {token}"))
        .header("User-Agent", UA)
        .header("Accept", "application/json")
        .timeout(Duration::from_secs(15));
    if let Some(ct) = client_token
        && !ct.is_empty()
    {
        req = req.header("Client-Token", ct);
    }
    let resp = req.send().map_err(|e| format!("Spotify API error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Spotify API returned HTTP {}", resp.status()));
    }
    resp.json()
        .map_err(|e| format!("Spotify JSON decode error: {e}"))
}

fn pick_art(sources: &Value) -> String {
    let Some(list) = sources.as_array() else {
        return String::new();
    };
    let width = |s: &Value| s["width"].as_u64().unwrap_or(0);
    // Prefer high-res (>= 200px) for sharp Retina display on mobile, fallback to largest available
    list.iter()
        .filter(|s| width(s) >= 200)
        .min_by_key(|s| width(s))
        .or_else(|| list.iter().max_by_key(|s| width(s)))
        .or_else(|| list.first())
        .and_then(|s| s["url"].as_str())
        .unwrap_or("")
        .to_owned()
}

pub fn fetch_profile(http: &HttpClient, cred: &str) -> Result<SpotifyProfile, String> {
    let trimmed = cred.trim();
    if trimmed.is_empty() {
        return Err("Spotify session is empty".to_owned());
    }

    // Explicit Bearer OAuth token path
    if let Some(bearer) = trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
    {
        let v = spotify_web_api_get(http, bearer.trim(), None, "https://api.spotify.com/v1/me")?;
        return Ok(parse_web_api_profile(&v));
    }

    let sp_dc = extract_sp_dc(trimmed)
        .ok_or_else(|| "Invalid Spotify session cookie; please sign in again".to_owned())?;
    let mut session = SpotifySession::connect(http, Some(&sp_dc), false)?;

    let mut profile = SpotifyProfile::default();
    if let Ok(p) = session.query(http, "profileAttributes", json!({})) {
        let prof = &p["data"]["me"]["profile"];
        profile.name = prof["name"].as_str().unwrap_or("").trim().to_owned();
        profile.id = prof["username"]
            .as_str()
            .or_else(|| prof["uri"].as_str())
            .unwrap_or("")
            .to_owned();
        profile.avatar = pick_art(&prof["avatar"]["sources"]);
    }

    // Enrich email/avatar/name via Web API /v1/me if available
    if (profile.name.is_empty() || profile.avatar.is_empty() || profile.email.is_empty())
        && let Ok(v) = spotify_web_api_get(
            http,
            &session.access_token,
            Some(&session.client_token),
            "https://api.spotify.com/v1/me",
        )
    {
        let api_prof = parse_web_api_profile(&v);
        if profile.name.is_empty() {
            profile.name = api_prof.name;
        }
        if profile.id.is_empty() {
            profile.id = api_prof.id;
        }
        if profile.email.is_empty() {
            profile.email = api_prof.email;
        }
        if profile.avatar.is_empty() {
            profile.avatar = api_prof.avatar;
        }
    }

    if profile.name.is_empty() {
        profile.name = if !profile.id.is_empty() {
            profile.id.clone()
        } else {
            "Spotify User".to_owned()
        };
    }
    Ok(profile)
}

fn parse_web_api_profile(v: &Value) -> SpotifyProfile {
    let id = v.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
    let name = v
        .get("display_name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(&id)
        .to_owned();
    let email = v
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let avatar = v
        .get("images")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|img| img.get("url"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    SpotifyProfile {
        id,
        name,
        email,
        avatar,
    }
}

fn parse_library_v3_entry(item: &Value) -> Option<SpotifyCollection> {
    let data = if item["data"].is_object() {
        &item["data"]
    } else {
        item
    };
    match data["__typename"].as_str()? {
        "PseudoPlaylist"
            if data["uri"]
                .as_str()
                .is_some_and(|u| u.ends_with(":collection"))
                || data["name"] == "Liked Songs" =>
        {
            Some(SpotifyCollection {
                id: "liked".to_owned(),
                kind: "liked".to_owned(),
                title: "Liked Songs (Spotify)".to_owned(),
                owner: "Spotify".to_owned(),
                cover: String::new(),
                track_count: data["count"].as_u64().unwrap_or(0) as usize,
            })
        }
        "Playlist" => {
            let id = data["uri"]
                .as_str()?
                .strip_prefix("spotify:playlist:")?
                .to_owned();
            let title = data["name"].as_str()?.trim().to_owned();
            if title.is_empty() {
                return None;
            }
            let owner = data["ownerV2"]["data"]["name"]
                .as_str()
                .unwrap_or("")
                .to_owned();
            let cover = data["images"]["items"]
                .as_array()
                .and_then(|i| i.first())
                .map(|i| pick_art(&i["sources"]))
                .unwrap_or_default();
            Some(SpotifyCollection {
                id,
                kind: "playlist".to_owned(),
                title,
                owner,
                cover,
                track_count: data["content"]["totalCount"].as_u64().unwrap_or(0) as usize,
            })
        }
        _ => None,
    }
}

fn fetch_web_api_playlists(
    http: &HttpClient,
    token: &str,
    client_token: Option<&str>,
) -> Result<Vec<SpotifyCollection>, String> {
    let mut out = Vec::new();
    let mut url = Some("https://api.spotify.com/v1/me/playlists?limit=50".to_owned());
    let mut pages = 0;
    while let Some(u) = url.take() {
        pages += 1;
        let page = spotify_web_api_get(http, token, client_token, &u)?;
        if let Some(items) = page.get("items").and_then(Value::as_array) {
            for pl in items {
                let id = pl
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let title = pl
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                if id.is_empty() || title.is_empty() {
                    continue;
                }
                let owner = pl
                    .get("owner")
                    .and_then(|o| o.get("display_name"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let cover = pl
                    .get("images")
                    .and_then(Value::as_array)
                    .and_then(|arr| arr.first())
                    .and_then(|i| i.get("url"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let track_count = pl
                    .pointer("/tracks/total")
                    .or_else(|| pl.pointer("/items/total"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as usize;
                out.push(SpotifyCollection {
                    id,
                    kind: "playlist".to_owned(),
                    title,
                    owner,
                    cover,
                    track_count,
                });
            }
        }
        if pages < 4 {
            url = page.get("next").and_then(Value::as_str).map(str::to_owned);
        }
    }
    Ok(out)
}

pub fn fetch_user_playlists(
    http: &HttpClient,
    cred: &str,
) -> Result<Vec<SpotifyCollection>, String> {
    let trimmed = cred.trim();
    if trimmed.is_empty() {
        return Err("Spotify session is empty".to_owned());
    }

    if let Some(bearer) = trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
    {
        return fetch_web_api_playlists(http, bearer.trim(), None);
    }

    let sp_dc = extract_sp_dc(trimmed)
        .ok_or_else(|| "Invalid Spotify session cookie; please sign in again".to_owned())?;
    let mut session = SpotifySession::connect(http, Some(&sp_dc), false)?;

    // 1. Primary: Pathfinder `libraryV3` (mirrors PC `src/transfer/spotify.rs::library`)
    let mut out = Vec::new();
    let lib_res: Result<Vec<SpotifyCollection>, String> = (|| {
        let mut collected = Vec::new();
        let mut offset = 0usize;
        let mut total = usize::MAX;
        while offset < total && offset < 200 {
            let variables = json!({
                "filters": ["Playlists"],
                "order": null,
                "textFilter": null,
                "features": ["LIKED_SONGS"],
                "limit": LIBRARY_PAGE,
                "offset": offset,
                "flatten": true,
                "folderUri": null,
                "includeFoldersWhenFlattening": true,
            });
            let body = session.query(http, "libraryV3", variables)?;
            let lib = &body["data"]["me"]["libraryV3"];
            if !lib.is_object() {
                return Err("Spotify library requires sign-in".to_owned());
            }
            if total == usize::MAX {
                total = lib["totalCount"].as_u64().unwrap_or(0) as usize;
            }
            let arr = lib["items"].as_array().cloned().unwrap_or_default();
            if arr.is_empty() {
                break;
            }
            for item in &arr {
                if let Some(entry) = parse_library_v3_entry(&item["item"]) {
                    collected.push(entry);
                }
            }
            offset += arr.len();
        }
        Ok(collected)
    })();

    match lib_res {
        Ok(list) if !list.is_empty() => out = list,
        other => {
            // Fallback to Spotify Web API `/v1/me/playlists`
            match fetch_web_api_playlists(http, &session.access_token, Some(&session.client_token))
            {
                Ok(list) => out = list,
                Err(_) => {
                    let _ = other?;
                }
            }
        }
    }

    // Ensure Liked Songs shortcut is present at index 0 with exact count
    if !out.iter().any(|c| c.kind == "liked") {
        let count = session
            .query(http, "fetchLibraryTracks", json!({"offset": 0, "limit": 1}))
            .ok()
            .and_then(|b| b["data"]["me"]["library"]["tracks"]["totalCount"].as_u64())
            .unwrap_or(0) as usize;
        if count > 0 || !out.is_empty() {
            out.insert(
                0,
                SpotifyCollection {
                    id: "liked".to_owned(),
                    kind: "liked".to_owned(),
                    title: "Liked Songs (Spotify)".to_owned(),
                    owner: "Spotify".to_owned(),
                    cover: String::new(),
                    track_count: count,
                },
            );
        }
    }

    Ok(out)
}

fn parse_pathfinder_track(item: &Value) -> Option<SpotifyTrack> {
    let mut track = ["itemV2", "item", "track"]
        .iter()
        .map(|k| &item[k])
        .find(|v| v.is_object())
        .unwrap_or(item);
    if track["data"].is_object() {
        track = &track["data"];
    }
    let title = track["name"].as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    if track["__typename"] == "LocalTrack" {
        let artists = track["artistName"].as_str().unwrap_or("").trim().to_owned();
        return Some(SpotifyTrack {
            title: title.to_owned(),
            artists,
            album: String::new(),
            duration_ms: 0,
            cover: String::new(),
        });
    }
    let artists_arr = track["artists"]["items"]
        .as_array()
        .or_else(|| track["artists"].as_array())?;
    let artists = artists_arr
        .iter()
        .filter_map(|a| a["profile"]["name"].as_str().or_else(|| a["name"].as_str()))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    if artists.is_empty() {
        return None;
    }
    let album = track["albumOfTrack"]["name"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    let cover = pick_art(&track["albumOfTrack"]["coverArt"]["sources"]);
    let duration_ms = [
        &track["trackDuration"]["totalMilliseconds"],
        &track["duration"]["totalMilliseconds"],
        &track["duration_ms"],
    ]
    .into_iter()
    .find_map(Value::as_u64)
    .unwrap_or(0);

    Some(SpotifyTrack {
        title: title.to_owned(),
        artists,
        album,
        duration_ms,
        cover,
    })
}

fn parse_api_track_obj(
    track: &Value,
    fallback_cover: &str,
    fallback_album: &str,
) -> Option<SpotifyTrack> {
    let title = track.get("name").and_then(Value::as_str)?.trim();
    if title.is_empty() {
        return None;
    }
    let artists = track
        .get("artists")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|a| a.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let album_obj = track.get("album");
    let album = album_obj
        .and_then(|a| a.get("name"))
        .and_then(Value::as_str)
        .unwrap_or(fallback_album)
        .to_owned();
    let cover = album_obj
        .and_then(|a| a.get("images"))
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(|i| i.get("url"))
        .and_then(Value::as_str)
        .unwrap_or(fallback_cover)
        .to_owned();
    let duration_ms = track
        .get("duration_ms")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    Some(SpotifyTrack {
        title: title.to_owned(),
        artists,
        album,
        duration_ms,
        cover,
    })
}

fn fetch_pathfinder_playlist(
    http: &HttpClient,
    session: &mut SpotifySession,
    id: &str,
) -> Result<SpotifyPlaylistTracks, String> {
    let mut offset = 0usize;
    let mut total = usize::MAX;
    let mut title = String::new();
    let mut cover = String::new();
    let mut tracks = Vec::new();

    while offset < total && tracks.len() < MAX_IMPORT_TRACKS {
        let variables = json!({
            "uri": format!("spotify:playlist:{id}"),
            "offset": offset,
            "limit": PAGE,
            "enableWatchFeedEntrypoint": false,
        });
        let body = session.query(http, "fetchPlaylist", variables)?;
        let pl = &body["data"]["playlistV2"];
        if pl.is_null() || pl["__typename"] == "NotFound" {
            return Err("Spotify playlist not found or is private".to_owned());
        }
        if offset == 0 {
            title = pl["name"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Spotify Playlist")
                .to_owned();
            cover = pl["images"]["items"]
                .as_array()
                .and_then(|i| i.first())
                .map(|i| pick_art(&i["sources"]))
                .unwrap_or_default();
            total = pl["content"]["totalCount"].as_u64().unwrap_or(0) as usize;
        }
        let page_items = pl["content"]["items"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        if page_items.is_empty() {
            break;
        }
        for row in &page_items {
            if let Some(t) = parse_pathfinder_track(row) {
                tracks.push(t);
                if tracks.len() >= MAX_IMPORT_TRACKS {
                    break;
                }
            }
        }
        offset += page_items.len();
    }

    if tracks.is_empty() {
        return Err("No playable tracks found in Spotify playlist".to_owned());
    }
    Ok(SpotifyPlaylistTracks {
        id: id.to_owned(),
        kind: "playlist".to_owned(),
        title,
        cover,
        tracks,
    })
}

fn fetch_pathfinder_liked(
    http: &HttpClient,
    session: &mut SpotifySession,
) -> Result<SpotifyPlaylistTracks, String> {
    let mut offset = 0usize;
    let mut total = usize::MAX;
    let mut tracks = Vec::new();

    while offset < total && tracks.len() < MAX_IMPORT_TRACKS {
        let body = session.query(
            http,
            "fetchLibraryTracks",
            json!({"offset": offset, "limit": LIBRARY_PAGE}),
        )?;
        let lib = &body["data"]["me"]["library"]["tracks"];
        if !lib.is_object() {
            return Err("Sign in to Spotify to sync your Liked Songs".to_owned());
        }
        if offset == 0 {
            total = lib["totalCount"].as_u64().unwrap_or(0) as usize;
        }
        let page_items = lib["items"].as_array().cloned().unwrap_or_default();
        if page_items.is_empty() {
            break;
        }
        for row in &page_items {
            if let Some(t) = parse_pathfinder_track(row) {
                tracks.push(t);
                if tracks.len() >= MAX_IMPORT_TRACKS {
                    break;
                }
            }
        }
        offset += page_items.len();
    }

    if tracks.is_empty() {
        return Err("No Liked Songs found on this Spotify account".to_owned());
    }
    let cover = tracks.first().map(|t| t.cover.clone()).unwrap_or_default();
    Ok(SpotifyPlaylistTracks {
        id: "liked".to_owned(),
        kind: "liked".to_owned(),
        title: "Liked Songs (Spotify)".to_owned(),
        cover,
        tracks,
    })
}

fn fetch_embed_tracks(
    http: &HttpClient,
    kind: &str,
    id: &str,
) -> Result<SpotifyPlaylistTracks, String> {
    let url = format!("https://open.spotify.com/embed/{kind}/{id}");
    let html = http
        .get(&url)
        .header("User-Agent", UA)
        .timeout(Duration::from_secs(15))
        .send()
        .map_err(|e| format!("Failed to load Spotify link: {e}"))?
        .text()
        .map_err(|e| format!("Failed to read Spotify page: {e}"))?;

    let marker = r#"id="__NEXT_DATA__""#;
    let start_idx = html
        .find(marker)
        .ok_or_else(|| "Could not find Spotify embed metadata".to_owned())?;
    let after_marker = &html[start_idx..];
    let json_start = after_marker
        .find('>')
        .ok_or_else(|| "Malformed Spotify embed page".to_owned())?
        + 1;
    let rest = &after_marker[json_start..];
    let json_end = rest
        .find("</script>")
        .ok_or_else(|| "Unterminated Spotify metadata script".to_owned())?;
    let raw_json = &rest[..json_end];

    let root: Value = serde_json::from_str(raw_json)
        .map_err(|e| format!("Failed to parse Spotify embed JSON: {e}"))?;
    let entity = root
        .pointer("/props/pageProps/state/data/entity")
        .ok_or_else(|| "Spotify playlist/album is private or unavailable".to_owned())?;

    let title = entity
        .get("name")
        .or_else(|| entity.get("title"))
        .and_then(Value::as_str)
        .unwrap_or("Spotify Import")
        .to_owned();
    let cover = entity
        .pointer("/visualIdentity/image/0/url")
        .or_else(|| entity.pointer("/coverArt/sources/0/url"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();

    let mut tracks = Vec::new();
    if kind == "track" {
        let artists = entity
            .get("artists")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a.get("name").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .or_else(|| {
                entity
                    .get("subtitle")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
            })
            .unwrap_or_default();
        let duration_ms = entity.get("duration").and_then(Value::as_u64).unwrap_or(0);
        tracks.push(SpotifyTrack {
            title: title.clone(),
            artists,
            album: String::new(),
            duration_ms,
            cover: cover.clone(),
        });
    } else if let Some(list) = entity.get("trackList").and_then(Value::as_array) {
        for row in list {
            let t_title = row
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if t_title.is_empty() {
                continue;
            }
            let artists = row
                .get("subtitle")
                .and_then(Value::as_str)
                .unwrap_or("")
                .replace('\u{00a0}', " ");
            let duration_ms = row.get("duration").and_then(Value::as_u64).unwrap_or(0);
            tracks.push(SpotifyTrack {
                title: t_title.to_owned(),
                artists,
                album: if kind == "album" {
                    title.clone()
                } else {
                    String::new()
                },
                duration_ms,
                cover: cover.clone(),
            });
        }
    }

    if tracks.is_empty() {
        return Err("No playable tracks found in Spotify link".to_owned());
    }

    Ok(SpotifyPlaylistTracks {
        id: id.to_owned(),
        kind: kind.to_owned(),
        title,
        cover,
        tracks,
    })
}

/// Imports a Spotify playlist, album, track, or `"liked"` collection.
/// Uses the PC Pathfinder GraphQL + TOTP engine for playlists & Liked Songs (both signed-in and
/// anonymous), and falls back to Spotify Web API / public embed parsing for albums & single tracks.
pub fn import_collection(
    http: &HttpClient,
    url_or_id: &str,
    cred: &str,
) -> Result<SpotifyPlaylistTracks, String> {
    let (kind, id) = parse_spotify_target(url_or_id).ok_or_else(|| {
        "Invalid Spotify URL (expected playlist, album, or track link)".to_owned()
    })?;

    let sp_dc = extract_sp_dc(cred);

    if kind == "liked" {
        let dc = sp_dc.ok_or_else(|| "Sign in to Spotify to sync your Liked Songs".to_owned())?;
        let mut session = SpotifySession::connect(http, Some(&dc), false)?;
        return fetch_pathfinder_liked(http, &mut session);
    }

    if kind == "playlist" {
        // Pathfinder works both signed-in (private + public) AND anonymously (public playlists)!
        if let Ok(mut session) = SpotifySession::connect(http, sp_dc.as_deref(), false)
            && let Ok(res) = fetch_pathfinder_playlist(http, &mut session, &id)
        {
            return Ok(res);
        }
        return fetch_embed_tracks(http, &kind, &id);
    }

    // Album or Track: try Web API with TOTP token first, fallback to public embed
    if let Ok(session) = SpotifySession::connect(http, sp_dc.as_deref(), false) {
        let api_url = match kind.as_str() {
            "album" => format!("https://api.spotify.com/v1/albums/{id}"),
            "track" => format!("https://api.spotify.com/v1/tracks/{id}"),
            _ => String::new(),
        };
        if !api_url.is_empty()
            && let Ok(v) = spotify_web_api_get(
                http,
                &session.access_token,
                Some(&session.client_token),
                &api_url,
            )
        {
            let title = v
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Spotify Import")
                .to_owned();
            let cover = v
                .get("images")
                .and_then(Value::as_array)
                .and_then(|arr| arr.first())
                .and_then(|i| i.get("url"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let mut tracks = Vec::new();
            match kind.as_str() {
                "track" => {
                    if let Some(t) = parse_api_track_obj(&v, &cover, "") {
                        tracks.push(t);
                    }
                }
                "album" => {
                    if let Some(arr) = v.pointer("/tracks/items").and_then(Value::as_array) {
                        for row in arr {
                            if let Some(t) = parse_api_track_obj(row, &cover, &title) {
                                tracks.push(t);
                            }
                        }
                    }
                }
                _ => {}
            }
            if !tracks.is_empty() {
                return Ok(SpotifyPlaylistTracks {
                    id,
                    kind,
                    title,
                    cover,
                    tracks,
                });
            }
        }
    }

    fetch_embed_tracks(http, &kind, &id)
}

fn norm_text(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn parse_duration_secs(raw: &str) -> Option<u64> {
    let parts: Vec<u64> = raw
        .trim()
        .split(':')
        .filter_map(|p| p.parse::<u64>().ok())
        .collect();
    match parts.as_slice() {
        [m, s] => Some(m * 60 + s),
        [h, m, s] => Some(h * 3600 + m * 60 + s),
        _ => None,
    }
}

fn pick_best_ytm_match(sp: &SpotifyTrack, candidates: Vec<Item>) -> Option<Item> {
    let target_title = norm_text(&sp.title);
    let target_artist = norm_text(&sp.artists);
    let target_secs = sp.duration_ms / 1000;

    candidates
        .into_iter()
        .filter(|c| !c.video_id.is_empty())
        .max_by_key(|c| {
            let mut score: i64 = 0;
            let ct = norm_text(&c.title);
            let ca = norm_text(&c.artists);
            if ct == target_title {
                score += 60;
            } else if ct.contains(&target_title) || target_title.contains(&ct) {
                score += 35;
            }
            if !target_artist.is_empty() {
                let first_artist = target_artist.split_whitespace().next().unwrap_or("");
                if ca.contains(&target_artist) || target_artist.contains(&ca) {
                    score += 40;
                } else if !first_artist.is_empty() && ca.contains(first_artist) {
                    score += 20;
                }
            }
            if target_secs > 0
                && let Some(cand_secs) = parse_duration_secs(&c.duration)
            {
                let diff = target_secs.abs_diff(cand_secs);
                if diff <= 5 {
                    score += 25;
                } else if diff <= 15 {
                    score += 10;
                } else if diff > 60 {
                    score -= 15;
                }
            }
            score
        })
}

/// Matches a list of Spotify tracks against YouTube Music and optionally creates a YTM playlist.
pub fn sync_tracks_to_ytm(
    client: &Client,
    playlist_title: &str,
    tracks: &[SpotifyTrack],
    save_to_ytm_playlist: bool,
) -> Result<SpotifySyncResult, String> {
    let total_count = tracks.len().min(MAX_SYNC_TRACKS);
    let mut matched = Vec::with_capacity(total_count);

    for sp in tracks.iter().take(MAX_SYNC_TRACKS) {
        let query = if sp.artists.is_empty() {
            sp.title.clone()
        } else {
            format!("{} {}", sp.title, sp.artists)
        };
        if let Ok(results) = client.search(&query, Filter::Songs)
            && let Some(best) = pick_best_ytm_match(sp, results)
        {
            matched.push(best);
        }
    }

    let mut playlist_id = String::new();
    if save_to_ytm_playlist && !matched.is_empty() {
        let title = if playlist_title.trim().is_empty() {
            "Spotify Sync"
        } else {
            playlist_title.trim()
        };
        let first_id = matched[0].video_id.clone();
        playlist_id = client
            .create_playlist(title, Some(&first_id))
            .map_err(|e| format!("Failed to create YouTube Music playlist: {e}"))?;
        for item in matched.iter().skip(1) {
            let _ = client.add_to_playlist(&playlist_id, &item.video_id);
        }
    }

    Ok(SpotifySyncResult {
        playlist_id,
        playlist_title: playlist_title.to_owned(),
        matched_count: matched.len(),
        total_count,
        items: matched,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spotify_urls_and_uris() {
        assert_eq!(
            parse_spotify_target("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=abc"),
            Some(("playlist".to_owned(), "37i9dQZF1DXcBWIGoYBM5M".to_owned()))
        );
        assert_eq!(
            parse_spotify_target("https://open.spotify.com/intl-vi/album/4aawyAB9vmqN3uQ7FjRGTy"),
            Some(("album".to_owned(), "4aawyAB9vmqN3uQ7FjRGTy".to_owned()))
        );
        assert_eq!(
            parse_spotify_target("spotify:track:4cOdK2wGLETKBW3PvgPWqT"),
            Some(("track".to_owned(), "4cOdK2wGLETKBW3PvgPWqT".to_owned()))
        );
        assert_eq!(
            parse_spotify_target("37i9dQZF1DXcBWIGoYBM5M"),
            Some(("playlist".to_owned(), "37i9dQZF1DXcBWIGoYBM5M".to_owned()))
        );
        assert_eq!(
            parse_spotify_target("https://open.spotify.com/collection/tracks"),
            Some(("liked".to_owned(), "liked".to_owned()))
        );
        assert_eq!(
            parse_spotify_target("liked"),
            Some(("liked".to_owned(), "liked".to_owned()))
        );
        assert_eq!(parse_spotify_target("https://example.com/nope"), None);
    }

    #[test]
    fn extracts_sp_dc_from_cookie_header() {
        let cookie = "Cookie: sp_t=abc; sp_dc=AQBxyz123456; sp_key=999";
        assert_eq!(extract_sp_dc(cookie), Some("AQBxyz123456".to_owned()));
        assert_eq!(
            extract_sp_dc("sp_dc=AQDirectToken"),
            Some("AQDirectToken".to_owned())
        );
        assert_eq!(
            extract_sp_dc("raw_sp_dc_value"),
            Some("raw_sp_dc_value".to_owned())
        );
        assert_eq!(extract_sp_dc("Bearer abc123"), None);
    }

    #[test]
    fn totp_matches_pc_reference() {
        assert_eq!(totp(FALLBACK_SECRET.1, 1_699_999_980), "371599");
        assert_eq!(totp(FALLBACK_SECRET.1, 1_700_000_009), "371599");
    }

    #[test]
    fn chunk_url_maps_match_pc_reference() {
        let js = r#"x={1:"a",2:"b"};y={1:"0123abcd",2:"deadbeef"};"#;
        assert_eq!(
            chunk_urls(js),
            vec![format!("{CDN}a.0123abcd.js"), format!("{CDN}b.deadbeef.js")]
        );
    }

    #[test]
    #[ignore]
    fn live_spotify_pathfinder_public_playlist() {
        let http = HttpClient::builder().build().unwrap();
        let mut session = SpotifySession::connect(&http, None, true).expect("connect anonymous");
        let pl = fetch_pathfinder_playlist(&http, &mut session, "37i9dQZF1DXcBWIGoYBM5M")
            .expect("fetch Today's Top Hits");
        println!(
            "LIVE OK: '{}' ({} tracks), first: {} — {}",
            pl.title,
            pl.tracks.len(),
            pl.tracks[0].title,
            pl.tracks[0].artists
        );
        assert!(pl.tracks.len() > 10);
    }
}
