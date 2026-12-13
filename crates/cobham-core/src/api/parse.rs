//! Turning InnerTube's deeply nested JSON into flat domain structs.
//!
//! The responses change shape often, so instead of fixed paths to the lists
//! we walk the whole tree looking for the renderers we know.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Song,
    Video,
    Album,
    Artist,
    Playlist,
}

/// One row of a list: something to play (song/video) or open (album/artist/playlist).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub kind: Kind,
    pub title: String,
    pub artists: String,
    pub artist_id: String,
    pub album: String,
    pub duration: String,
    pub subtitle: String,
    pub thumbnail: String,
    pub video_id: String,
    pub browse_id: String,
    pub set_video_id: String,
    pub explicit: bool,
}

impl Item {
    pub fn playable(&self) -> bool {
        !self.video_id.is_empty()
    }
}

/// Artist details shown in the Now Playing panel's "About the artist" card.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ArtistInfo {
    #[serde(default)]
    pub artist_id: String,
    pub name: String,
    pub banner: String,
    pub monthly_audience: String,
    pub subscribers: String,
    pub description: String,
}

/// Full artist profile page with top songs, albums/singles carousels, and related artists.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ArtistPage {
    pub artist_id: String,
    pub name: String,
    pub banner: String,
    pub monthly_audience: String,
    pub subscribers: String,
    pub description: String,
    #[serde(default)]
    pub subscribed: bool,
    pub top_songs: Vec<Item>,
    pub top_songs_browse_id: String,
    pub shelves: Vec<Shelf>,
}

/// One tile in Moods & Genres (`FEmusic_moods_and_genres`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mood {
    pub title: String,
    pub params: String,
    pub color: u32,
}

/// A titled section of Mood or Genre tiles.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MoodGroup {
    pub title: String,
    pub moods: Vec<Mood>,
}

/// Song lyrics fetched from YouTube Music's lyrics tab.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lyrics {
    pub text: String,
    pub source: String,
}

/// Metadata returned alongside a song's "Up next" response.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackExtras {
    pub lyrics_browse_id: Option<String>,
    pub related_browse_id: Option<String>,
    pub liked: Option<bool>,
}

/// Filter chip shown at the top of the Home feed (e.g. Relax, Focus, Workout).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MoodChip {
    pub title: String,
    pub params: String,
    pub selected: bool,
}

/// Visual presentation of a Home / Explore shelf.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ShelfStyle {
    Songs,
    Cards,
}

/// One titled section on Home or Explore (Quick picks, New & Now, Trending…).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shelf {
    pub title: String,
    pub style: ShelfStyle,
    pub items: Vec<Item>,
}

/// Parsed Home or Explore feed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Feed {
    pub chips: Vec<MoodChip>,
    pub shelves: Vec<Shelf>,
}

/// Signed-in YouTube Music account profile.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub name: String,
    pub handle: String,
    pub avatar: String,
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
    browse_id: String,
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
            browse_id: s(r, "/navigationEndpoint/browseEndpoint/browseId"),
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

/// Requests a specific thumbnail size when the URL uses Google CDN `=wN-hN` or `=sN` sizing.
/// Preserves square-crop flags (`-p` / `-c`) so portrait artist photos are not squished.
pub fn sized_thumbnail(url: &str, w: u32, h: u32) -> String {
    if let Some((prefix, rest)) = url.split_once("=w") {
        let w_len = rest.bytes().take_while(u8::is_ascii_digit).count();
        if let Some(after_w) = rest.get(w_len..).and_then(|r| r.strip_prefix("-h")) {
            let h_len = after_w.bytes().take_while(u8::is_ascii_digit).count();
            if w_len > 0 && h_len > 0 {
                let suffix = &after_w[h_len..];
                return format!("{prefix}=w{w}-h{h}{suffix}");
            }
        }
    }
    if (url.contains("googleusercontent.com") || url.contains("ggpht.com"))
        && let Some(eq_idx) = url.rfind('=')
    {
        let opts = &url[eq_idx + 1..];
        if let Some(after_s) = opts.strip_prefix('s') {
            let digits = after_s.bytes().take_while(u8::is_ascii_digit).count();
            if digits > 0 {
                let crop = opts.split('-').any(|p| p == "c" || p == "p") || w == h;
                let crop_flag = if crop { "-p" } else { "" };
                return format!("{}=w{w}-h{h}{crop_flag}-l90-rj", &url[..eq_idx]);
            }
        }
    }
    url.to_owned()
}

/// Returns the `1280x720` `maxresdefault.jpg` URL for a YouTube video thumbnail on `i.ytimg.com`.
pub fn ytimg_max(url: &str) -> Option<String> {
    let after = url.split_once("i.ytimg.com/vi/")?.1;
    let id = after.split('/').next().filter(|id| !id.is_empty())?;
    Some(format!("https://i.ytimg.com/vi/{id}/maxresdefault.jpg"))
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

struct Byline {
    artists: String,
    artist_id: String,
    album: String,
}

/// Splits byline runs ("Artist • Album • 3:12") into artists, first artist ID, and album.
fn split_byline(rs: &[Run]) -> Byline {
    let mut artists = Vec::new();
    let mut artist_id = String::new();
    let mut album = String::new();
    let mut plain = Vec::new();
    for r in rs {
        let t = r.text.trim();
        if t.is_empty() || matches!(t, "•" | "&" | ",") {
            continue;
        }
        match r.page_type.as_str() {
            "MUSIC_PAGE_TYPE_ARTIST" | "MUSIC_PAGE_TYPE_USER_CHANNEL" => {
                if artist_id.is_empty() && !r.browse_id.is_empty() {
                    artist_id.clone_from(&r.browse_id);
                }
                artists.push(t.to_owned());
            }
            "MUSIC_PAGE_TYPE_ALBUM" => album = t.to_owned(),
            _ => plain.push(t),
        }
    }
    if artists.is_empty()
        && let Some(p) = plain.into_iter().find(|p| {
            !is_duration(p) && !is_type_label(p) && !p.contains("views") && !p.contains("plays")
        })
    {
        artists.push(p.to_owned());
    }
    Byline {
        artists: artists.join(", "),
        artist_id,
        album,
    }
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

fn has_explicit_badge(r: &Value) -> bool {
    for key in ["badges", "subtitleBadges"] {
        if let Some(arr) = r.get(key).and_then(Value::as_array) {
            for b in arr {
                if s(b, "/musicInlineBadgeRenderer/icon/iconType") == "MUSIC_EXPLICIT_BADGE" {
                    return true;
                }
            }
        }
    }
    false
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
    it.set_video_id = s(r, "/playlistItemData/playlistSetVideoId");
    it.explicit = has_explicit_badge(r);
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
        (false, "MUSIC_PAGE_TYPE_PLAYLIST" | "MUSIC_PAGE_TYPE_PODCAST_SHOW_DETAIL_PAGE") => {
            Kind::Playlist
        }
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
    let byline = split_byline(&second);
    match it.kind {
        Kind::Song | Kind::Video => {
            it.browse_id.clear();
            it.artists = byline.artists;
            it.artist_id = byline.artist_id;
            it.album = byline.album;
        }
        Kind::Album => {
            it.video_id.clear();
            it.artists = byline.artists;
            it.artist_id = byline.artist_id;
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
            let byline = split_byline(&runs(r.get("longBylineText")));
            let it = Item {
                kind: Kind::Song,
                title: text(r.get("title")),
                artists: byline.artists,
                artist_id: byline.artist_id,
                album: byline.album,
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

/// Extracts the lyrics tab browse ID and current like status from a `next` response.
pub fn track_extras(root: &Value) -> TrackExtras {
    let mut extras = TrackExtras::default();
    walk(root, &mut |m| {
        if let Some(tab) = m.get("tabRenderer") {
            let page_type = s(
                tab,
                "/endpoint/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType",
            );
            if page_type == "MUSIC_PAGE_TYPE_TRACK_LYRICS" {
                let id = s(tab, "/endpoint/browseEndpoint/browseId");
                if !id.is_empty() {
                    extras.lyrics_browse_id = Some(id);
                }
            } else if page_type == "MUSIC_PAGE_TYPE_TRACK_RELATED" {
                let id = s(tab, "/endpoint/browseEndpoint/browseId");
                if !id.is_empty() {
                    extras.related_browse_id = Some(id);
                }
            }
        }
        if extras.liked.is_none()
            && let Some(like) = m.get("likeButtonRenderer")
        {
            match like.get("likeStatus").and_then(Value::as_str) {
                Some("LIKE") => extras.liked = Some(true),
                Some("INDIFFERENT" | "DISLIKE") => extras.liked = Some(false),
                _ => {}
            }
        }
        true
    });
    extras
}

/// Extracts lyrics from the `browse` response of a `MPLYt_...` lyrics tab.
pub fn lyrics(root: &Value) -> Option<Lyrics> {
    let shelf = find(root, "musicDescriptionShelfRenderer")?;
    let body = text(shelf.get("description")).replace("\r\n", "\n");
    let body = body.trim().to_owned();
    if body.is_empty() {
        return None;
    }
    Some(Lyrics {
        text: body,
        source: text(shelf.get("footer")),
    })
}

#[derive(Default)]
pub struct Header {
    pub title: String,
    pub artist: String,
    pub artist_id: String,
    pub thumbnail: String,
    pub save_id: String,
}

fn find_save_playlist_id(v: &Value) -> String {
    let mut found = String::new();
    walk(v, &mut |m| {
        if !found.is_empty() {
            return false;
        }
        if let Some(pid) = m.get("playlistId").and_then(Value::as_str)
            && pid.starts_with("OLAK")
        {
            found = pid.to_owned();
            return false;
        }
        if let Some(target) = m.get("likeTarget")
            && let Some(pid) = target.get("playlistId").and_then(Value::as_str)
            && !pid.is_empty()
        {
            found = pid.to_owned();
            return false;
        }
        true
    });
    found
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
        let mut artist_id = runs(h.get("straplineTextOne"))
            .into_iter()
            .find(|r| !r.browse_id.is_empty())
            .map(|r| r.browse_id)
            .unwrap_or_default();
        if artist.is_empty() {
            let by = split_byline(&runs(h.get("subtitle")));
            artist = by.artists;
            if artist_id.is_empty() {
                artist_id = by.artist_id;
            }
        }
        return Header {
            title,
            artist,
            artist_id,
            thumbnail: thumbnail(h.get("thumbnail")),
            save_id: find_save_playlist_id(h),
        };
    }
    Header::default()
}

/// Parses an artist browse response into an [`ArtistInfo`] card.
pub fn artist_info(root: &Value) -> ArtistInfo {
    let header = find(root, "musicImmersiveHeaderRenderer")
        .or_else(|| find(root, "musicVisualHeaderRenderer"));
    let Some(h) = header else {
        return ArtistInfo::default();
    };
    let mut description = text(h.get("description"));
    if description.is_empty()
        && let Some(shelf) = find(root, "musicDescriptionShelfRenderer")
    {
        description = text(shelf.get("description"));
    }
    let subscribers = {
        let sub =
            text(h.pointer("/subscriptionButton/subscribeButtonRenderer/subscriberCountText"));
        if sub.is_empty() {
            text(h.pointer("/subscriptionButton/subscribeButtonRenderer/shortSubscriberCountText"))
        } else {
            sub
        }
    };
    ArtistInfo {
        artist_id: String::new(),
        name: text(h.get("title")),
        banner: thumbnail(h.get("thumbnail")),
        monthly_audience: text(h.get("monthlyListenerCount")),
        subscribers,
        description,
    }
}

/// Parses an artist browse response (`UC...`) into a structured [`ArtistPage`].
pub fn artist_page(artist_id: &str, root: &Value) -> ArtistPage {
    let info = artist_info(root);
    let subscribed = find(root, "subscribeButtonRenderer")
        .and_then(|b| b.get("subscribed"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut page = ArtistPage {
        artist_id: artist_id.to_owned(),
        name: info.name,
        banner: info.banner,
        monthly_audience: info.monthly_audience,
        subscribers: info.subscribers,
        description: info.description,
        subscribed,
        top_songs: Vec::new(),
        top_songs_browse_id: String::new(),
        shelves: Vec::new(),
    };

    let sections = root
        .pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();

    for sec in sections {
        if let Some(sh) = sec.get("musicShelfRenderer")
            && page.top_songs.is_empty()
        {
            if let Some(arr) = sh.get("contents").and_then(Value::as_array) {
                for entry in arr {
                    if let Some(r) = entry.get("musicResponsiveListItemRenderer")
                        && let Some(mut it) = list_item(r)
                    {
                        if it.artists.is_empty() {
                            it.artists.clone_from(&page.name);
                        }
                        if it.artist_id.is_empty() {
                            it.artist_id = artist_id.to_owned();
                        }
                        page.top_songs.push(it);
                    }
                }
            }
            let bid = s(sh, "/bottomEndpoint/browseEndpoint/browseId");
            let alt = s(
                sh,
                "/title/runs/0/navigationEndpoint/browseEndpoint/browseId",
            );
            page.top_songs_browse_id = if !bid.is_empty() { bid } else { alt };
            continue;
        }
        if page.description.is_empty()
            && let Some(desc) = sec.get("musicDescriptionShelfRenderer")
        {
            page.description = text(desc.get("description"));
        }
        if let Some(carousel) = sec.get("musicCarouselShelfRenderer")
            && let Some(shelf) = parse_carousel_shelf(carousel)
        {
            page.shelves.push(shelf);
        }
    }

    if page.shelves.is_empty() && page.top_songs.is_empty() {
        let fallback_feed = feed(root);
        page.shelves = fallback_feed.shelves;
        page.top_songs = list_items(root)
            .into_iter()
            .filter(Item::playable)
            .collect();
    }
    page
}

/// Parses a `MPTR...` Related tab response into song/card shelves.
pub fn related_shelves(root: &Value) -> Vec<Shelf> {
    let mut shelves = Vec::new();
    let sections = root
        .pointer("/contents/sectionListRenderer/contents")
        .or_else(|| root.pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    for sec in sections {
        if let Some(sh) = sec.get("musicShelfRenderer") {
            let title = text(sh.get("title"));
            let items: Vec<Item> = sh
                .get("contents")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|e| e.get("musicResponsiveListItemRenderer").and_then(list_item))
                .collect();
            if !items.is_empty() {
                shelves.push(Shelf {
                    title,
                    style: ShelfStyle::Songs,
                    items,
                });
            }
        } else if let Some(carousel) = sec.get("musicCarouselShelfRenderer")
            && let Some(shelf) = parse_carousel_shelf(carousel)
        {
            shelves.push(shelf);
        }
    }
    if shelves.is_empty() {
        return feed(root).shelves;
    }
    shelves
}

fn parse_carousel_shelf(sh: &Value) -> Option<Shelf> {
    let title = text(sh.pointer("/header/musicCarouselShelfBasicHeaderRenderer/title"));
    let contents = sh
        .get("contents")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut songs = Vec::new();
    let mut cards = Vec::new();
    for entry in contents {
        if let Some(r) = entry.get("musicResponsiveListItemRenderer") {
            songs.extend(list_item(r));
        } else if let Some(r) = entry.get("musicTwoRowItemRenderer") {
            cards.extend(two_row_item(r));
        }
    }
    if !songs.is_empty() {
        Some(Shelf {
            title,
            style: ShelfStyle::Songs,
            items: songs,
        })
    } else if !cards.is_empty() {
        Some(Shelf {
            title,
            style: ShelfStyle::Cards,
            items: cards,
        })
    } else {
        None
    }
}

/// Parses a `musicTwoRowItemRenderer` card (album, playlist, artist, or playable song/video).
fn two_row_item(r: &Value) -> Option<Item> {
    let title = text(r.get("title"));
    if title.is_empty() {
        return None;
    }
    let sub_runs = runs(r.get("subtitle"));
    let subtitle = sub_runs
        .iter()
        .map(|r| r.text.trim())
        .filter(|t| !t.is_empty() && *t != "•")
        .collect::<Vec<_>>()
        .join(" • ");
    let thumb = thumbnail(r.get("thumbnailRenderer"));

    let mut video_id = s(r, "/navigationEndpoint/watchEndpoint/videoId");
    if video_id.is_empty() {
        video_id = s(
            r,
            "/thumbnailOverlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/videoId",
        );
    }
    let browse_id = s(r, "/navigationEndpoint/browseEndpoint/browseId");
    let page_type = s(
        r,
        "/navigationEndpoint/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType",
    );
    let byline = split_byline(&sub_runs);

    let (kind, final_video, final_browse) = match (browse_id.is_empty(), page_type.as_str()) {
        (false, "MUSIC_PAGE_TYPE_ARTIST") => (Kind::Artist, String::new(), browse_id),
        (false, "MUSIC_PAGE_TYPE_ALBUM") => (Kind::Album, String::new(), browse_id),
        (false, "MUSIC_PAGE_TYPE_PLAYLIST") => (Kind::Playlist, String::new(), browse_id),
        _ if !video_id.is_empty() => (Kind::Song, video_id, String::new()),
        (false, _) => (Kind::Playlist, String::new(), browse_id),
        _ => return None,
    };

    Some(Item {
        kind,
        title,
        artists: byline.artists,
        artist_id: byline.artist_id,
        album: byline.album,
        duration: String::new(),
        subtitle,
        thumbnail: thumb,
        video_id: final_video,
        browse_id: final_browse,
        set_video_id: String::new(),
        explicit: has_explicit_badge(r),
    })
}

/// Parses a Home or Explore `browse` response into mood chips and shelves.
pub fn feed(root: &Value) -> Feed {
    let mut chips = Vec::new();
    walk(root, &mut |m| match m.get("chipCloudChipRenderer") {
        Some(c) => {
            let title = text(c.get("text"));
            let params = s(c, "/navigationEndpoint/browseEndpoint/params");
            let selected = c
                .get("isSelected")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if !title.is_empty() && !params.is_empty() {
                chips.push(MoodChip {
                    title,
                    params,
                    selected,
                });
            }
            false
        }
        None => true,
    });

    let mut shelves = Vec::new();
    walk(root, &mut |m| match m.get("musicCarouselShelfRenderer") {
        Some(sh) => {
            let title = text(sh.pointer("/header/musicCarouselShelfBasicHeaderRenderer/title"));
            let contents = sh
                .get("contents")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let mut songs = Vec::new();
            let mut cards = Vec::new();
            for entry in contents {
                if let Some(r) = entry.get("musicResponsiveListItemRenderer") {
                    songs.extend(list_item(r));
                } else if let Some(r) = entry.get("musicTwoRowItemRenderer") {
                    cards.extend(two_row_item(r));
                }
            }
            if !songs.is_empty() {
                shelves.push(Shelf {
                    title,
                    style: ShelfStyle::Songs,
                    items: songs,
                });
            } else if !cards.is_empty() {
                shelves.push(Shelf {
                    title,
                    style: ShelfStyle::Cards,
                    items: cards,
                });
            }
            false
        }
        None => true,
    });

    Feed { chips, shelves }
}

/// Parses `FEmusic_liked_playlists` into the signed-in user's playlists.
pub fn library_playlists(root: &Value) -> Vec<Item> {
    let mut out = Vec::new();
    walk(root, &mut |m| match m.get("musicTwoRowItemRenderer") {
        Some(r) => {
            if let Some(it) = two_row_item(r)
                && !it.browse_id.is_empty()
                && it.browse_id != "VLLM"
            {
                out.push(it);
            }
            false
        }
        None => true,
    });
    out
}

/// Parses `FEmusic_liked_albums` or `FEmusic_library_corpus_track_artists` into browsable items.
pub fn library_items(root: &Value) -> Vec<Item> {
    let mut out = Vec::new();
    walk(root, &mut |m| {
        if let Some(r) = m.get("musicTwoRowItemRenderer") {
            if let Some(it) = two_row_item(r)
                && (!it.browse_id.is_empty() || it.playable())
            {
                out.push(it);
            }
            return false;
        }
        if let Some(r) = m.get("musicResponsiveListItemRenderer") {
            if let Some(it) = list_item(r)
                && (!it.browse_id.is_empty() || it.playable())
            {
                out.push(it);
            }
            return false;
        }
        true
    });
    out
}

/// Extracts the first `nextContinuationData.continuation` token from a browse response.
pub fn continuation_token(root: &Value) -> Option<String> {
    let mut found: Option<String> = None;
    walk(root, &mut |m| {
        if found.is_some() {
            return false;
        }
        if let Some(nc) = m.get("nextContinuationData")
            && let Some(tok) = nc.get("continuation").and_then(Value::as_str)
            && !tok.trim().is_empty()
        {
            found = Some(tok.trim().to_owned());
            return false;
        }
        true
    });
    found
}

/// Parses `music/get_search_suggestions` into deduplicated suggestion query strings.
pub fn search_suggestions(root: &Value) -> Vec<String> {
    let mut out = Vec::new();
    walk(root, &mut |m| {
        for key in ["searchSuggestionRenderer", "historySuggestionRenderer"] {
            if let Some(r) = m.get(key) {
                let query = r
                    .pointer("/navigationEndpoint/searchEndpoint/query")
                    .and_then(Value::as_str)
                    .map(unescape)
                    .unwrap_or_else(|| text(r.get("suggestion")));
                let trimmed = query.trim();
                if !trimmed.is_empty() && !out.iter().any(|s| s == trimmed) {
                    out.push(trimmed.to_owned());
                }
                return false;
            }
        }
        true
    });
    out
}

/// Parses `FEmusic_moods_and_genres` into titled mood & genre groups.
pub fn moods(root: &Value) -> Vec<MoodGroup> {
    let mut groups = Vec::new();
    walk(root, &mut |m| match m.get("gridRenderer") {
        Some(g) => {
            let title = text(g.pointer("/header/gridHeaderRenderer/title"));
            let mut list = Vec::new();
            if let Some(items) = g.get("items").and_then(Value::as_array) {
                for entry in items {
                    let Some(btn) = entry.get("musicNavigationButtonRenderer") else {
                        continue;
                    };
                    let name = text(btn.get("buttonText"));
                    let params = s(btn, "/clickCommand/browseEndpoint/params");
                    if name.is_empty() || params.is_empty() {
                        continue;
                    }
                    let color = btn
                        .pointer("/solid/leftStripeColor")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as u32;
                    list.push(Mood {
                        title: name,
                        params,
                        color,
                    });
                }
            }
            if !list.is_empty() {
                groups.push(MoodGroup { title, moods: list });
            }
            false
        }
        None => true,
    });
    groups
}

/// Parses `playlist/get_add_to_playlist` into IDs of user playlists already holding the song.
pub fn playlists_holding(root: &Value) -> Vec<String> {
    let mut ids = Vec::new();
    walk(root, &mut |m| match m.get("playlistAddToOptionRenderer") {
        Some(opt) => {
            if opt.get("containsSelectedVideos").and_then(Value::as_str) == Some("ALL")
                && let Some(pid) = opt.get("playlistId").and_then(Value::as_str)
            {
                let bare = pid.strip_prefix("VL").unwrap_or(pid).to_owned();
                if !bare.is_empty() && !ids.contains(&bare) {
                    ids.push(bare);
                }
            }
            false
        }
        None => true,
    });
    ids
}

/// Parses `account/account_menu` into the signed-in user's name, handle and avatar.
pub fn account_info(root: &Value) -> Option<AccountInfo> {
    let h = find(root, "activeAccountHeaderRenderer")?;
    let name = text(h.get("accountName"));
    if name.is_empty() {
        return None;
    }
    let mut handle = text(h.get("channelHandle"));
    if handle.is_empty() {
        handle = text(h.get("email"));
    }
    Some(AccountInfo {
        name,
        handle,
        avatar: thumbnail(h.get("accountPhoto")),
    })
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
    fn parses_song_row_with_artist_id() {
        let root = json!({ "contents": [{ "musicResponsiveListItemRenderer": {
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "S&#417n" }] } } },
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    artist_run("Sơn Tùng M-TP"), { "text": " • " }, { "text": "3:42" }
                ] } } }
            ],
            "playlistItemData": { "videoId": "abc" },
            "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [
                { "url": "small" }, { "url": "https://lh3.googleusercontent.com/x=w120-h120-l90-rj" } ] } } }
        } }] });
        let items = list_items(&root);
        assert_eq!(items.len(), 1);
        let it = &items[0];
        assert_eq!(it.title, "Sơn");
        assert_eq!(it.artists, "Sơn Tùng M-TP");
        assert_eq!(it.artist_id, "UC1");
        assert_eq!(it.duration, "3:42");
        assert_eq!(
            sized_thumbnail(&it.thumbnail, 544, 544),
            "https://lh3.googleusercontent.com/x=w544-h544-l90-rj"
        );
        assert_eq!(it.kind, Kind::Song);
        assert!(it.playable());
    }

    #[test]
    fn parses_track_extras_and_lyrics() {
        let next = json!({
            "tabs": [
                { "tabRenderer": { "title": "Up next" } },
                { "tabRenderer": { "title": "Lyrics", "endpoint": { "browseEndpoint": {
                    "browseId": "MPLYt_123",
                    "browseEndpointContextSupportedConfigs": { "browseEndpointContextMusicConfig": {
                        "pageType": "MUSIC_PAGE_TYPE_TRACK_LYRICS" } }
                } } } }
            ],
            "likeButtonRenderer": { "likeStatus": "LIKE" }
        });
        let extras = track_extras(&next);
        assert_eq!(extras.lyrics_browse_id.as_deref(), Some("MPLYt_123"));
        assert_eq!(extras.liked, Some(true));

        let lyr_json = json!({ "musicDescriptionShelfRenderer": {
            "description": { "runs": [{ "text": "Line 1\r\nLine 2" }] },
            "footer": { "runs": [{ "text": "Source: LyricFind" }] }
        }});
        let lyr = lyrics(&lyr_json).unwrap();
        assert_eq!(lyr.text, "Line 1\nLine 2");
        assert_eq!(lyr.source, "Source: LyricFind");
    }

    #[test]
    fn parses_artist_info() {
        let root = json!({ "header": { "musicImmersiveHeaderRenderer": {
            "title": { "runs": [{ "text": "Sơn Tùng M-TP" }] },
            "monthlyListenerCount": { "runs": [{ "text": "10.7M monthly audience" }] },
            "description": { "runs": [{ "text": "Vietnamese pop singer." }] },
            "subscriptionButton": { "subscribeButtonRenderer": {
                "subscriberCountText": { "runs": [{ "text": "11.9M" }] }
            } },
            "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [{ "url": "banner" }] } } }
        } } });
        let info = artist_info(&root);
        assert_eq!(info.name, "Sơn Tùng M-TP");
        assert_eq!(info.monthly_audience, "10.7M monthly audience");
        assert_eq!(info.subscribers, "11.9M");
        assert_eq!(info.banner, "banner");
        assert_eq!(info.description, "Vietnamese pop singer.");
    }

    #[test]
    fn unescapes_entities() {
        assert_eq!(unescape("S&#417n T&#249;ng"), "Sơn Tùng");
        assert_eq!(unescape("A &amp; B &#x41; &#39;x&#39;"), "A & B A 'x'");
        assert_eq!(unescape("Tom & Jerry &#"), "Tom & Jerry &#");
    }

    #[test]
    fn parses_home_feed_and_account() {
        let home = json!({
            "header": { "chipCloudRenderer": { "chips": [
                { "chipCloudChipRenderer": {
                    "text": { "runs": [{ "text": "Relax" }] },
                    "isSelected": true,
                    "navigationEndpoint": { "browseEndpoint": { "browseId": "FEmusic_home", "params": "p_relax" } }
                }}
            ]}},
            "contents": [
                { "musicCarouselShelfRenderer": {
                    "header": { "musicCarouselShelfBasicHeaderRenderer": { "title": { "runs": [{ "text": "Quick picks" }] } } },
                    "contents": [
                        { "musicResponsiveListItemRenderer": {
                            "flexColumns": [
                                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "Track A" }] } } },
                                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [artist_run("Artist A")] } } }
                            ],
                            "playlistItemData": { "videoId": "vidA" }
                        }}
                    ]
                }},
                { "musicCarouselShelfRenderer": {
                    "header": { "musicCarouselShelfBasicHeaderRenderer": { "title": { "runs": [{ "text": "New & Now" }] } } },
                    "contents": [
                        { "musicTwoRowItemRenderer": {
                            "title": { "runs": [{ "text": "RELEASED" }] },
                            "subtitle": { "runs": [{ "text": "Playlist" }] },
                            "navigationEndpoint": { "browseEndpoint": {
                                "browseId": "VLRD123",
                                "browseEndpointContextSupportedConfigs": { "browseEndpointContextMusicConfig": {
                                    "pageType": "MUSIC_PAGE_TYPE_PLAYLIST"
                                }}
                            }},
                            "thumbnailRenderer": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [{ "url": "cover" }] } } }
                        }}
                    ]
                }}
            ]
        });
        let f = feed(&home);
        assert_eq!(f.chips.len(), 1);
        assert_eq!(f.chips[0].title, "Relax");
        assert!(f.chips[0].selected);
        assert_eq!(f.shelves.len(), 2);
        assert_eq!(f.shelves[0].style, ShelfStyle::Songs);
        assert_eq!(f.shelves[0].items[0].video_id, "vidA");
        assert_eq!(f.shelves[1].style, ShelfStyle::Cards);
        assert_eq!(f.shelves[1].items[0].browse_id, "VLRD123");

        let acc_json = json!({ "actions": [{ "activeAccountHeaderRenderer": {
            "accountName": { "runs": [{ "text": "Cobham Dev" }] },
            "channelHandle": { "runs": [{ "text": "@cobhamdev91" }] },
            "accountPhoto": { "thumbnails": [{ "url": "avatar.jpg" }] }
        }}] });
        let acc = account_info(&acc_json).unwrap();
        assert_eq!(acc.name, "Cobham Dev");
        assert_eq!(acc.handle, "@cobhamdev91");
        assert_eq!(acc.avatar, "avatar.jpg");
    }

    #[test]
    fn durations() {
        assert!(is_duration("3:12"));
        assert!(is_duration("1:02:03"));
        assert!(!is_duration("3"));
        assert!(!is_duration("a:bc"));
    }

    #[test]
    fn parses_continuation_and_search_suggestions() {
        let page = json!({
            "continuations": [{ "nextContinuationData": { "continuation": "4qmFsgJ_token" } }]
        });
        assert_eq!(continuation_token(&page).as_deref(), Some("4qmFsgJ_token"));

        let sugg = json!({
            "contents": [{
                "searchSuggestionsSectionRenderer": {
                    "contents": [
                        { "searchSuggestionRenderer": {
                            "suggestion": { "runs": [{ "text": "son tung " }, { "text": "mtp" }] },
                            "navigationEndpoint": { "searchEndpoint": { "query": "son tung mtp" } }
                        }},
                        { "historySuggestionRenderer": {
                            "suggestion": { "runs": [{ "text": "den vau" }] }
                        }},
                        { "searchSuggestionRenderer": {
                            "suggestion": { "runs": [{ "text": "son tung mtp" }] }
                        }}
                    ]
                }
            }]
        });
        assert_eq!(search_suggestions(&sugg), vec!["son tung mtp", "den vau"]);
    }

    #[test]
    fn rewrites_thumbnails_and_ytimg_max() {
        assert_eq!(
            sized_thumbnail(
                "https://lh3.googleusercontent.com/abc=w120-h120-l90-rj",
                544,
                544
            ),
            "https://lh3.googleusercontent.com/abc=w544-h544-l90-rj"
        );
        assert_eq!(
            sized_thumbnail(
                "https://lh3.googleusercontent.com/avatar=s120-c-k-no",
                240,
                240
            ),
            "https://lh3.googleusercontent.com/avatar=w240-h240-p-l90-rj"
        );
        assert_eq!(
            ytimg_max("https://i.ytimg.com/vi/abc123/hqdefault.jpg?sqp=xyz").as_deref(),
            Some("https://i.ytimg.com/vi/abc123/maxresdefault.jpg")
        );
        assert_eq!(
            ytimg_max("https://lh3.googleusercontent.com/abc=w544-h544"),
            None
        );
    }

    #[test]
    fn parses_artist_page_and_related_shelves() {
        let root = json!({
            "header": {
                "musicImmersiveHeaderRenderer": {
                    "title": { "runs": [{ "text": "Mỹ Tâm" }] },
                    "monthlyListenerCount": { "runs": [{ "text": "2.1M monthly audience" }] },
                    "description": { "runs": [{ "text": "Vietnamese pop icon." }] },
                    "subscriptionButton": {
                        "subscribeButtonRenderer": {
                            "subscriberCountText": { "runs": [{ "text": "3.4M" }] }
                        }
                    },
                    "thumbnail": {
                        "musicThumbnailRenderer": {
                            "thumbnail": { "thumbnails": [{ "url": "https://lh3.googleusercontent.com/banner=w120-h120" }] }
                        }
                    },
                    "playButton": {
                        "buttonRenderer": {
                            "navigationEndpoint": { "watchEndpoint": { "playlistId": "OLAK_shuffle_or_play" } }
                        }
                    }
                }
            },
            "contents": {
                "singleColumnBrowseResultsRenderer": {
                    "tabs": [{
                        "tabRenderer": {
                            "content": {
                                "sectionListRenderer": {
                                    "contents": [
                                        {
                                            "musicShelfRenderer": {
                                                "title": { "runs": [{ "text": "Top songs" }] },
                                                "contents": [
                                                    {
                                                        "musicResponsiveListItemRenderer": {
                                                            "flexColumns": [
                                                                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "Ước Gì" }] } } },
                                                                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "Mỹ Tâm" }] } } }
                                                            ],
                                                            "playlistItemData": { "videoId": "vid_uocgi" }
                                                        }
                                                    }
                                                ]
                                            }
                                        },
                                        {
                                            "musicCarouselShelfRenderer": {
                                                "header": { "musicCarouselShelfBasicHeaderRenderer": { "title": { "runs": [{ "text": "Albums" }] } } },
                                                "contents": [
                                                    {
                                                        "musicTwoRowItemRenderer": {
                                                            "title": { "runs": [{ "text": "Tâm 9" }] },
                                                            "subtitle": { "runs": [{ "text": "Album · 2017" }] },
                                                            "navigationEndpoint": {
                                                                "browseEndpoint": {
                                                                    "browseId": "MPREb_tam9",
                                                                    "browseEndpointContextSupportedConfigs": {
                                                                        "browseEndpointContextMusicConfig": { "pageType": "MUSIC_PAGE_TYPE_ALBUM" }
                                                                    }
                                                                }
                                                            },
                                                            "thumbnailRenderer": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [{ "url": "album_art" }] } } }
                                                        }
                                                    }
                                                ]
                                            }
                                        }
                                    ]
                                }
                            }
                        }
                    }]
                }
            }
        });

        let page = artist_page("UC_mytam", &root);
        assert_eq!(page.artist_id, "UC_mytam");
        assert_eq!(page.name, "Mỹ Tâm");
        assert_eq!(page.monthly_audience, "2.1M monthly audience");
        assert_eq!(page.subscribers, "3.4M");
        assert_eq!(page.top_songs.len(), 1);
        assert_eq!(page.top_songs[0].video_id, "vid_uocgi");
        assert_eq!(page.shelves.len(), 1);
        assert_eq!(page.shelves[0].title, "Albums");
        assert_eq!(page.shelves[0].items[0].browse_id, "MPREb_tam9");

        let rel_shelves = related_shelves(&root);
        assert_eq!(rel_shelves.len(), 2);
        assert_eq!(rel_shelves[0].title, "Top songs");
        assert_eq!(rel_shelves[1].title, "Albums");
    }

    #[test]
    fn parses_moods_holding_playlists_and_set_video_id() {
        let moods_json = json!({
            "contents": [{
                "gridRenderer": {
                    "header": { "gridHeaderRenderer": { "title": { "runs": [{ "text": "Moods" }] } } },
                    "items": [{
                        "musicNavigationButtonRenderer": {
                            "buttonText": { "runs": [{ "text": "Chill" }] },
                            "solid": { "leftStripeColor": 4280391411u64 },
                            "clickCommand": { "browseEndpoint": { "params": "ggMPOg1uX1" } }
                        }
                    }]
                }
            }]
        });
        let groups = moods(&moods_json);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].title, "Moods");
        assert_eq!(groups[0].moods[0].title, "Chill");
        assert_eq!(groups[0].moods[0].params, "ggMPOg1uX1");

        let hold = json!({
            "contents": [
                { "playlistAddToOptionRenderer": { "playlistId": "VLPL1", "containsSelectedVideos": "ALL" } },
                { "playlistAddToOptionRenderer": { "playlistId": "PL2", "containsSelectedVideos": "NONE" } }
            ]
        });
        assert_eq!(playlists_holding(&hold), vec!["PL1"]);

        let track_row = json!({ "musicResponsiveListItemRenderer": {
            "flexColumns": [{ "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "Song" }] } } }],
            "playlistItemData": { "videoId": "vid1", "playlistSetVideoId": "set99" },
            "badges": [{ "musicInlineBadgeRenderer": { "icon": { "iconType": "MUSIC_EXPLICIT_BADGE" } } }]
        }});
        let parsed = list_items(&track_row);
        assert_eq!(parsed[0].set_video_id, "set99");
        assert!(parsed[0].explicit);
    }
}
