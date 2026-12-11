//! YouTube Music's InnerTube API: the JSON API music.youtube.com itself uses.

mod parse;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, Result, bail};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};

pub use parse::{Item, Kind};

const ORIGIN: &str = "https://music.youtube.com";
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

    pub fn label(self) -> &'static str {
        match self {
            Self::Songs => "Songs",
            Self::Videos => "Videos",
            Self::Albums => "Albums",
            Self::Artists => "Artists",
            Self::Playlists => "Playlists",
        }
    }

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
pub struct Page {
    pub title: String,
    pub items: Vec<Item>,
}

/// Cheap to clone; share it with worker threads.
#[derive(Clone)]
pub struct Client {
    http: reqwest::blocking::Client,
    cookie: String,
}

impl Client {
    pub fn new(cookie: &str) -> Self {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent(USER_AGENT)
            .gzip(true)
            .build()
            .expect("http client");
        Self {
            http,
            cookie: cookie.trim().to_owned(),
        }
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
    fn auth_header(&self) -> Option<String> {
        let sid = self.sapisid()?;
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        let hash = Sha1::digest(format!("{ts} {sid} {ORIGIN}"));
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        Some(format!("SAPISIDHASH {ts}_{hex}"))
    }

    fn call(&self, endpoint: &str, mut body: Value) -> Result<Value> {
        body["context"] = json!({
            "client": { "clientName": CLIENT_NAME, "clientVersion": CLIENT_VERSION, "hl": "en" },
            "user": {},
        });
        let mut req = self
            .http
            .post(format!("{ORIGIN}/youtubei/v1/{endpoint}?prettyPrint=false"))
            .header("Origin", ORIGIN)
            .header("X-Origin", ORIGIN)
            .header("Referer", format!("{ORIGIN}/"))
            .json(&body);
        if !self.cookie.is_empty() {
            req = req.header("Cookie", &self.cookie);
            if let Some(auth) = self.auth_header() {
                req = req
                    .header("Authorization", auth)
                    .header("X-Goog-AuthUser", "0");
            }
        }
        let resp = req
            .send()
            .with_context(|| format!("request to {endpoint} failed"))?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().unwrap_or_default();
            bail!(
                "{endpoint}: HTTP {status}: {}",
                text.chars().take(200).collect::<String>()
            );
        }
        Ok(resp.json()?)
    }

    pub fn search(&self, query: &str, filter: Filter) -> Result<Vec<Item>> {
        let root = self.call(
            "search",
            json!({ "query": query, "params": filter.params() }),
        )?;
        Ok(parse::list_items(&root))
    }

    /// Opens an album (`MPREb_…`), artist (`UC…`) or playlist (`VL…`) and
    /// returns its playable rows (for artists: the top songs).
    pub fn browse(&self, browse_id: &str) -> Result<Page> {
        let root = self.call("browse", json!({ "browseId": browse_id }))?;
        let header = parse::page_header(&root);
        let is_album = browse_id.starts_with("MPRE");
        let items = parse::list_items(&root)
            .into_iter()
            .filter(Item::playable)
            .map(|mut it| {
                // Album rows carry no artist or artwork of their own.
                if it.artists.is_empty() {
                    it.artists.clone_from(&header.artist);
                }
                if it.thumbnail.is_empty() {
                    it.thumbnail.clone_from(&header.thumbnail);
                    if is_album {
                        it.album.clone_from(&header.title);
                    }
                }
                it
            })
            .collect();
        Ok(Page {
            title: header.title,
            items,
        })
    }

    /// YouTube's "Up next" radio seeded by a song.
    pub fn radio(&self, video_id: &str) -> Result<Vec<Item>> {
        let root = self.call(
            "next",
            json!({ "videoId": video_id, "playlistId": format!("RDAMVM{video_id}"), "isAudioOnly": true }),
        )?;
        Ok(parse::panel_items(&root))
    }

    pub fn liked_songs(&self) -> Result<Page> {
        if !self.signed_in() {
            bail!("Not signed in. Paste your music.youtube.com cookie in Settings.");
        }
        let mut page = self.browse("VLLM")?;
        page.title = "Liked songs".into();
        Ok(page)
    }
}
