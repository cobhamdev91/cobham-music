//! JNI bridge exposing the pure-Rust `cobham-core` engine to Android (`com.cobham.music.core.NativeCore`).
//!
//! Every JSON method returns a UTF-8 `java.lang.String` with envelope shape
//! `{"ok": <payload>}` or `{"error": "<message>"}`, matching `cobham-ios-ffi`.
//! All entrypoints are shielded with `catch_unwind` so a Rust panic never aborts the Android JVM.

use cobham_core::api::Item;
use cobham_core::eq;
use cobham_core::innertube_stream;
use cobham_core::mobile_facade::{
    self, API_HTTP, STREAM_HTTP, api_client, api_client_gl, parse_filter, parse_quality,
};
use cobham_core::sponsorblock;
use cobham_core::spotify;
use cobham_core::translate;
use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jlong, jstring};
use serde::Serialize;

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

fn guarded_jjson<T, F>(env: &mut JNIEnv<'_>, f: F) -> jstring
where
    T: Serialize,
    F: FnOnce() -> Result<T, String>,
{
    let res = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("unknown panic");
            Err(format!("core panic: {msg}"))
        }
    };
    to_jjson(env, res)
}

fn jstr(env: &mut JNIEnv<'_>, s: JString<'_>) -> String {
    if s.is_null() {
        return String::new();
    }
    env.get_string(&s).map(|js| js.into()).unwrap_or_default()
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
    guarded_jjson(&mut env, move || {
        let mood_opt = (!m.is_empty()).then_some(m.as_str());
        api_client_gl(&c, &l, &g)
            .home(mood_opt)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client_gl(&c, &l, &g)
            .explore()
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client_gl(&c, &l, &g).moods().map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client_gl(&c, &l, &g)
            .mood_category(&p)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l).search(&q, f).map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .search_suggestions(&q)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l).browse(&b).map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l).radio(&v).map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l).liked_songs().map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .library_playlists()
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .library_albums()
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .library_artists()
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l).history().map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l).account().map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .set_like(&v, liked)
            .map(|()| liked)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        let vid_opt = (!v.is_empty()).then_some(v.as_str());
        api_client(&c, &l)
            .create_playlist(&t, vid_opt)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .add_to_playlist(&p, &v)
            .map(|()| true)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .remove_from_playlist(&p, &v, &sv)
            .map(|()| true)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .playlists_with_video(&v)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(
        &mut env,
        move || Ok(api_client(&c, &l).track_details(&item)),
    )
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l)
            .artist_page(&a)
            .map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        api_client(&c, &l).related(&v).map_err(|e| e.to_string())
    })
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
    guarded_jjson(&mut env, move || {
        let lines: Vec<String> = serde_json::from_str(&lj).map_err(|e| e.to_string())?;
        translate::fetch_extras(&API_HTTP, &v, &lines, &tl)
            .ok_or_else(|| "translation unavailable".to_owned())
    })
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
    guarded_jjson(&mut env, move || {
        innertube_stream::resolve_ios_stream_with_cookie(&STREAM_HTTP, &c, &v, q)
            .map_err(|e| e.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_sponsorBlock(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    video_id: JString<'_>,
) -> jstring {
    let v = jstr(&mut env, video_id);
    guarded_jjson(&mut env, move || {
        sponsorblock::fetch_segments(&API_HTTP, &v).map_err(|e| e.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_eqPresets(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
) -> jstring {
    guarded_jjson(&mut env, || Ok(eq::presets_payload()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_spotifyProfile(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cred: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cred);
    guarded_jjson(&mut env, move || spotify::fetch_profile(&API_HTTP, &c))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_spotifyPlaylists(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    cred: JString<'_>,
) -> jstring {
    let c = jstr(&mut env, cred);
    guarded_jjson(&mut env, move || {
        spotify::fetch_user_playlists(&API_HTTP, &c)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_spotifyImport(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    url_or_id: JString<'_>,
    cred: JString<'_>,
) -> jstring {
    let u = jstr(&mut env, url_or_id);
    let c = jstr(&mut env, cred);
    guarded_jjson(&mut env, move || {
        spotify::import_collection(&API_HTTP, &u, &c)
    })
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_spotifySync(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    ytm_cookie: JString<'_>,
    lang: JString<'_>,
    playlist_title: JString<'_>,
    tracks_json: JString<'_>,
    save_to_playlist: jboolean,
) -> jstring {
    let c = jstr(&mut env, ytm_cookie);
    let l = jstr(&mut env, lang);
    let t = jstr(&mut env, playlist_title);
    let tj = jstr(&mut env, tracks_json);
    let save = save_to_playlist != 0;
    guarded_jjson(&mut env, move || {
        let tracks: Vec<spotify::SpotifyTrack> =
            serde_json::from_str(&tj).map_err(|e| e.to_string())?;
        let client = api_client(&c, &l);
        spotify::sync_tracks_to_ytm(&client, &t, &tracks, save)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_setPoToken(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    po_token: JString<'_>,
    visitor_data: JString<'_>,
    ttl_secs: jlong,
) -> jstring {
    let tok = jstr(&mut env, po_token);
    let vd = jstr(&mut env, visitor_data);
    let ttl = ttl_secs.max(0) as u64;
    guarded_jjson(&mut env, move || {
        mobile_facade::set_webview_po_token(&tok, &vd, ttl)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_clearPoToken(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
) -> jstring {
    guarded_jjson(&mut env, || Ok(mobile_facade::clear_po_token()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_streamHealth(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
) -> jstring {
    guarded_jjson(&mut env, || Ok(mobile_facade::stream_health_report()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_themeCatalog(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
) -> jstring {
    guarded_jjson(&mut env, || Ok(mobile_facade::theme_catalog()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_occasionCatalog(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
) -> jstring {
    guarded_jjson(&mut env, || Ok(mobile_facade::occasion_catalog()))
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "system" fn Java_com_cobham_music_core_NativeCore_activeOccasion(
    mut env: JNIEnv<'_>,
    _cls: JClass<'_>,
    year: jint,
    month: jint,
    day: jint,
    mode: JString<'_>,
    manual_id: JString<'_>,
    birthday_month: jint,
    birthday_day: jint,
) -> jstring {
    let mode_s = jstr(&mut env, mode);
    let manual_s = jstr(&mut env, manual_id);
    let m = month.clamp(1, 12) as u8;
    let d = day.clamp(1, 31) as u8;
    let bm = birthday_month.clamp(0, 12) as u8;
    let bd = birthday_day.clamp(0, 31) as u8;
    guarded_jjson(&mut env, move || {
        Ok(mobile_facade::resolve_active_occasion(
            year, m, d, &mode_s, &manual_s, bm, bd,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobham_core::mobile_facade::normalize_hl;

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

    #[test]
    fn encodes_stream_health_and_po_token_lifecycle() {
        let _ = mobile_facade::clear_po_token();
        let st = mobile_facade::set_webview_po_token("MnS-android_jni_test", "Cgt2aXNpdG9y", 300)
            .unwrap();
        let st_json = encode_json(Ok(st));
        assert!(st_json.contains(r#""active":true"#));
        let health_json = encode_json(Ok(mobile_facade::stream_health_report()));
        assert!(health_json.contains("vision_os"));
        assert!(health_json.contains("android_vr"));
        let _ = mobile_facade::clear_po_token();
    }

    #[test]
    fn encodes_theme_and_occasion_catalogs() {
        let themes_json = encode_json(Ok(mobile_facade::theme_catalog()));
        assert!(themes_json.contains("spinning_vinyl"));
        assert!(themes_json.contains("dynamic_cover"));

        let occ_json = encode_json(Ok(mobile_facade::resolve_active_occasion(
            2025, 11, 20, "auto", "", 0, 0,
        )));
        assert!(occ_json.contains("teachers_day"));
    }
}
