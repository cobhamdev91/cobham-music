//! YouTube Music's InnerTube API: the JSON API music.youtube.com itself uses.

mod parse;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use sha1::{Digest, Sha1};

use crate::error::ApiError;
use crate::lyrics::{self, LyricsData};
pub use parse::{
    AccountInfo, ArtistInfo, ArtistPage, Feed, Item, Kind, Lyrics, Mood, MoodGroup, Shelf,
    ShelfStyle, sized_thumbnail, ytimg_max,
};
pub type HttpClient = reqwest::blocking::Client;

const ORIGIN: &str = "https://music.youtube.com";
const YOUTUBE_ORIGIN: &str = "https://www.youtube.com";
const CLIENT_NAME: &str = "WEB_REMIX";
const CLIENT_VERSION: &str = "1.20241127.01.00";
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0";

/// What a search should return, matching the website's filter chips.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Filter {
    #[default]
    Songs,
    Videos,
    Albums,
    Artists,
    Playlists,
}

impl Filter {
    pub const ALL: [Filter; 5] = [
        Self::Songs,
        Self::Videos,
        Self::Albums,
        Self::Artists,
        Self::Playlists,
    ];

    fn params(self) -> &'static str {
        match self {
            Self::Songs => "EgWKAQIIAWoKEAkQBRAKEAMQBA==",
            Self::Videos => "EgWKAQIQAWoKEAkQChAFEAMQBA==",
            Self::Albums => "EgWKAQIYAWoKEAkQChAFEAMQBA==",
            Self::Artists => "EgWKAQIgAWoKEAkQChAFEAMQBA==",
            Self::Playlists => "EgeKAQQoAEABagoQAxAEEAoQCRAF",
        }
    }
}

/// A page opened from a result: album, artist or playlist.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Page {
    pub title: String,
    #[serde(default)]
    pub save_id: String,
    pub items: Vec<Item>,
}

/// Track context loaded for the Now Playing views (right panel & fullscreen).
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct TrackDetails {
    pub artist: Option<ArtistInfo>,
    pub lyrics: Option<LyricsData>,
    pub liked: Option<bool>,
}

fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn list_id(id: &str) -> &str {
    id.strip_prefix("VL").unwrap_or(id)
}

/// Cheap to clone; share it with worker threads.
#[derive(Clone)]
pub struct Client {
    http: reqwest::blocking::Client,
    cookie: String,
    hl: String,
    gl: String,
}

impl Client {
    pub fn with_lang(cookie: &str, hl: &'static str) -> Self {
        let http = Self::build_http_client();
        Self::with_http_and_lang(http, cookie, hl)
    }

    /// Creates a client reusing a caller-owned pooled `reqwest::blocking::Client`
    /// (preserves HTTP/2 & TLS keep-alive across repeated FFI calls).
    pub fn with_http_and_lang(
        http: reqwest::blocking::Client,
        cookie: &str,
        hl: &'static str,
    ) -> Self {
        Self::with_http_locale(http, cookie, hl, "")
    }

    /// Creates a client with explicit InnerTube UI language (`hl`) and content country (`gl`).
    pub fn with_http_locale(
        http: reqwest::blocking::Client,
        cookie: &str,
        hl: &str,
        gl: &str,
    ) -> Self {
        Self {
            http,
            cookie: cookie.trim().to_owned(),
            hl: if hl.trim().is_empty() {
                "en".to_owned()
            } else {
                hl.trim().to_owned()
            },
            gl: gl.trim().to_ascii_uppercase(),
        }
    }

    pub fn build_http_client() -> reqwest::blocking::Client {
        reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent(USER_AGENT)
            .gzip(true)
            .build()
            .expect("http client")
    }

    fn sapisid(&self) -> Option<&str> {
        self.cookie.split(';').find_map(|part| {
            let (k, v) = part.trim().split_once('=')?;
            matches!(k, "__Secure-3PAPISID" | "SAPISID").then_some(v)
        })
    }

    pub fn signed_in(&self) -> bool {
        self.sapisid().is_some()
    }

    /// `SAPISIDHASH <ts>_<sha1(ts SAPISID origin)>`, which cookie-authenticated
    /// requests must carry.
    fn auth_header(&self, origin: &str) -> Option<String> {
        let sid = self.sapisid()?;
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        let hash = Sha1::digest(format!("{ts} {sid} {origin}"));
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        Some(format!("SAPISIDHASH {ts}_{hex}"))
    }

    fn call_with_query(
        &self,
        endpoint: &str,
        extra_query: Option<(&str, &str)>,
        body: Value,
    ) -> Result<Value, ApiError> {
        self.call_origin(
            ORIGIN,
            CLIENT_NAME,
            CLIENT_VERSION,
            endpoint,
            extra_query,
            body,
        )
    }

    fn call_origin(
        &self,
        origin: &str,
        client_name: &str,
        client_version: &str,
        endpoint: &str,
        extra_query: Option<(&str, &str)>,
        mut body: Value,
    ) -> Result<Value, ApiError> {
        let mut client_ctx = json!({
            "clientName": client_name,
            "clientVersion": client_version,
            "hl": self.hl
        });
        if !self.gl.is_empty() {
            client_ctx["gl"] = json!(self.gl);
        }
        body["context"] = json!({
            "client": client_ctx,
            "user": {},
        });
        let mut req = self
            .http
            .post(format!("{origin}/youtubei/v1/{endpoint}?prettyPrint=false"))
            .header("Origin", origin)
            .header("X-Origin", origin)
            .header("Referer", format!("{origin}/"));
        if let Some((k, v)) = extra_query {
            req = req.query(&[(k, v)]);
        }
        req = req.json(&body);
        if !self.cookie.is_empty() {
            req = req.header("Cookie", &self.cookie);
            if let Some(auth) = self.auth_header(origin) {
                req = req
                    .header("Authorization", auth)
                    .header("X-Goog-AuthUser", "0");
            }
        }
        let resp = req.send().map_err(|e| ApiError::Network {
            endpoint: endpoint.to_owned(),
            detail: e.to_string(),
        })?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().unwrap_or_default();
            return Err(ApiError::HttpStatus {
                endpoint: endpoint.to_owned(),
                status: status.as_u16(),
                detail: text.chars().take(180).collect(),
            });
        }
        resp.json().map_err(|e| ApiError::Parse {
            endpoint: endpoint.to_owned(),
            detail: e.to_string(),
        })
    }

    fn call(&self, endpoint: &str, body: Value) -> Result<Value, ApiError> {
        self.call_with_query(endpoint, None, body)
    }

    pub fn search(&self, query: &str, filter: Filter) -> Result<Vec<Item>, ApiError> {
        let root = self.call(
            "search",
            json!({ "query": query, "params": filter.params() }),
        )?;
        Ok(parse::list_items(&root))
    }

    /// Returns autocomplete search suggestions for `query`.
    pub fn search_suggestions(&self, query: &str) -> Result<Vec<String>, ApiError> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let root = self.call("music/get_search_suggestions", json!({ "input": trimmed }))?;
        Ok(parse::search_suggestions(&root))
    }

    /// Opens an album (`MPREb_…`), artist (`UC…`) or playlist (`VL…`) and
    /// returns its playable rows (following up to 4 continuation pages for large playlists).
    pub fn browse(&self, browse_id: &str) -> Result<Page, ApiError> {
        if !is_valid_id(browse_id) {
            return Err(ApiError::InvalidId);
        }
        let root = self.call("browse", json!({ "browseId": browse_id }))?;
        let header = parse::page_header(&root);
        let is_album = browse_id.starts_with("MPRE");
        let is_playlist = browse_id.starts_with("VL") || browse_id == "LM";

        let mut items: Vec<Item> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut append_from = |node: &Value| -> usize {
            let mut added = 0;
            for mut it in parse::list_items(node).into_iter().filter(Item::playable) {
                if !seen.insert(it.video_id.clone()) {
                    continue;
                }
                if it.artists.is_empty() {
                    it.artists.clone_from(&header.artist);
                }
                if it.artist_id.is_empty() {
                    it.artist_id.clone_from(&header.artist_id);
                }
                if it.thumbnail.is_empty() {
                    it.thumbnail.clone_from(&header.thumbnail);
                    if is_album {
                        it.album.clone_from(&header.title);
                    }
                }
                items.push(it);
                added += 1;
            }
            added
        };

        append_from(&root);

        if is_playlist {
            let mut next_tok = parse::continuation_token(&root);
            for _ in 0..4 {
                let Some(tok) = next_tok.take() else {
                    break;
                };
                match self.call_with_query(
                    "browse",
                    Some(("continuation", tok.as_str())),
                    json!({}),
                ) {
                    Ok(cont_root) => {
                        if append_from(&cont_root) == 0 {
                            break;
                        }
                        next_tok = parse::continuation_token(&cont_root);
                    }
                    Err(_) => break,
                }
            }
        }

        let save_id = if !header.save_id.is_empty() {
            header.save_id
        } else if is_playlist {
            list_id(browse_id).to_owned()
        } else {
            String::new()
        };

        Ok(Page {
            title: header.title,
            save_id,
            items,
        })
    }

    /// YouTube's "Up next" radio seeded by a song.
    pub fn radio(&self, video_id: &str) -> Result<Vec<Item>, ApiError> {
        if !is_valid_id(video_id) {
            return Err(ApiError::InvalidId);
        }
        let root = self.call(
            "next",
            json!({ "videoId": video_id, "playlistId": format!("RDAMVM{video_id}"), "isAudioOnly": true }),
        )?;
        Ok(parse::panel_items(&root))
    }

    pub fn liked_songs(&self) -> Result<Page, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        self.browse("VLLM")
    }

    /// Loads the Home music feed (`FEmusic_home`), optionally filtered by a mood chip.
    /// When signed out and Home has only a couple of shelves, appends Explore's
    /// visual shelves so the landing page feels populated right away.
    pub fn home(&self, mood_params: Option<&str>) -> Result<Feed, ApiError> {
        let mut body = json!({ "browseId": "FEmusic_home" });
        if let Some(params) = mood_params
            && !params.is_empty()
        {
            body["params"] = json!(params);
        }
        let root = self.call("browse", body)?;
        let mut feed = parse::feed(&root);
        if mood_params.is_none()
            && !self.signed_in()
            && feed.shelves.len() <= 2
            && let Ok(ex) = self.explore()
        {
            for sh in ex.shelves {
                if !feed.shelves.iter().any(|s| s.title == sh.title) {
                    feed.shelves.push(sh);
                }
            }
        }
        Ok(feed)
    }

    /// Loads the Explore feed (`FEmusic_explore`: Trending, New music videos…).
    pub fn explore(&self) -> Result<Feed, ApiError> {
        let root = self.call("browse", json!({ "browseId": "FEmusic_explore" }))?;
        Ok(parse::feed(&root))
    }

    /// Loads Moods & Genres tile groups (`FEmusic_moods_and_genres`).
    pub fn moods(&self) -> Result<Vec<MoodGroup>, ApiError> {
        let root = self.call("browse", json!({ "browseId": "FEmusic_moods_and_genres" }))?;
        Ok(parse::moods(&root))
    }

    /// Loads a Mood or Genre category feed (`FEmusic_moods_and_genres_category`).
    pub fn mood_category(&self, params: &str) -> Result<Feed, ApiError> {
        if params.trim().is_empty() {
            return Err(ApiError::InvalidId);
        }
        let root = self.call(
            "browse",
            json!({ "browseId": "FEmusic_moods_and_genres_category", "params": params }),
        )?;
        Ok(parse::feed(&root))
    }

    /// Loads the signed-in user's saved/created playlists for the sidebar.
    pub fn library_playlists(&self) -> Result<Vec<Item>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let root = self.call("browse", json!({ "browseId": "FEmusic_liked_playlists" }))?;
        Ok(parse::library_playlists(&root))
    }

    /// Loads the signed-in user's saved albums (`FEmusic_liked_albums`).
    pub fn library_albums(&self) -> Result<Vec<Item>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let root = self.call("browse", json!({ "browseId": "FEmusic_liked_albums" }))?;
        Ok(parse::library_items(&root))
    }

    /// Loads the signed-in user's subscribed/library artists.
    pub fn library_artists(&self) -> Result<Vec<Item>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let root = self.call(
            "browse",
            json!({ "browseId": "FEmusic_library_corpus_track_artists" }),
        )?;
        Ok(parse::library_items(&root))
    }

    /// Loads the signed-in user's saved podcasts (`FEmusic_liked_podcasts`).
    pub fn library_podcasts(&self) -> Result<Vec<Item>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let root = self.call("browse", json!({ "browseId": "FEmusic_liked_podcasts" }))?;
        Ok(parse::library_items(&root))
    }

    /// Loads the signed-in user's privately uploaded songs (`FEmusic_library_privately_owned_tracks`).
    pub fn uploads(&self) -> Result<Vec<Item>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let root = self.call(
            "browse",
            json!({ "browseId": "FEmusic_library_privately_owned_tracks" }),
        )?;
        Ok(parse::list_items(&root)
            .into_iter()
            .filter(Item::playable)
            .collect())
    }

    /// Loads the signed-in user's recently played songs (`FEmusic_history`).
    pub fn history(&self) -> Result<Vec<Item>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let root = self.call("browse", json!({ "browseId": "FEmusic_history" }))?;
        Ok(parse::list_items(&root)
            .into_iter()
            .filter(Item::playable)
            .collect())
    }

    /// Loads the signed-in account's display name, handle and avatar.
    pub fn account(&self) -> Result<Option<AccountInfo>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let root = self.call("account/account_menu", json!({}))?;
        Ok(parse::account_info(&root))
    }

    /// Fetches artist details, synced lyrics (local cache -> LRCLIB -> YouTube Music fallback),
    /// and like status for the Now Playing views. Non-fatal sub-requests degrade gracefully.
    pub fn track_details(&self, item: &Item) -> TrackDetails {
        let mut details = TrackDetails::default();
        let dur_secs = lyrics::parse_duration_secs(&item.duration);

        // Check local disk cache before querying LRCLIB over the network.
        let cached = lyrics::load_cached(&item.video_id);
        let mut synced = cached
            .clone()
            .or_else(|| lyrics::fetch_lrclib(&self.http, &item.title, &item.artists, dur_secs));

        if is_valid_id(&item.video_id)
            && let Ok(next_root) = self.call(
                "next",
                json!({ "videoId": item.video_id, "isAudioOnly": true }),
            )
        {
            let extras = parse::track_extras(&next_root);
            details.liked = extras.liked;
            if synced.is_none()
                && let Some(lyrics_id) = extras.lyrics_browse_id
                && is_valid_id(&lyrics_id)
                && let Ok(lyr_root) = self.call("browse", json!({ "browseId": lyrics_id }))
                && let Some(yt_lyr) = parse::lyrics(&lyr_root)
            {
                synced = Some(LyricsData::from_plain(yt_lyr));
            }
        }
        if cached.is_none()
            && let Some(ref lyr) = synced
        {
            lyrics::save_cached(&item.video_id, lyr);
        }
        details.lyrics = synced;

        if is_valid_id(&item.artist_id)
            && let Ok(art_root) = self.call("browse", json!({ "browseId": item.artist_id }))
        {
            let mut info = parse::artist_info(&art_root);
            if !info.name.is_empty() {
                info.artist_id.clone_from(&item.artist_id);
                details.artist = Some(info);
            }
        }
        details
    }

    /// Loads a rich Artist profile page (`UC...`) with top songs, albums/singles, and related artists.
    pub fn artist_page(&self, artist_id: &str) -> Result<ArtistPage, ApiError> {
        if !is_valid_id(artist_id) {
            return Err(ApiError::InvalidId);
        }
        let root = self.call("browse", json!({ "browseId": artist_id }))?;
        Ok(parse::artist_page(artist_id, &root))
    }

    /// Loads the "Related" shelves (similar songs, recommended playlists, similar artists) for `video_id`.
    pub fn related(&self, video_id: &str) -> Result<Vec<Shelf>, ApiError> {
        if !is_valid_id(video_id) {
            return Err(ApiError::InvalidId);
        }
        let next_root = self.call("next", json!({ "videoId": video_id, "isAudioOnly": true }))?;
        let extras = parse::track_extras(&next_root);
        let Some(rel_id) = extras.related_browse_id else {
            return Ok(Vec::new());
        };
        if !is_valid_id(&rel_id) {
            return Ok(Vec::new());
        }
        let rel_root = self.call("browse", json!({ "browseId": rel_id }))?;
        Ok(parse::related_shelves(&rel_root))
    }

    /// Likes or unlikes a song (requires a signed-in cookie).
    pub fn set_like(&self, video_id: &str, like: bool) -> Result<(), ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        if !is_valid_id(video_id) {
            return Err(ApiError::InvalidId);
        }
        let endpoint = if like { "like/like" } else { "like/removelike" };
        self.call(endpoint, json!({ "target": { "videoId": video_id } }))?;
        Ok(())
    }

    fn require_write(&self, endpoint: &str, body: Value) -> Result<Value, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        let value = self.call(endpoint, body)?;
        if value["status"]
            .as_str()
            .is_some_and(|s| !s.contains("SUCCEEDED"))
        {
            return Err(ApiError::Parse {
                endpoint: endpoint.to_owned(),
                detail: "YouTube Music rejected the change".to_owned(),
            });
        }
        Ok(value)
    }

    /// Creates a new private playlist, optionally seeded with an initial `video_id`.
    pub fn create_playlist(&self, title: &str, video_id: Option<&str>) -> Result<String, ApiError> {
        let clean_title: String = title
            .trim()
            .chars()
            .filter(|c| !matches!(c, '<' | '>'))
            .collect();
        if clean_title.is_empty() {
            return Err(ApiError::InvalidId);
        }
        let mut body = json!({
            "title": clean_title,
            "description": "",
            "privacyStatus": "PRIVATE"
        });
        if let Some(vid) = video_id.filter(|v| !v.is_empty()) {
            if !is_valid_id(vid) {
                return Err(ApiError::InvalidId);
            }
            body["videoIds"] = json!([vid]);
        }
        let value = self.require_write("playlist/create", body)?;
        value["playlistId"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| ApiError::Parse {
                endpoint: "playlist/create".to_owned(),
                detail: "Missing playlistId in response".to_owned(),
            })
    }

    /// Updates a user playlist's title and description.
    pub fn edit_playlist_meta(
        &self,
        playlist_id: &str,
        title: &str,
        description: &str,
    ) -> Result<(), ApiError> {
        let pid = list_id(playlist_id);
        if !is_valid_id(pid) || title.trim().is_empty() {
            return Err(ApiError::InvalidId);
        }
        self.require_write(
            "browse/edit_playlist",
            json!({
                "playlistId": pid,
                "actions": [
                    { "action": "ACTION_SET_PLAYLIST_NAME", "playlistName": title.trim() },
                    { "action": "ACTION_SET_PLAYLIST_DESCRIPTION", "playlistDescription": description }
                ]
            }),
        )?;
        Ok(())
    }

    /// Deletes a user-owned playlist.
    pub fn delete_playlist(&self, playlist_id: &str) -> Result<(), ApiError> {
        let pid = list_id(playlist_id);
        if !is_valid_id(pid) {
            return Err(ApiError::InvalidId);
        }
        self.require_write("playlist/delete", json!({ "playlistId": pid }))?;
        Ok(())
    }

    /// Adds `video_id` to `playlist_id` (skipping duplicates safely).
    pub fn add_to_playlist(&self, playlist_id: &str, video_id: &str) -> Result<(), ApiError> {
        let pid = list_id(playlist_id);
        if !is_valid_id(pid) || !is_valid_id(video_id) {
            return Err(ApiError::InvalidId);
        }
        self.require_write(
            "browse/edit_playlist",
            json!({
                "playlistId": pid,
                "actions": [{
                    "action": "ACTION_ADD_VIDEO",
                    "addedVideoId": video_id,
                    "dedupeOption": "DEDUPE_OPTION_DROP_DUPLICATE"
                }]
            }),
        )?;
        Ok(())
    }

    /// Removes `video_id` (and optional `set_video_id`) from `playlist_id`.
    pub fn remove_from_playlist(
        &self,
        playlist_id: &str,
        video_id: &str,
        set_video_id: &str,
    ) -> Result<(), ApiError> {
        let pid = list_id(playlist_id);
        if !is_valid_id(pid) || !is_valid_id(video_id) {
            return Err(ApiError::InvalidId);
        }
        let action = if set_video_id.is_empty() {
            json!({ "action": "ACTION_REMOVE_VIDEO_BY_VIDEO_ID", "removedVideoId": video_id })
        } else {
            json!({ "action": "ACTION_REMOVE_VIDEO", "removedVideoId": video_id, "setVideoId": set_video_id })
        };
        self.require_write(
            "browse/edit_playlist",
            json!({ "playlistId": pid, "actions": [action] }),
        )?;
        Ok(())
    }

    /// Returns IDs of the signed-in user's playlists that currently contain `video_id`.
    pub fn playlists_with_video(&self, video_id: &str) -> Result<Vec<String>, ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        if !is_valid_id(video_id) {
            return Err(ApiError::InvalidId);
        }
        let value = self.call_origin(
            YOUTUBE_ORIGIN,
            "WEB",
            "2.20250301.00.00",
            "playlist/get_add_to_playlist",
            None,
            json!({ "videoIds": [video_id], "excludeWatchLater": true }),
        )?;
        Ok(parse::playlists_holding(&value))
    }

    /// Subscribes or unsubscribes to an artist channel (`UC...`).
    pub fn set_subscribed(&self, channel_id: &str, subscribe: bool) -> Result<(), ApiError> {
        if !is_valid_id(channel_id) {
            return Err(ApiError::InvalidId);
        }
        let endpoint = if subscribe {
            "subscription/subscribe"
        } else {
            "subscription/unsubscribe"
        };
        self.require_write(endpoint, json!({ "channelIds": [channel_id] }))?;
        Ok(())
    }

    /// Saves or removes an album (`MPRE...` or `OLAK...`) or playlist (`VL...` / `PL...`).
    pub fn save_collection(&self, browse_or_playlist_id: &str, save: bool) -> Result<(), ApiError> {
        if !self.signed_in() {
            return Err(ApiError::NotSignedIn);
        }
        if !is_valid_id(browse_or_playlist_id) {
            return Err(ApiError::InvalidId);
        }
        let target_id = if browse_or_playlist_id.starts_with("MPRE") {
            let page = self.browse(browse_or_playlist_id)?;
            if page.save_id.is_empty() {
                return Err(ApiError::Parse {
                    endpoint: "browse".to_owned(),
                    detail: "Album has no saveable playlist ID".to_owned(),
                });
            }
            page.save_id
        } else {
            list_id(browse_or_playlist_id).to_owned()
        };
        let endpoint = if save { "like/like" } else { "like/removelike" };
        self.call(endpoint, json!({ "target": { "playlistId": target_id } }))?;
        Ok(())
    }
}
