//! Turning InnerTube's deeply nested JSON into flat [`Item`]s.
//!
//! The responses change shape often, so instead of fixed paths to the lists
//! we walk the whole tree looking for the row renderers we know.

use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Song,
    Video,
    Album,
    Artist,
    Playlist,
}

/// One row of a list: something to play (song/video) or open (album/artist/playlist).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub title: String,
    pub artists: String,
    pub album: String,
    pub duration: String,
    pub subtitle: String,
    pub thumbnail: String,
    pub video_id: String,
    pub browse_id: String,
}

impl Item {
    pub fn playable(&self) -> bool {
        !self.video_id.is_empty()
    }
}

// ---- small JSON helpers -----------------------------------------------------

fn s(v: &Value, ptr: &str) -> String {
    v.pointer(ptr)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Depth-first walk; `f` returns false to skip an object's children.
fn walk<'a>(v: &'a Value, f: &mut impl FnMut(&'a serde_json::Map<String, Value>) -> bool) {
    match v {
        Value::Object(m) => {
            if f(m) {
                for c in m.values() {
                    walk(c, f);
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|c| walk(c, f)),
        _ => {}
    }
}

fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let mut found = None;
    walk(v, &mut |m| {
        if found.is_some() {
            return false;
        }
        if let Some(x) = m.get(key) {
            found = Some(x);
            return false;
        }
        true
    });
    found
}

struct Run {
    text: String,
    page_type: String,
}

/// Decodes HTML character references. YouTube sometimes sends numeric ones
/// without the closing `;` ("S&#417n"), which most decoders leave alone.
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let (decoded, used) = decode_ref(rest);
        match decoded {
            Some(c) => out.push(c),
            None => out.push('&'),
        }
        rest = &rest[used.max(1)..];
    }
    out.push_str(rest);
    out
}

/// `s` starts with '&'. Returns the character and how many bytes it used.
fn decode_ref(s: &str) -> (Option<char>, usize) {
    const NAMED: [(&str, char); 6] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&apos;", '\''),
        ("&nbsp;", '\u{a0}'),
    ];
    if let Some((name, c)) = NAMED.iter().find(|(n, _)| s.starts_with(n)) {
        return (Some(*c), name.len());
    }
    let Some(num) = s.strip_prefix("&#") else {
        return (None, 1);
    };
    let (radix, digits, prefix) = match num.strip_prefix(['x', 'X']) {
        Some(hex) => (16, hex, 3),
        None => (10, num, 2),
    };
    let len = digits.chars().take_while(|c| c.is_digit(radix)).count();
    if len == 0 {
        return (None, 1);
    }
    let c = u32::from_str_radix(&digits[..len], radix)
        .ok()
        .and_then(char::from_u32);
    let semi = usize::from(digits[len..].starts_with(';'));
    (c, prefix + len + semi)
}

fn runs(v: Option<&Value>) -> Vec<Run> {
    let Some(arr) = v.and_then(|v| v.get("runs")).and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .map(|r| Run {
            text: unescape(&s(r, "/text")),
            page_type: s(
                r,
                "/navigationEndpoint/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType",
            ),
        })
        .collect()
}

fn text(v: Option<&Value>) -> String {
    if let Some(t) = v.and_then(|v| v.get("simpleText")).and_then(Value::as_str) {
        return unescape(t);
    }
    runs(v).into_iter().map(|r| r.text).collect()
}

/// The largest thumbnail anywhere under `v`.
fn thumbnail(v: Option<&Value>) -> String {
    let Some(v) = v else { return String::new() };
    let mut url = String::new();
    walk(v, &mut |m| {
        if !url.is_empty() {
            return false;
        }
        if let Some(last) = m
            .get("thumbnails")
            .and_then(Value::as_array)
            .and_then(|a| a.last())
        {
            url = s(last, "/url");
            return false;
        }
        true
    });
    url
}

fn is_duration(t: &str) -> bool {
    let parts: Vec<&str> = t.split(':').collect();
    (2..=3).contains(&parts.len())
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn is_type_label(t: &str) -> bool {
    matches!(
        t,
        "Song"
            | "Video"
            | "Album"
            | "Single"
            | "EP"
            | "Artist"
            | "Playlist"
            | "Episode"
            | "Podcast"
    )
}

/// Splits byline runs ("Artist • Album • 3:12") into artists and album,
/// using the link types where YouTube provides them.
fn split_byline(rs: &[Run]) -> (String, String) {
    let mut artists = Vec::new();
    let mut album = String::new();
    let mut plain = Vec::new();
    for r in rs {
        let t = r.text.trim();
        if t.is_empty() || matches!(t, "•" | "&" | ",") {
            continue;
        }
        match r.page_type.as_str() {
            "MUSIC_PAGE_TYPE_ARTIST" | "MUSIC_PAGE_TYPE_USER_CHANNEL" => artists.push(t.to_owned()),
            "MUSIC_PAGE_TYPE_ALBUM" => album = t.to_owned(),
            _ => plain.push(t),
        }
    }
    if artists.is_empty() {
        // An unlinked artist: the first token that is not a label, count or duration.
        if let Some(p) = plain.into_iter().find(|p| {
            !is_duration(p) && !is_type_label(p) && !p.contains("views") && !p.contains("plays")
        }) {
            artists.push(p.to_owned());
        }
    }
    (artists.join(", "), album)
}

// ---- list rows ----------------------------------------------------------------

/// Every `musicResponsiveListItemRenderer` row (search results, album tracks,
/// playlists, artist top songs) in document order.
pub fn list_items(root: &Value) -> Vec<Item> {
    let mut out = Vec::new();
    walk(
        root,
        &mut |m| match m.get("musicResponsiveListItemRenderer") {
            Some(r) => {
                out.extend(list_item(r));
                false
            }
            None => true,
        },
    );
    out
}

fn list_item(r: &Value) -> Option<Item> {
    let cols = r.get("flexColumns").and_then(Value::as_array)?;
    let col = |i: usize| {
        cols.get(i)
            .and_then(|c| c.pointer("/musicResponsiveListItemFlexColumnRenderer/text"))
    };
    let mut it = Item {
        title: text(col(0)),
        ..Item::default()
    };
    if it.title.is_empty() {
        return None;
    }
    let second: Vec<Run> = (1..cols.len()).flat_map(|i| runs(col(i))).collect();

    it.thumbnail = thumbnail(r.get("thumbnail"));
    it.duration =
        text(r.pointer("/fixedColumns/0/musicResponsiveListItemFixedColumnRenderer/text"));
    if it.duration.is_empty()
        && let Some(d) = second
            .iter()
            .map(|r| r.text.trim())
            .find(|t| is_duration(t))
    {
        it.duration = d.to_owned();
    }
    it.subtitle = second
        .iter()
        .map(|r| r.text.trim())
        .filter(|t| !t.is_empty() && *t != "•")
        .collect::<Vec<_>>()
        .join(" • ");

    it.video_id = s(r, "/playlistItemData/videoId");
    let play = "/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint";
    if it.video_id.is_empty() {
        it.video_id = s(r, &format!("{play}/videoId"));
    }
    it.browse_id = s(r, "/navigationEndpoint/browseEndpoint/browseId");
    let page_type = s(
        r,
        "/navigationEndpoint/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType",
    );

    it.kind = match (it.browse_id.is_empty(), page_type.as_str()) {
        (false, "MUSIC_PAGE_TYPE_ARTIST") => Kind::Artist,
        (false, "MUSIC_PAGE_TYPE_ALBUM") => Kind::Album,
        (false, "MUSIC_PAGE_TYPE_PLAYLIST") => Kind::Playlist,
        _ if !it.video_id.is_empty() => {
            let mvt = s(
                r,
                &format!(
                    "{play}/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType"
                ),
            );
            if mvt == "MUSIC_VIDEO_TYPE_UGC" {
                Kind::Video
            } else {
                Kind::Song
            }
        }
        _ => return None,
    };
    match it.kind {
        Kind::Song | Kind::Video => {
            it.browse_id.clear();
            (it.artists, it.album) = split_byline(&second);
        }
        Kind::Album => {
            it.video_id.clear();
            it.artists = split_byline(&second).0;
        }
        Kind::Artist | Kind::Playlist => it.video_id.clear(),
    }
    Some(it)
}

/// Rows of the "Up next" panel returned by the `next` endpoint.
pub fn panel_items(root: &Value) -> Vec<Item> {
    let mut out = Vec::new();
    walk(root, &mut |m| match m.get("playlistPanelVideoRenderer") {
        Some(r) => {
            let (artists, album) = split_byline(&runs(r.get("longBylineText")));
            let it = Item {
                kind: Kind::Song,
                title: text(r.get("title")),
                artists,
                album,
                duration: text(r.get("lengthText")),
                thumbnail: thumbnail(r.get("thumbnail")),
                video_id: s(r, "/videoId"),
                ..Item::default()
            };
            if it.playable() {
                out.push(it);
            }
            false
        }
        None => true,
    });
    out
}

#[derive(Default)]
pub struct Header {
    pub title: String,
    pub artist: String,
    pub thumbnail: String,
}

/// Title, artist and artwork from the header of a browse page.
pub fn page_header(root: &Value) -> Header {
    const KEYS: [&str; 5] = [
        "musicResponsiveHeaderRenderer",
        "musicImmersiveHeaderRenderer",
        "musicVisualHeaderRenderer",
        "musicDetailHeaderRenderer",
        "musicEditablePlaylistDetailHeaderRenderer",
    ];
    for key in KEYS {
        let Some(h) = find(root, key) else { continue };
        let title = text(h.get("title"));
        if title.is_empty() {
            continue;
        }
        let mut artist = text(h.get("straplineTextOne"));
        if artist.is_empty() {
            artist = split_byline(&runs(h.get("subtitle"))).0;
        }
        return Header {
            title,
            artist,
            thumbnail: thumbnail(h.get("thumbnail")),
        };
    }
    Header::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn artist_run(name: &str) -> Value {
        json!({ "text": name, "navigationEndpoint": { "browseEndpoint": {
            "browseId": "UC1",
            "browseEndpointContextSupportedConfigs": { "browseEndpointContextMusicConfig": {
                "pageType": "MUSIC_PAGE_TYPE_ARTIST" } } } } })
    }

    #[test]
    fn parses_song_row() {
        let root = json!({ "contents": [{ "musicResponsiveListItemRenderer": {
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "S&#417n" }] } } },
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    artist_run("Sơn Tùng M-TP"), { "text": " • " }, { "text": "3:42" }
                ] } } }
            ],
            "playlistItemData": { "videoId": "abc" },
            "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [
                { "url": "small" }, { "url": "big" } ] } } }
        } }] });
        let items = list_items(&root);
        assert_eq!(items.len(), 1);
        let it = &items[0];
        assert_eq!(it.title, "Sơn");
        assert_eq!(it.artists, "Sơn Tùng M-TP");
        assert_eq!(it.duration, "3:42");
        assert_eq!(it.thumbnail, "big");
        assert_eq!(it.kind, Kind::Song);
        assert!(it.playable());
    }

    #[test]
    fn unescapes_entities() {
        assert_eq!(unescape("S&#417n T&#249;ng"), "Sơn Tùng");
        assert_eq!(unescape("A &amp; B &#x41; &#39;x&#39;"), "A & B A 'x'");
        assert_eq!(unescape("Tom & Jerry &#"), "Tom & Jerry &#");
    }

    #[test]
    fn durations() {
        assert!(is_duration("3:12"));
        assert!(is_duration("1:02:03"));
        assert!(!is_duration("3"));
        assert!(!is_duration("a:bc"));
    }
}
