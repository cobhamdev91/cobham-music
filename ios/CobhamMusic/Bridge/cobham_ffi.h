#ifndef COBHAM_FFI_H
#define COBHAM_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Frees a UTF-8 JSON string returned by any cobham_* function.
void cobham_free_string(char *ptr);

/// Fetches the YouTube Music Home feed as JSON (`{"ok": Feed}` or `{"error": "..."}`).
char *cobham_home(const char *cookie, const char *lang, const char *mood_params);

/// Fetches the YouTube Music Explore feed as JSON.
char *cobham_explore(const char *cookie, const char *lang);

/// Searches YouTube Music (`filter`: "songs" | "videos" | "albums" | "artists" | "playlists").
char *cobham_search(const char *cookie, const char *lang, const char *query, const char *filter);

/// Fetches live search autocomplete suggestions (`{"ok": ["..."]}`).
char *cobham_search_suggestions(const char *cookie, const char *lang, const char *query);

/// Opens an album, artist, or playlist page by browse_id.
char *cobham_browse(const char *cookie, const char *lang, const char *browse_id);

/// Fetches autoplay radio recommendations seeded by video_id.
char *cobham_radio(const char *cookie, const char *lang, const char *video_id);

/// Fetches the signed-in user's Liked Songs (`VLLM`).
char *cobham_liked_songs(const char *cookie, const char *lang);

/// Fetches the signed-in user's saved/created playlists.
char *cobham_library_playlists(const char *cookie, const char *lang);

/// Fetches the signed-in user's saved albums.
char *cobham_library_albums(const char *cookie, const char *lang);

/// Fetches the signed-in user's listening history.
char *cobham_history(const char *cookie, const char *lang);

/// Fetches the signed-in user's account profile.
char *cobham_account(const char *cookie, const char *lang);

/// Likes (`like != 0`) or unlikes (`like == 0`) a track on YouTube Music.
char *cobham_set_like(const char *cookie, const char *lang, const char *video_id, int like);

/// Fetches synced LRC lyrics (cache -> LRCLIB -> YouTube fallback) and artist metadata.
char *cobham_track_details(
    const char *cookie,
    const char *lang,
    const char *video_id,
    const char *title,
    const char *artists,
    const char *artist_id,
    const char *duration
);

/// Fetches a rich Artist profile page (top songs, albums/singles, bio).
char *cobham_artist_page(const char *cookie, const char *lang, const char *artist_id);

/// Fetches Related shelves for a track.
char *cobham_related(const char *cookie, const char *lang, const char *video_id);

/// Translates and romanizes a JSON string array of lyric lines into target_lang.
char *cobham_translate_lyrics(const char *video_id, const char *lines_json, const char *target_lang);

/// Resolves a direct playable AAC/MP4 + HLS stream URL anonymously.
char *cobham_resolve_stream(const char *video_id, const char *quality);

/// Resolves a direct playable AAC/MP4 + HLS stream URL with optional session cookie and loudness metadata.
char *cobham_resolve_stream_v2(const char *cookie, const char *video_id, const char *quality);

/// Resolves an offline-download audio stream prioritizing progressive-friendly clients (ANDROID_VR first),
/// skipping any comma-separated exclude_clients that already returned HTTP 403 / 1 MiB cutoff.
char *cobham_resolve_download_stream(
    const char *cookie,
    const char *video_id,
    const char *quality,
    const char *exclude_clients
);

/// Reports a googlevideo HTTP 403 / 410 / 1 MiB cutoff failure for client_id into the shared circuit breaker.
char *cobham_report_stream_failure(const char *client_id, const char *failure_kind);

/// Downloads an Apple HLS audio stream (.m3u8) and remuxes its AAC segments into a plain .m4a file.
char *cobham_download_hls_to_m4a(const char *hls_url, const char *user_agent, const char *dest_path);

/// Fetches Home feed with explicit content country (gl).
char *cobham_home_v2(const char *cookie, const char *lang, const char *gl, const char *mood_params);

/// Fetches Explore feed with explicit content country (gl).
char *cobham_explore_v2(const char *cookie, const char *lang, const char *gl);

/// Fetches Moods & Genres tile groups.
char *cobham_moods(const char *cookie, const char *lang, const char *gl);

/// Fetches Mood or Genre category feed by params.
char *cobham_mood_category(const char *cookie, const char *lang, const char *gl, const char *params);

/// Fetches the signed-in user's subscribed/library artists.
char *cobham_library_artists(const char *cookie, const char *lang);

/// Fetches the signed-in user's saved podcasts.
char *cobham_library_podcasts(const char *cookie, const char *lang);

/// Fetches the signed-in user's privately uploaded tracks.
char *cobham_uploads(const char *cookie, const char *lang);

/// Creates a private playlist (video_id may be empty).
char *cobham_create_playlist(const char *cookie, const char *lang, const char *title, const char *video_id);

/// Updates a playlist's title and description.
char *cobham_edit_playlist(const char *cookie, const char *lang, const char *playlist_id, const char *title, const char *description);

/// Deletes a user-owned playlist.
char *cobham_delete_playlist(const char *cookie, const char *lang, const char *playlist_id);

/// Adds video_id to playlist_id.
char *cobham_add_to_playlist(const char *cookie, const char *lang, const char *playlist_id, const char *video_id);

/// Removes video_id (optional set_video_id) from playlist_id.
char *cobham_remove_from_playlist(const char *cookie, const char *lang, const char *playlist_id, const char *video_id, const char *set_video_id);

/// Returns playlist IDs containing video_id.
char *cobham_playlists_with_video(const char *cookie, const char *lang, const char *video_id);

/// Subscribes (subscribe != 0) or unsubscribes an artist channel.
char *cobham_set_subscribed(const char *cookie, const char *lang, const char *channel_id, int subscribe);

/// Saves (save != 0) or removes an album or playlist.
char *cobham_save_collection(const char *cookie, const char *lang, const char *browse_id, int save);

/// Fetches SponsorBlock skip segments for video_id.
char *cobham_sponsorblock(const char *video_id);

/// Returns shared 10-band Equalizer frequencies, preset curves, and acoustic space presets.
char *cobham_eq_presets(void);

/// Opens a gapless HLS AAC streaming PCM decoder positioned at `start_secs`.
/// Returns JSON `{"ok": {"handle", "sample_rate", "channels", "duration_secs", "actual_start_secs"}}`.
char *cobham_audio_stream_open(const char *hls_url, const char *user_agent, double start_secs);

/// Opens a gapless HLS AAC streaming PCM decoder with mid-stream HTTP 403/410 auto-refresh.
char *cobham_audio_stream_open_v2(
    const char *hls_url,
    const char *user_agent,
    double start_secs,
    const char *video_id,
    const char *cookie,
    const char *quality
);

/// Stores a WebView-minted Proof-of-Origin (PO) token in the shared core cache.
char *cobham_set_po_token(const char *po_token, const char *visitor_data, uint64_t ttl_secs);

/// Clears any cached PO-Token in the shared core store.
char *cobham_clear_po_token(void);

/// Returns current PO-Token + InnerTube client circuit breaker health diagnostics.
char *cobham_stream_health(void);

/// Returns the shared catalog of 14 cross-platform theme presets and 8 accent presets.
char *cobham_theme_catalog(void);

/// Returns all 15 seasonal, holiday, and birthday atmosphere specifications.
char *cobham_occasion_catalog(void);

/// Resolves the active seasonal/holiday/birthday atmosphere for a local calendar date.
char *cobham_active_occasion(
    int32_t year,
    uint8_t month,
    uint8_t day,
    const char *mode,
    const char *manual_id,
    uint8_t birthday_month,
    uint8_t birthday_day
);

/// Reads interleaved f32 PCM samples into `out_pcm` (capacity `max_samples` floats).
/// Returns frames written (> 0), 0 at EOF, or -1 on error/cancellation.
int32_t cobham_audio_stream_read(uint64_t handle, float *out_pcm, uint32_t max_samples);

/// Seeks an open HLS audio stream to `target_secs`. Returns landed seconds (>= 0) or -1 on error.
double cobham_audio_stream_seek(uint64_t handle, double target_secs);

/// Cancels and closes an open HLS audio stream handle.
void cobham_audio_stream_close(uint64_t handle);

/// Fetches the connected Spotify account profile using an sp_dc cookie or Bearer token.
char *cobham_spotify_profile(const char *cred);

/// Fetches the connected Spotify user's Liked Songs shortcut and personal playlists.
char *cobham_spotify_playlists(const char *cred);

/// Imports tracks from a Spotify playlist/album/track URL or "liked".
char *cobham_spotify_import(const char *url_or_id, const char *cred);

/// Matches Spotify tracks on YouTube Music and optionally creates a YTM playlist.
char *cobham_spotify_sync(
    const char *ytm_cookie,
    const char *lang,
    const char *playlist_title,
    const char *tracks_json,
    int save_to_playlist
);

#ifdef __cplusplus
}
#endif

#endif // COBHAM_FFI_H
