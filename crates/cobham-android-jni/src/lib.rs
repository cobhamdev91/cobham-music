//! JNI bridge exposing the pure-Rust `cobham-core` engine to Android (`com.cobham.music.core.NativeCore`).
//!
//! Every JSON method returns a UTF-8 `java.lang.String` with envelope shape
//! `{"ok": <payload>}` or `{"error": "<message>"}`, matching `cobham-ios-ffi`.

use std::sync::LazyLock;

use cobham_core::api::{Client, Filter, HttpClient, Item};
use cobham_core::eq;
use cobham_core::innertube_stream;
use cobham_core::sponsorblock;
use cobham_core::stream::{self, AudioQuality};
use cobham_core::translate;
use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jstring};
use serde::Serialize;

static API_HTTP: LazyLock<HttpClient> = LazyLock::new(Client::build_http_client);
static STREAM_HTTP: LazyLock<HttpClient> = LazyLock::new(stream::http_client);

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Envelope<T: Serialize> {
    Ok(T),
    Error(String),
}

fn encode_json<T: Serialize>(res: Result<T, String>) -> String {
    let env = match res {
        Ok(v) => Envelope::Ok(v),
        Err(e) => Envelope::Error(e),
    };
    serde_json::to_string(&env)
        .unwrap_or_else(|e| format!(r#"{{"error":"serialization failed: {e}"}}"#))
}

fn to_jjson<T: Serialize>(env: &mut JNIEnv<'_>, res: Result<T, String>) -> jstring {
    let json = encode_json(res);
    env.new_string(json)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

fn jstr(env: &mut JNIEnv<'_>, s: JString<'_>) -> String {
    if s.is_null() {
        return String::new();
    }
    env.get_string(&s).map(|js| js.into()).unwrap_or_default()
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

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_home(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    gl: JString<'_>,
    mood_params: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let g = jstr(&mut env, gl);
    let m = jstr(&mut env, mood_params);
    let mood_opt = (!m.is_empty()).then_some(m.as_str());
    let client = api_client_gl(&c, &l, &g);
    to_jjson(&mut env, client.home(mood_opt).map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_explore(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    gl: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let g = jstr(&mut env, gl);
    let client = api_client_gl(&c, &l, &g);
    to_jjson(&mut env, client.explore().map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_moods(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    gl: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let g = jstr(&mut env, gl);
    let client = api_client_gl(&c, &l, &g);
    to_jjson(&mut env, client.moods().map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_moodCategory(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    gl: JString<'_>,
    params: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let g = jstr(&mut env, gl);
    let p = jstr(&mut env, params);
    let client = api_client_gl(&c, &l, &g);
    to_jjson(
        &mut env,
        client.mood_category(&p).map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_search(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    query: JString<'_>,
    filter: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let q = jstr(&mut env, query);
    let f = parse_filter(&jstr(&mut env, filter));
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.search(&q, f).map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_searchSuggestions(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    query: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let q = jstr(&mut env, query);
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client.search_suggestions(&q).map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_browse(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    browse_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let b = jstr(&mut env, browse_id);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.browse(&b).map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_radio(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    video_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let v = jstr(&mut env, video_id);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.radio(&v).map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_likedSongs(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.liked_songs().map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_libraryPlaylists(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client.library_playlists().map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_libraryAlbums(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.library_albums().map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_libraryArtists(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client.library_artists().map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_history(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.history().map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_account(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.account().map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_setLike(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    video_id: JString<'_>,
    like: jboolean,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let v = jstr(&mut env, video_id);
    let liked = like != 0;
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client
            .set_like(&v, liked)
            .map(|()| liked)
            .map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_createPlaylist(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    title: JString<'_>,
    video_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let t = jstr(&mut env, title);
    let v = jstr(&mut env, video_id);
    let vid_opt = (!v.is_empty()).then_some(v.as_str());
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client
            .create_playlist(&t, vid_opt)
            .map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_addToPlaylist(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    playlist_id: JString<'_>,
    video_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let p = jstr(&mut env, playlist_id);
    let v = jstr(&mut env, video_id);
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client
            .add_to_playlist(&p, &v)
            .map(|()| true)
            .map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_removeFromPlaylist(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    playlist_id: JString<'_>,
    video_id: JString<'_>,
    set_video_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let p = jstr(&mut env, playlist_id);
    let v = jstr(&mut env, video_id);
    let sv = jstr(&mut env, set_video_id);
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client
            .remove_from_playlist(&p, &v, &sv)
            .map(|()| true)
            .map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_playlistsWithVideo(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    video_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let v = jstr(&mut env, video_id);
    let client = api_client(&c, &l);
    to_jjson(
        &mut env,
        client.playlists_with_video(&v).map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_trackDetails(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    video_id: JString<'_>,
    title: JString<'_>,
    artists: JString<'_>,
    artist_id: JString<'_>,
    duration: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let item = Item {
        video_id: jstr(&mut env, video_id),
        title: jstr(&mut env, title),
        artists: jstr(&mut env, artists),
        artist_id: jstr(&mut env, artist_id),
        duration: jstr(&mut env, duration),
        ..Item::default()
    };
    let client = api_client(&c, &l);
    to_jjson(&mut env, Ok(client.track_details(&item)))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_artistPage(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    artist_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let a = jstr(&mut env, artist_id);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.artist_page(&a).map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_related(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    lang: JString<'_>,
    video_id: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let l = jstr(&mut env, lang);
    let v = jstr(&mut env, video_id);
    let client = api_client(&c, &l);
    to_jjson(&mut env, client.related(&v).map_err(|e| e.to_string()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_translateLyrics(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    video_id: JString<'_>,
    lines_json: JString<'_>,
    target_lang: JString<'_>,
) -> jstring {
    let v = jstr(&mut env, video_id);
    let lj = jstr(&mut env, lines_json);
    let tl = jstr(&mut env, target_lang);
    let lines: Vec<String> = match serde_json::from_str(&lj) {
        Ok(val) => val,
        Err(e) => return to_jjson::<translate::LyricsExtras>(&mut env, Err(e.to_string())),
    };
    let res = translate::fetch_extras(&API_HTTP, &v, &lines, &tl)
        .ok_or_else(|| "translation unavailable".to_owned());
    to_jjson(&mut env, res)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_resolveStream(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cookie: JString<'_>,
    video_id: JString<'_>,
    quality: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cookie);
    let v = jstr(&mut env, video_id);
    let q = parse_quality(&jstr(&mut env, quality));
    to_jjson(
        &mut env,
        innertube_stream::resolve_ios_stream_with_cookie(&STREAM_HTTP, &c, &v, q)
            .map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_sponsorBlock(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    video_id: JString<'_>,
) -> jstring {
    let v = jstr(&mut env, video_id);
    to_jjson(
        &mut env,
        sponsorblock::fetch_segments(&API_HTTP, &v).map_err(|e| e.to_string()),
    )
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_eqPresets(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
) -> jstring {
    to_jjson::<eq::EqPresetsPayload>(&mut env, Ok(eq::presets_payload()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_eq_catalog_and_normalizes_locales() {
        let json = encode_json(Ok(eq::presets_payload()));
        assert!(json.contains("bass_boost"));
        assert!(json.contains("cathedral"));
        assert!(json.contains("karaoke"));
        assert_eq!(normalize_hl("vi-VN"), "vi");
        assert_eq!(normalize_hl("zh-TW"), "zh-TW");
        assert_eq!(normalize_hl("zh-CN"), "zh-CN");
        assert_eq!(normalize_hl("en-US"), "en");
    }

    #[test]
    fn encodes_error_envelopes() {
        let err = encode_json::<bool>(Err("unauthorized".to_owned()));
        assert_eq!(err, r#"{"error":"unauthorized"}"#);
    }
}
