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

/// Opens an album, artist, or playlist page by browse_id.
char *cobham_browse(const char *cookie, const char *lang, const char *browse_id);

/// Fetches autoplay radio recommendations seeded by video_id.
char *cobham_radio(const char *cookie, const char *lang, const char *video_id);

/// Fetches synced LRC lyrics (LRCLIB + YouTube fallback) and artist metadata.
char *cobham_track_details(
    const char *cookie,
    const char *lang,
    const char *video_id,
    const char *title,
    const char *artists,
    const char *artist_id,
    const char *duration
);

/// Resolves a direct playable AAC/MP4 stream URL via pure-Rust InnerTube IOS (`quality`: "high" | "medium" | "low").
char *cobham_resolve_stream(const char *video_id, const char *quality);

#ifdef __cplusplus
}
#endif

#endif // COBHAM_FFI_H
