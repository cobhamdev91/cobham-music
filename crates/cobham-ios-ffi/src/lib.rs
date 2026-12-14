//! C-ABI FFI bridge for the native SwiftUI iOS client (`CobhamMusic`).
//!
//! Every exported function returns a heap-allocated UTF-8 JSON C string with
//! shape `{"ok": <payload>}` or `{"error": "<message>"}`. Callers must free
//! every non-null return value via [`cobham_free_string`].
//!
//! HTTP clients are pooled globally via `LazyLock` so consecutive iOS calls
//! reuse TLS sessions and HTTP/2 connections instead of handshaking per call.

use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use cobham_core::api::{Client, Filter, HttpClient, Item};
use cobham_core::eq;
use cobham_core::hls_audio;
use cobham_core::innertube_stream;
use cobham_core::sponsorblock;
use cobham_core::spotify;
use cobham_core::stream::{self, AudioQuality};
use cobham_core::translate;
use serde::Serialize;

static API_HTTP: LazyLock<HttpClient> = LazyLock::new(Client::build_http_client);
static STREAM_HTTP: LazyLock<HttpClient> = LazyLock::new(stream::http_client);

struct AudioStreamSlot {
    cancelled: Arc<AtomicBool>,
    stream: Arc<Mutex<hls_audio::HlsAudioStream>>,
}

static STREAM_NEXT_ID: AtomicU64 = AtomicU64::new(1);
static AUDIO_STREAMS: LazyLock<Mutex<HashMap<u64, AudioStreamSlot>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Serialize)]
struct OpenAudioStreamResponse {
    handle: u64,
    sample_rate: u32,
    channels: u16,
    duration_secs: f64,
    actual_start_secs: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Envelope<T: Serialize> {
    Ok(T),
    Error(String),
}

fn to_c_json<T: Serialize>(res: Result<T, String>) -> *mut c_char {
    let env = match res {
        Ok(v) => Envelope::Ok(v),
        Err(e) => Envelope::Error(e),
    };
    let json = serde_json::to_string(&env)
        .unwrap_or_else(|e| format!(r#"{{"error":"serialization failed: {e}"}}"#));
    CString::new(json)
        .unwrap_or_else(|_| CString::new(r#"{"error":"interior nul byte"}"#).unwrap())
        .into_raw()
}

/// # Safety
/// `ptr` must be null or point to a valid NUL-terminated UTF-8 string.
unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> &'a str {
    if ptr.is_null() {
        return "";
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

fn normalize_hl(lang: &str) -> &'static str {
    let lower = lang.trim().to_ascii_lowercase();
    if lower == "vi" || lower.starts_with("vi-") {
        "vi"
    } else if lower == "zh-tw" || lower == "zh-hant" {
        "zh-TW"
    } else if lower == "zh-cn" || lower == "zh-hans" || lower == "zh" {
        "zh-CN"
    } else if lower == "ja" || lower.starts_with("ja-") {
        "ja"
    } else if lower == "ko" || lower.starts_with("ko-") {
        "ko"
    } else {
        "en"
    }
}

fn api_client(cookie: &str, lang: &str) -> Client {
    Client::with_http_locale(API_HTTP.clone(), cookie, normalize_hl(lang), "")
}

fn api_client_gl(cookie: &str, lang: &str, gl: &str) -> Client {
    Client::with_http_locale(API_HTTP.clone(), cookie, normalize_hl(lang), gl)
}

fn parse_filter(raw: &str) -> Filter {
    match raw.to_ascii_lowercase().as_str() {
        "videos" => Filter::Videos,
        "albums" => Filter::Albums,
        "artists" => Filter::Artists,
        "playlists" => Filter::Playlists,
        _ => Filter::Songs,
    }
}

fn parse_quality(raw: &str) -> AudioQuality {
    match raw.to_ascii_lowercase().as_str() {
        "low" => AudioQuality::Low,
        "medium" => AudioQuality::Medium,
        _ => AudioQuality::High,
    }
}

/// Frees a JSON string previously returned by any `cobham_*` function.
///
/// # Safety
/// `ptr` must be null or a pointer returned by a `cobham_*` FFI call, freed at most once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}

/// Fetches the YouTube Music Home feed.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_home(
    cookie: *const c_char,
    lang: *const c_char,
    mood_params: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let mood = unsafe { cstr_to_str(mood_params) };
    let mood_opt = (!mood.is_empty()).then_some(mood);
    let client = api_client(cookie, lang);
    to_c_json(client.home(mood_opt).map_err(|e| e.to_string()))
}

/// Fetches the YouTube Music Explore feed.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_explore(cookie: *const c_char, lang: *const c_char) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let client = api_client(cookie, lang);
    to_c_json(client.explore().map_err(|e| e.to_string()))
}

/// Searches YouTube Music (`filter`: `"songs" | "videos" | "albums" | "artists" | "playlists"`).
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_search(
    cookie: *const c_char,
    lang: *const c_char,
    query: *const c_char,
    filter: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let query = unsafe { cstr_to_str(query) };
    let filter = parse_filter(unsafe { cstr_to_str(filter) });
    let client = api_client(cookie, lang);
    to_c_json(client.search(query, filter).map_err(|e| e.to_string()))
}

/// Fetches live search autocomplete suggestions for `query`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_search_suggestions(
    cookie: *const c_char,
    lang: *const c_char,
    query: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let query = unsafe { cstr_to_str(query) };
    let client = api_client(cookie, lang);
    to_c_json(client.search_suggestions(query).map_err(|e| e.to_string()))
}

/// Opens an album, artist or playlist page by `browse_id`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_browse(
    cookie: *const c_char,
    lang: *const c_char,
    browse_id: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let browse_id = unsafe { cstr_to_str(browse_id) };
    let client = api_client(cookie, lang);
    to_c_json(client.browse(browse_id).map_err(|e| e.to_string()))
}

/// Fetches autoplay radio recommendations seeded by `video_id`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_radio(
    cookie: *const c_char,
    lang: *const c_char,
    video_id: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let video_id = unsafe { cstr_to_str(video_id) };
    let client = api_client(cookie, lang);
    to_c_json(client.radio(video_id).map_err(|e| e.to_string()))
}

/// Fetches the signed-in user's Liked Songs playlist (`VLLM`).
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_liked_songs(
    cookie: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let client = api_client(cookie, lang);
    to_c_json(client.liked_songs().map_err(|e| e.to_string()))
}

/// Fetches the signed-in user's playlists.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_library_playlists(
    cookie: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let client = api_client(cookie, lang);
    to_c_json(client.library_playlists().map_err(|e| e.to_string()))
}

/// Fetches the signed-in user's saved albums.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_library_albums(
    cookie: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let client = api_client(cookie, lang);
    to_c_json(client.library_albums().map_err(|e| e.to_string()))
}

/// Fetches the signed-in user's recently played history.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_history(cookie: *const c_char, lang: *const c_char) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let client = api_client(cookie, lang);
    to_c_json(client.history().map_err(|e| e.to_string()))
}

/// Fetches the signed-in account's display name, handle and avatar.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_account(cookie: *const c_char, lang: *const c_char) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let client = api_client(cookie, lang);
    to_c_json(client.account().map_err(|e| e.to_string()))
}

/// Likes (`like != 0`) or unlikes (`like == 0`) a track on YouTube Music.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_set_like(
    cookie: *const c_char,
    lang: *const c_char,
    video_id: *const c_char,
    like: i32,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let video_id = unsafe { cstr_to_str(video_id) };
    let client = api_client(cookie, lang);
    to_c_json(
        client
            .set_like(video_id, like != 0)
            .map(|()| like != 0)
            .map_err(|e| e.to_string()),
    )
}

/// Fetches synced lyrics (local cache -> LRCLIB -> YouTube Music fallback) and artist details.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_track_details(
    cookie: *const c_char,
    lang: *const c_char,
    video_id: *const c_char,
    title: *const c_char,
    artists: *const c_char,
    artist_id: *const c_char,
    duration: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let item = Item {
        video_id: unsafe { cstr_to_str(video_id) }.to_owned(),
        title: unsafe { cstr_to_str(title) }.to_owned(),
        artists: unsafe { cstr_to_str(artists) }.to_owned(),
        artist_id: unsafe { cstr_to_str(artist_id) }.to_owned(),
        duration: unsafe { cstr_to_str(duration) }.to_owned(),
        ..Item::default()
    };
    let client = api_client(cookie, lang);
    to_c_json(Ok(client.track_details(&item)))
}

/// Fetches a rich Artist profile page (`UC...`) with top songs, releases, and bio.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_artist_page(
    cookie: *const c_char,
    lang: *const c_char,
    artist_id: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let artist_id = unsafe { cstr_to_str(artist_id) };
    let client = api_client(cookie, lang);
    to_c_json(client.artist_page(artist_id).map_err(|e| e.to_string()))
}

/// Fetches Related shelves (similar songs, recommended playlists, similar artists) for `video_id`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_related(
    cookie: *const c_char,
    lang: *const c_char,
    video_id: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let video_id = unsafe { cstr_to_str(video_id) };
    let client = api_client(cookie, lang);
    to_c_json(client.related(video_id).map_err(|e| e.to_string()))
}

/// Translates and romanizes a JSON array of lyric lines into `target_lang`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_translate_lyrics(
    video_id: *const c_char,
    lines_json: *const c_char,
    target_lang: *const c_char,
) -> *mut c_char {
    let video_id = unsafe { cstr_to_str(video_id) };
    let lines_json = unsafe { cstr_to_str(lines_json) };
    let target_lang = unsafe { cstr_to_str(target_lang) };
    let lines: Vec<String> = match serde_json::from_str(lines_json) {
        Ok(v) => v,
        Err(e) => return to_c_json::<translate::LyricsExtras>(Err(e.to_string())),
    };
    let res = translate::fetch_extras(&API_HTTP, video_id, &lines, target_lang)
        .ok_or_else(|| "translation unavailable".to_owned());
    to_c_json(res)
}

/// Resolves a direct playable AAC/MP4 + HLS stream URL anonymously (backward compatible).
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_resolve_stream(
    video_id: *const c_char,
    quality: *const c_char,
) -> *mut c_char {
    let video_id = unsafe { cstr_to_str(video_id) };
    let quality = parse_quality(unsafe { cstr_to_str(quality) });
    to_c_json(
        innertube_stream::resolve_ios_stream(&STREAM_HTTP, video_id, quality)
            .map_err(|e| e.to_string()),
    )
}

/// Resolves a direct playable AAC/MP4 + HLS stream URL with optional YouTube session cookie
/// and loudness metadata (`loudness_db`).
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_resolve_stream_v2(
    cookie: *const c_char,
    video_id: *const c_char,
    quality: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let video_id = unsafe { cstr_to_str(video_id) };
    let quality = parse_quality(unsafe { cstr_to_str(quality) });
    to_c_json(
        innertube_stream::resolve_ios_stream_with_cookie(&STREAM_HTTP, cookie, video_id, quality)
            .map_err(|e| e.to_string()),
    )
}

/// Fetches the Home feed with explicit content country (`gl`).
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_home_v2(
    cookie: *const c_char,
    lang: *const c_char,
    gl: *const c_char,
    mood_params: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let gl = unsafe { cstr_to_str(gl) };
    let mood = unsafe { cstr_to_str(mood_params) };
    let mood_opt = (!mood.is_empty()).then_some(mood);
    let client = api_client_gl(cookie, lang, gl);
    to_c_json(client.home(mood_opt).map_err(|e| e.to_string()))
}

/// Fetches the Explore feed with explicit content country (`gl`).
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_explore_v2(
    cookie: *const c_char,
    lang: *const c_char,
    gl: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let gl = unsafe { cstr_to_str(gl) };
    let client = api_client_gl(cookie, lang, gl);
    to_c_json(client.explore().map_err(|e| e.to_string()))
}

/// Fetches Moods & Genres tile groups.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_moods(
    cookie: *const c_char,
    lang: *const c_char,
    gl: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let gl = unsafe { cstr_to_str(gl) };
    let client = api_client_gl(cookie, lang, gl);
    to_c_json(client.moods().map_err(|e| e.to_string()))
}

/// Fetches playlists/shelves for a Mood or Genre category `params`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_mood_category(
    cookie: *const c_char,
    lang: *const c_char,
    gl: *const c_char,
    params: *const c_char,
) -> *mut c_char {
    let cookie = unsafe { cstr_to_str(cookie) };
    let lang = unsafe { cstr_to_str(lang) };
    let gl = unsafe { cstr_to_str(gl) };
    let params = unsafe { cstr_to_str(params) };
    let client = api_client_gl(cookie, lang, gl);
    to_c_json(client.mood_category(params).map_err(|e| e.to_string()))
}

/// Fetches the signed-in user's subscribed/library artists.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_library_artists(
    cookie: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    to_c_json(client.library_artists().map_err(|e| e.to_string()))
}

/// Fetches the signed-in user's saved podcasts.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_library_podcasts(
    cookie: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    to_c_json(client.library_podcasts().map_err(|e| e.to_string()))
}

/// Fetches the signed-in user's privately uploaded tracks.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_uploads(cookie: *const c_char, lang: *const c_char) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    to_c_json(client.uploads().map_err(|e| e.to_string()))
}

/// Creates a private playlist, optionally seeded with `video_id` (empty string for empty playlist).
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_create_playlist(
    cookie: *const c_char,
    lang: *const c_char,
    title: *const c_char,
    video_id: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let title = unsafe { cstr_to_str(title) };
    let vid = unsafe { cstr_to_str(video_id) };
    let seed = (!vid.is_empty()).then_some(vid);
    to_c_json(
        client
            .create_playlist(title, seed)
            .map_err(|e| e.to_string()),
    )
}

/// Updates a playlist's title and description.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_edit_playlist(
    cookie: *const c_char,
    lang: *const c_char,
    playlist_id: *const c_char,
    title: *const c_char,
    description: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let pid = unsafe { cstr_to_str(playlist_id) };
    let title = unsafe { cstr_to_str(title) };
    let desc = unsafe { cstr_to_str(description) };
    to_c_json(
        client
            .edit_playlist_meta(pid, title, desc)
            .map(|()| true)
            .map_err(|e| e.to_string()),
    )
}

/// Deletes a user-owned playlist.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_delete_playlist(
    cookie: *const c_char,
    lang: *const c_char,
    playlist_id: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let pid = unsafe { cstr_to_str(playlist_id) };
    to_c_json(
        client
            .delete_playlist(pid)
            .map(|()| true)
            .map_err(|e| e.to_string()),
    )
}

/// Adds `video_id` to `playlist_id`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_add_to_playlist(
    cookie: *const c_char,
    lang: *const c_char,
    playlist_id: *const c_char,
    video_id: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let pid = unsafe { cstr_to_str(playlist_id) };
    let vid = unsafe { cstr_to_str(video_id) };
    to_c_json(
        client
            .add_to_playlist(pid, vid)
            .map(|()| true)
            .map_err(|e| e.to_string()),
    )
}

/// Removes `video_id` (optionally identified by `set_video_id`) from `playlist_id`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_remove_from_playlist(
    cookie: *const c_char,
    lang: *const c_char,
    playlist_id: *const c_char,
    video_id: *const c_char,
    set_video_id: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let pid = unsafe { cstr_to_str(playlist_id) };
    let vid = unsafe { cstr_to_str(video_id) };
    let set_id = unsafe { cstr_to_str(set_video_id) };
    to_c_json(
        client
            .remove_from_playlist(pid, vid, set_id)
            .map(|()| true)
            .map_err(|e| e.to_string()),
    )
}

/// Returns IDs of the user's playlists currently containing `video_id`.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_playlists_with_video(
    cookie: *const c_char,
    lang: *const c_char,
    video_id: *const c_char,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let vid = unsafe { cstr_to_str(video_id) };
    to_c_json(client.playlists_with_video(vid).map_err(|e| e.to_string()))
}

/// Subscribes (`subscribe != 0`) or unsubscribes (`subscribe == 0`) to an artist channel.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_set_subscribed(
    cookie: *const c_char,
    lang: *const c_char,
    channel_id: *const c_char,
    subscribe: i32,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let cid = unsafe { cstr_to_str(channel_id) };
    to_c_json(
        client
            .set_subscribed(cid, subscribe != 0)
            .map(|()| subscribe != 0)
            .map_err(|e| e.to_string()),
    )
}

/// Saves (`save != 0`) or removes (`save == 0`) an album or playlist in the user's library.
///
/// # Safety
/// All string pointers must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_save_collection(
    cookie: *const c_char,
    lang: *const c_char,
    browse_id: *const c_char,
    save: i32,
) -> *mut c_char {
    let client = api_client(unsafe { cstr_to_str(cookie) }, unsafe { cstr_to_str(lang) });
    let bid = unsafe { cstr_to_str(browse_id) };
    to_c_json(
        client
            .save_collection(bid, save != 0)
            .map(|()| save != 0)
            .map_err(|e| e.to_string()),
    )
}

/// Fetches SponsorBlock skip segments for `video_id`.
///
/// # Safety
/// `video_id` must be null or a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_sponsorblock(video_id: *const c_char) -> *mut c_char {
    let vid = unsafe { cstr_to_str(video_id) };
    to_c_json(sponsorblock::fetch_segments(&API_HTTP, vid).map_err(|e| e.to_string()))
}

/// Returns shared 10-band Equalizer frequencies, preset curves, and acoustic space presets.
#[unsafe(no_mangle)]
pub extern "C" fn cobham_eq_presets() -> *mut c_char {
    to_c_json::<eq::EqPresetsPayload>(Ok(eq::presets_payload()))
}

/// Opens a gapless HLS AAC streaming PCM decoder positioned at `start_secs`.
///
/// # Safety
/// `hls_url` and `user_agent` must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_audio_stream_open(
    hls_url: *const c_char,
    user_agent: *const c_char,
    start_secs: f64,
) -> *mut c_char {
    let url = unsafe { cstr_to_str(hls_url) };
    let ua = unsafe { cstr_to_str(user_agent) };
    let cancelled = Arc::new(AtomicBool::new(false));
    let res = hls_audio::HlsAudioStream::open(
        STREAM_HTTP.clone(),
        url,
        ua,
        start_secs,
        cancelled.clone(),
    )
    .map(|(stream, info)| {
        let handle = STREAM_NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let slot = AudioStreamSlot {
            cancelled,
            stream: Arc::new(Mutex::new(stream)),
        };
        if let Ok(mut map) = AUDIO_STREAMS.lock() {
            map.insert(handle, slot);
        }
        OpenAudioStreamResponse {
            handle,
            sample_rate: info.sample_rate,
            channels: info.channels,
            duration_secs: info.duration_secs,
            actual_start_secs: info.actual_start_secs,
        }
    });
    to_c_json(res)
}

/// Reads decoded interleaved `f32` PCM samples into `out_pcm` (capacity `max_samples` floats).
/// Returns frames written (`> 0`), `0` at EOF, or `-1` on error/cancellation.
///
/// # Safety
/// `out_pcm` must be valid for writes of at least `max_samples` `f32` values.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_audio_stream_read(
    handle: u64,
    out_pcm: *mut f32,
    max_samples: u32,
) -> i32 {
    if out_pcm.is_null() || max_samples == 0 {
        return -1;
    }
    let stream_arc = {
        let Ok(map) = AUDIO_STREAMS.lock() else {
            return -1;
        };
        let Some(slot) = map.get(&handle) else {
            return -1;
        };
        if slot.cancelled.load(Ordering::Relaxed) {
            return -1;
        }
        slot.stream.clone()
    };
    let slice = unsafe { std::slice::from_raw_parts_mut(out_pcm, max_samples as usize) };
    let Ok(mut stream) = stream_arc.lock() else {
        return -1;
    };
    match stream.read_frames(slice) {
        Ok(frames) => frames.min(i32::MAX as usize) as i32,
        Err(_) => -1,
    }
}

/// Seeks an open HLS audio stream to `target_secs`.
/// Returns actual landed timestamp in seconds (`>= 0.0`) or `-1.0` on error.
#[unsafe(no_mangle)]
pub extern "C" fn cobham_audio_stream_seek(handle: u64, target_secs: f64) -> f64 {
    let stream_arc = {
        let Ok(map) = AUDIO_STREAMS.lock() else {
            return -1.0;
        };
        let Some(slot) = map.get(&handle) else {
            return -1.0;
        };
        if slot.cancelled.load(Ordering::Relaxed) {
            return -1.0;
        }
        slot.stream.clone()
    };
    let Ok(mut stream) = stream_arc.lock() else {
        return -1.0;
    };
    stream.seek(target_secs).unwrap_or(-1.0)
}

/// Cancels and closes an open HLS audio stream handle.
#[unsafe(no_mangle)]
pub extern "C" fn cobham_audio_stream_close(handle: u64) {
    if let Ok(mut map) = AUDIO_STREAMS.lock()
        && let Some(slot) = map.remove(&handle)
    {
        slot.cancelled.store(true, Ordering::Relaxed);
    }
}

/// Fetches the connected Spotify account profile using an `sp_dc` cookie or Bearer token.
///
/// # Safety
/// `cred` must be null or a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_spotify_profile(cred: *const c_char) -> *mut c_char {
    let c = unsafe { cstr_to_str(cred) };
    to_c_json(spotify::fetch_profile(&API_HTTP, c))
}

/// Fetches the connected Spotify user's Liked Songs shortcut and personal playlists.
///
/// # Safety
/// `cred` must be null or a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_spotify_playlists(cred: *const c_char) -> *mut c_char {
    let c = unsafe { cstr_to_str(cred) };
    to_c_json(spotify::fetch_user_playlists(&API_HTTP, c))
}

/// Imports tracks from a Spotify playlist/album/track URL or `"liked"` collection.
///
/// # Safety
/// All pointer arguments must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_spotify_import(
    url_or_id: *const c_char,
    cred: *const c_char,
) -> *mut c_char {
    let u = unsafe { cstr_to_str(url_or_id) };
    let c = unsafe { cstr_to_str(cred) };
    to_c_json(spotify::import_collection(&API_HTTP, u, c))
}

/// Matches Spotify tracks against YouTube Music and optionally saves them as a YTM playlist.
///
/// # Safety
/// All pointer arguments must be null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cobham_spotify_sync(
    ytm_cookie: *const c_char,
    lang: *const c_char,
    playlist_title: *const c_char,
    tracks_json: *const c_char,
    save_to_playlist: i32,
) -> *mut c_char {
    let c = unsafe { cstr_to_str(ytm_cookie) };
    let l = unsafe { cstr_to_str(lang) };
    let t = unsafe { cstr_to_str(playlist_title) };
    let tj = unsafe { cstr_to_str(tracks_json) };
    let tracks: Vec<spotify::SpotifyTrack> = match serde_json::from_str(tj) {
        Ok(v) => v,
        Err(e) => return to_c_json::<spotify::SpotifySyncResult>(Err(e.to_string())),
    };
    let client = api_client(c, l);
    to_c_json(spotify::sync_tracks_to_ytm(
        &client,
        t,
        &tracks,
        save_to_playlist != 0,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_rejects_invalid_video_id_and_frees_cleanly() {
        let bad_id = CString::new("../bad").unwrap();
        let quality = CString::new("high").unwrap();
        let empty = CString::new("").unwrap();
        let ptr =
            unsafe { cobham_resolve_stream_v2(empty.as_ptr(), bad_id.as_ptr(), quality.as_ptr()) };
        assert!(!ptr.is_null());
        let text = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
        unsafe { cobham_free_string(ptr) };
        assert!(text.contains(r#""error""#), "unexpected envelope: {text}");
    }

    #[test]
    fn ffi_library_endpoints_require_sign_in() {
        let empty = CString::new("").unwrap();
        let lang = CString::new("en").unwrap();
        let ptr = unsafe { cobham_liked_songs(empty.as_ptr(), lang.as_ptr()) };
        let text = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
        unsafe { cobham_free_string(ptr) };
        assert!(
            text.contains(r#""error""#),
            "expected sign-in error: {text}"
        );
    }

    #[test]
    fn ffi_eq_presets_and_sponsorblock_validation() {
        let eq_ptr = cobham_eq_presets();
        let eq_json = unsafe { CStr::from_ptr(eq_ptr) }
            .to_str()
            .unwrap()
            .to_owned();
        unsafe { cobham_free_string(eq_ptr) };
        assert!(eq_json.contains("bass_boost"));
        assert!(eq_json.contains("16000"));
        assert!(eq_json.contains("cathedral"));
        assert!(eq_json.contains("karaoke"));

        let bad_id = CString::new("../oops").unwrap();
        let sb_ptr = unsafe { cobham_sponsorblock(bad_id.as_ptr()) };
        let sb_json = unsafe { CStr::from_ptr(sb_ptr) }
            .to_str()
            .unwrap()
            .to_owned();
        unsafe { cobham_free_string(sb_ptr) };
        assert!(sb_json.contains(r#""error""#));

        assert_eq!(normalize_hl("vi-VN"), "vi");
        assert_eq!(normalize_hl("zh-TW"), "zh-TW");
        assert_eq!(normalize_hl("zh-Hans"), "zh-CN");
        assert_eq!(normalize_hl("en-US"), "en");
    }

    #[test]
    fn ffi_audio_stream_handles_invalid_and_closed_safely() {
        let empty = CString::new("").unwrap();
        let open_ptr = unsafe { cobham_audio_stream_open(empty.as_ptr(), empty.as_ptr(), 0.0) };
        let open_json = unsafe { CStr::from_ptr(open_ptr) }
            .to_str()
            .unwrap()
            .to_owned();
        unsafe { cobham_free_string(open_ptr) };
        assert!(open_json.contains(r#""error""#));

        let mut buf = [0.0_f32; 64];
        assert_eq!(
            unsafe { cobham_audio_stream_read(999_999, buf.as_mut_ptr(), 64) },
            -1
        );
        assert!(cobham_audio_stream_seek(999_999, 10.0) < 0.0);
        cobham_audio_stream_close(999_999);
    }
}
