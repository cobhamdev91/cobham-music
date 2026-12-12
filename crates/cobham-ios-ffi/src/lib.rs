//! C-ABI FFI bridge for the native SwiftUI iOS client (`CobhamMusic`).
//!
//! Every exported function returns a heap-allocated UTF-8 JSON C string with
//! shape `{"ok": <payload>}` or `{"error": "<message>"}`. Callers must free
//! every non-null return value via [`cobham_free_string`].
//!
//! HTTP clients are pooled globally via `LazyLock` so consecutive iOS calls
//! reuse TLS sessions and HTTP/2 connections instead of handshaking per call.

use std::ffi::{CStr, CString, c_char};
use std::sync::LazyLock;

use cobham_music::api::{Client, Filter, HttpClient, Item};
use cobham_music::innertube_stream;
use cobham_music::stream::{self, AudioQuality};
use cobham_music::translate;
use serde::Serialize;

static API_HTTP: LazyLock<HttpClient> = LazyLock::new(Client::build_http_client);
static STREAM_HTTP: LazyLock<HttpClient> = LazyLock::new(stream::http_client);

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

fn api_client(cookie: &str, lang: &str) -> Client {
    let hl = if lang.eq_ignore_ascii_case("vi") {
        "vi"
    } else {
        "en"
    };
    Client::with_http_and_lang(API_HTTP.clone(), cookie, hl)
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
}
