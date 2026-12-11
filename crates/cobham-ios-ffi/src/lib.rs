//! C-ABI FFI bridge for the native SwiftUI iOS client (`CobhamMusic`).
//!
//! Every exported function returns a heap-allocated UTF-8 JSON C string with
//! shape `{"ok": <payload>}` or `{"error": "<message>"}`. Callers must free
//! every non-null return value via [`cobham_free_string`].

use std::ffi::{CStr, CString, c_char};

use cobham_music::api::{Client, Filter, Item};
use cobham_music::innertube_stream;
use cobham_music::stream::{self, AudioQuality};
use serde::Serialize;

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
    let client = Client::with_lang(cookie, if lang.is_empty() { "en" } else { lang });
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
    let client = Client::with_lang(cookie, if lang.is_empty() { "en" } else { lang });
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
    let client = Client::with_lang(cookie, if lang.is_empty() { "en" } else { lang });
    to_c_json(client.search(query, filter).map_err(|e| e.to_string()))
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
    let client = Client::with_lang(cookie, if lang.is_empty() { "en" } else { lang });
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
    let client = Client::with_lang(cookie, if lang.is_empty() { "en" } else { lang });
    to_c_json(client.radio(video_id).map_err(|e| e.to_string()))
}

/// Fetches synced lyrics (LRCLIB + YouTube Music fallback) and artist details.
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
    let client = Client::with_lang(cookie, if lang.is_empty() { "en" } else { lang });
    to_c_json(Ok(client.track_details(&item)))
}

/// Resolves a direct playable AAC/MP4 stream URL via pure-Rust InnerTube `IOS` (no `yt-dlp`).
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
    let http = stream::http_client();
    to_c_json(
        innertube_stream::resolve_ios_stream(&http, video_id, quality).map_err(|e| e.to_string()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_rejects_invalid_video_id_and_frees_cleanly() {
        let bad_id = CString::new("../bad").unwrap();
        let quality = CString::new("high").unwrap();
        let ptr = unsafe { cobham_resolve_stream(bad_id.as_ptr(), quality.as_ptr()) };
        assert!(!ptr.is_null());
        let text = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
        unsafe { cobham_free_string(ptr) };
        assert!(text.contains(r#""error""#), "unexpected envelope: {text}");
    }
}
