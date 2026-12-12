#ifndef COBHAM_FFI_H
#define COBHAM_FFI_H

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

#ifdef __cplusplus
}
#endif

#endif // COBHAM_FFI_H
