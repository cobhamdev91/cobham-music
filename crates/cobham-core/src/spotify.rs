//! Spotify account connection, playlist/album/track import, and YouTube Music matching/sync engine.
//!
//! Supports two frictionless modes:
//! 1. **Connected Spotify account** (via WebView `sp_dc` cookie or Bearer token) for profile,
//!    personal/private playlists, and Liked Songs.
//! 2. **Zero-login public link import** (`open.spotify.com/playlist|album|track/...`) via
//!    Spotify's embed metadata payload (`__NEXT_DATA__`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::{Client, Filter, HttpClient, Item};

const WEB_UA: &str = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Mobile Safari/537.36";
const MAX_SYNC_TRACKS: usize = 50;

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

/// Parses a Spotify URL, URI, or shorthand (`"liked"`) into `(kind, id)`.
pub fn parse_spotify_target(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("liked") {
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

    None
}

fn extract_sp_dc(cred: &str) -> Option<String> {
    let trimmed = cred.trim();
    if trimmed.is_empty() {
        return None;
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
    }
    // Heuristic: raw sp_dc tokens typically start with "AQ"
    if trimmed.starts_with("AQ") && !trimmed.contains(' ') {
        return Some(trimmed.to_owned());
    }
    None
}

fn resolve_access_token(http: &HttpClient, cred: &str) -> Result<String, String> {
    let trimmed = cred.trim();
    if trimmed.is_empty() {
        return Err("Spotify session is empty".to_owned());
    }
    if let Some(bearer) = trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
    {
        return Ok(bearer.trim().to_owned());
    }
    if let Some(sp_dc) = extract_sp_dc(trimmed) {
        let resp = http
            .get(
                "https://open.spotify.com/get_access_token?reason=transport&productType=web_player",
            )
            .header("User-Agent", WEB_UA)
            .header("Cookie", format!("sp_dc={sp_dc}"))
            .header("Accept", "application/json")
            .send()
            .map_err(|e| format!("Spotify auth network error: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Spotify session rejected (HTTP {})", resp.status()));
        }
        let body: Value = resp
            .json()
            .map_err(|e| format!("Invalid Spotify token response: {e}"))?;
        let token = body
            .get("accessToken")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let is_anon = body
            .get("isAnonymous")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if token.is_empty() || is_anon {
            return Err("Spotify cookie expired or anonymous; please sign in again".to_owned());
        }
        return Ok(token.to_owned());
    }
    // Otherwise treat raw string as a direct OAuth access token
    Ok(trimmed.to_owned())
}

fn spotify_api_get(http: &HttpClient, token: &str, url: &str) -> Result<Value, String> {
    let resp = http
        .get(url)
        .header("Authorization", format!("Bearer {token}"))
        .header("User-Agent", WEB_UA)
        .header("Accept", "application/json")
        .send()
        .map_err(|e| format!("Spotify API error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Spotify API returned HTTP {}", resp.status()));
    }
    resp.json()
        .map_err(|e| format!("Spotify JSON decode error: {e}"))
}

pub fn fetch_profile(http: &HttpClient, cred: &str) -> Result<SpotifyProfile, String> {
    let token = resolve_access_token(http, cred)?;
    let v = spotify_api_get(http, &token, "https://api.spotify.com/v1/me")?;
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
    Ok(SpotifyProfile {
        id,
        name,
        email,
        avatar,
    })
}

pub fn fetch_user_playlists(
    http: &HttpClient,
    cred: &str,
) -> Result<Vec<SpotifyCollection>, String> {
    let token = resolve_access_token(http, cred)?;
    let mut out = Vec::new();

    // Include Liked Songs shortcut at top
    if let Ok(liked_meta) =
        spotify_api_get(http, &token, "https://api.spotify.com/v1/me/tracks?limit=1")
    {
        let total = liked_meta.get("total").and_then(Value::as_u64).unwrap_or(0) as usize;
        if total > 0 {
            out.push(SpotifyCollection {
                id: "liked".to_owned(),
                kind: "liked".to_owned(),
                title: "Liked Songs (Spotify)".to_owned(),
                owner: "Spotify".to_owned(),
                cover: String::new(),
                track_count: total,
            });
        }
    }

    let v = spotify_api_get(
        http,
        &token,
        "https://api.spotify.com/v1/me/playlists?limit=50",
    )?;
    if let Some(items) = v.get("items").and_then(Value::as_array) {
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
                .get("tracks")
                .and_then(|t| t.get("total"))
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

    Ok(out)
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

fn fetch_embed_tracks(
    http: &HttpClient,
    kind: &str,
    id: &str,
) -> Result<SpotifyPlaylistTracks, String> {
    let url = format!("https://open.spotify.com/embed/{kind}/{id}");
    let html = http
        .get(&url)
        .header("User-Agent", WEB_UA)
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
/// Uses authenticated Spotify Web API when `cred` is provided and falls back to public embed parsing.
pub fn import_collection(
    http: &HttpClient,
    url_or_id: &str,
    cred: &str,
) -> Result<SpotifyPlaylistTracks, String> {
    let (kind, id) = parse_spotify_target(url_or_id).ok_or_else(|| {
        "Invalid Spotify URL (expected playlist, album, or track link)".to_owned()
    })?;

    if let Ok(token) = resolve_access_token(http, cred) {
        if kind == "liked" {
            let v = spotify_api_get(
                http,
                &token,
                "https://api.spotify.com/v1/me/tracks?limit=50",
            )?;
            let tracks = v
                .get("items")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|row| row.get("track"))
                        .filter_map(|t| parse_api_track_obj(t, "", ""))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            return Ok(SpotifyPlaylistTracks {
                id: "liked".to_owned(),
                kind: "liked".to_owned(),
                title: "Liked Songs (Spotify)".to_owned(),
                cover: tracks.first().map(|t| t.cover.clone()).unwrap_or_default(),
                tracks,
            });
        }

        let api_url = match kind.as_str() {
            "playlist" => format!("https://api.spotify.com/v1/playlists/{id}"),
            "album" => format!("https://api.spotify.com/v1/albums/{id}"),
            "track" => format!("https://api.spotify.com/v1/tracks/{id}"),
            _ => String::new(),
        };
        if !api_url.is_empty()
            && let Ok(v) = spotify_api_get(http, &token, &api_url)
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
                "playlist" => {
                    if let Some(arr) = v.pointer("/tracks/items").and_then(Value::as_array) {
                        for row in arr {
                            if let Some(t_obj) = row.get("track")
                                && let Some(t) = parse_api_track_obj(t_obj, &cover, "")
                            {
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

    if kind == "liked" {
        return Err("Sign in to Spotify to sync your Liked Songs".to_owned());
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
            parse_spotify_target("liked"),
            Some(("liked".to_owned(), "liked".to_owned()))
        );
        assert_eq!(parse_spotify_target("https://example.com/nope"), None);
    }

    #[test]
    fn extracts_sp_dc_from_cookie_header() {
        let cookie = "sp_t=abc; sp_dc=AQBxyz123456; sp_key=999";
        assert_eq!(extract_sp_dc(cookie), Some("AQBxyz123456".to_owned()));
        assert_eq!(
            extract_sp_dc("AQDirectToken"),
            Some("AQDirectToken".to_owned())
        );
        assert_eq!(extract_sp_dc("BQOAuthToken"), None);
    }
}
