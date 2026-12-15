import CobhamFFI
import Foundation

enum CoreBridgeError: LocalizedError {
    case nullResponse
    case rust(String)

    var errorDescription: String? {
        switch self {
        case .nullResponse: return "Rust core returned an empty response."
        case .rust(let message): return message
        }
    }
}

/// Async Swift bridge calling the statically linked `cobham-ios-ffi` Rust core.
enum CoreBridge {
    private static func decode<T: Decodable>(_ rawPtr: UnsafeMutablePointer<CChar>?) throws -> T {
        guard let rawPtr else { throw CoreBridgeError.nullResponse }
        defer { cobham_free_string(rawPtr) }
        let json = String(cString: rawPtr)
        let env = try JSONDecoder().decode(FFIEnvelope<T>.self, from: Data(json.utf8))
        if let value = env.ok {
            return value
        }
        throw CoreBridgeError.rust(env.error ?? "Unknown core error")
    }

    private static func decodeOptional<T: Decodable>(_ rawPtr: UnsafeMutablePointer<CChar>?) throws -> T? {
        guard let rawPtr else { throw CoreBridgeError.nullResponse }
        defer { cobham_free_string(rawPtr) }
        let json = String(cString: rawPtr)
        let env = try JSONDecoder().decode(FFIEnvelope<T>.self, from: Data(json.utf8))
        if let err = env.error {
            throw CoreBridgeError.rust(err)
        }
        return env.ok
    }

    static func home(cookie: String = "", lang: String = "en", gl: String = "", moodParams: String = "") async throws -> MusicFeed {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_home_v2(cookie, lang, gl, moodParams))
        }.value
    }

    static func explore(cookie: String = "", lang: String = "en", gl: String = "") async throws -> MusicFeed {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_explore_v2(cookie, lang, gl))
        }.value
    }

    static func moods(cookie: String = "", lang: String = "en", gl: String = "") async throws -> [MoodGroup] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_moods(cookie, lang, gl))
        }.value
    }

    static func moodCategory(params: String, cookie: String = "", lang: String = "en", gl: String = "") async throws -> MusicFeed {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_mood_category(cookie, lang, gl, params))
        }.value
    }

    static func search(query: String, filter: String = "songs", cookie: String = "", lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_search(cookie, lang, query, filter))
        }.value
    }

    static func searchSuggestions(query: String, cookie: String = "", lang: String = "en") async throws -> [String] {
        try await Task.detached(priority: .utility) {
            try decode(cobham_search_suggestions(cookie, lang, query))
        }.value
    }

    static func browse(browseId: String, cookie: String = "", lang: String = "en") async throws -> BrowsePage {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_browse(cookie, lang, browseId))
        }.value
    }

    static func radio(videoId: String, cookie: String = "", lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_radio(cookie, lang, videoId))
        }.value
    }

    static func likedSongs(cookie: String, lang: String = "en") async throws -> BrowsePage {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_liked_songs(cookie, lang))
        }.value
    }

    static func libraryPlaylists(cookie: String, lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_library_playlists(cookie, lang))
        }.value
    }

    static func libraryAlbums(cookie: String, lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_library_albums(cookie, lang))
        }.value
    }

    static func libraryArtists(cookie: String, lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_library_artists(cookie, lang))
        }.value
    }

    static func libraryPodcasts(cookie: String, lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_library_podcasts(cookie, lang))
        }.value
    }

    static func uploads(cookie: String, lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_uploads(cookie, lang))
        }.value
    }

    static func history(cookie: String, lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_history(cookie, lang))
        }.value
    }

    static func account(cookie: String, lang: String = "en") async throws -> AccountInfo? {
        try await Task.detached(priority: .utility) {
            try decodeOptional(cobham_account(cookie, lang))
        }.value
    }

    @discardableResult
    static func setLike(videoId: String, like: Bool, cookie: String, lang: String = "en") async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_set_like(cookie, lang, videoId, like ? 1 : 0))
        }.value
    }

    static func createPlaylist(title: String, seedVideoId: String = "", cookie: String, lang: String = "en") async throws -> String {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_create_playlist(cookie, lang, title, seedVideoId))
        }.value
    }

    @discardableResult
    static func editPlaylist(playlistId: String, title: String, description: String, cookie: String, lang: String = "en") async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_edit_playlist(cookie, lang, playlistId, title, description))
        }.value
    }

    @discardableResult
    static func deletePlaylist(playlistId: String, cookie: String, lang: String = "en") async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_delete_playlist(cookie, lang, playlistId))
        }.value
    }

    @discardableResult
    static func addToPlaylist(playlistId: String, videoId: String, cookie: String, lang: String = "en") async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_add_to_playlist(cookie, lang, playlistId, videoId))
        }.value
    }

    @discardableResult
    static func removeFromPlaylist(playlistId: String, videoId: String, setVideoId: String, cookie: String, lang: String = "en") async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_remove_from_playlist(cookie, lang, playlistId, videoId, setVideoId))
        }.value
    }

    static func playlistsWithVideo(videoId: String, cookie: String, lang: String = "en") async throws -> [String] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_playlists_with_video(cookie, lang, videoId))
        }.value
    }

    @discardableResult
    static func setSubscribed(channelId: String, subscribe: Bool, cookie: String, lang: String = "en") async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_set_subscribed(cookie, lang, channelId, subscribe ? 1 : 0))
        }.value
    }

    @discardableResult
    static func saveCollection(browseId: String, save: Bool, cookie: String, lang: String = "en") async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_save_collection(cookie, lang, browseId, save ? 1 : 0))
        }.value
    }

    static func trackDetails(item: MusicItem, cookie: String = "", lang: String = "en") async throws -> TrackDetails {
        try await Task.detached(priority: .utility) {
            try decode(
                cobham_track_details(
                    cookie,
                    lang,
                    item.videoId,
                    item.title,
                    item.artists,
                    item.artistId,
                    item.duration
                )
            )
        }.value
    }

    static func resolveStream(videoId: String, quality: AudioQualityOption, cookie: String = "") async throws -> ResolvedStream {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_resolve_stream_v2(cookie, videoId, quality.rawValue))
        }.value
    }

    static func artistPage(artistId: String, cookie: String = "", lang: String = "en") async throws -> ArtistPage {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_artist_page(cookie, lang, artistId))
        }.value
    }

    static func related(videoId: String, cookie: String = "", lang: String = "en") async throws -> [MusicShelf] {
        try await Task.detached(priority: .utility) {
            try decode(cobham_related(cookie, lang, videoId))
        }.value
    }

    static func translateLyrics(videoId: String, lines: [String], targetLang: String) async throws -> LyricsExtras {
        let data = try JSONEncoder().encode(lines)
        let json = String(data: data, encoding: .utf8) ?? "[]"
        return try await Task.detached(priority: .utility) {
            try decode(cobham_translate_lyrics(videoId, json, targetLang))
        }.value
    }

    static func sponsorBlock(videoId: String) async -> [SponsorSegment] {
        (try? await Task.detached(priority: .utility) {
            try decode(cobham_sponsorblock(videoId)) as [SponsorSegment]
        }.value) ?? []
    }

    static func eqPresets() -> EqPresetsPayload? {
        try? decode(cobham_eq_presets())
    }

    static func themeCatalog() -> ThemeCatalogPayload? {
        try? decode(cobham_theme_catalog())
    }

    static func occasionCatalog() -> [OccasionSpec] {
        (try? decode(cobham_occasion_catalog()) as [OccasionSpec]) ?? []
    }

    static func activeOccasion(
        year: Int32,
        month: UInt8,
        day: UInt8,
        mode: String,
        manualId: String,
        birthdayMonth: UInt8,
        birthdayDay: UInt8
    ) -> ActiveOccasionResult? {
        try? decode(
            cobham_active_occasion(year, month, day, mode, manualId, birthdayMonth, birthdayDay)
        )
    }

    static func openAudioStream(hlsURL: String, userAgent: String, startSecs: Double) async throws -> OpenAudioStreamInfo {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_audio_stream_open(hlsURL, userAgent, startSecs))
        }.value
    }

    static func openAudioStreamWithRefresh(
        hlsURL: String,
        userAgent: String,
        startSecs: Double,
        videoId: String,
        cookie: String,
        quality: AudioQualityOption
    ) async throws -> OpenAudioStreamInfo {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_audio_stream_open_v2(hlsURL, userAgent, startSecs, videoId, cookie, quality.rawValue))
        }.value
    }

    @discardableResult
    static func setPoToken(poToken: String, visitorData: String = "", ttlSecs: UInt64 = 21_600) async throws -> PoTokenStatus {
        try await Task.detached(priority: .utility) {
            try decode(cobham_set_po_token(poToken, visitorData, ttlSecs))
        }.value
    }

    @discardableResult
    static func clearPoToken() async -> PoTokenStatus? {
        try? await Task.detached(priority: .utility) {
            try decode(cobham_clear_po_token())
        }.value
    }

    static func streamHealth() async -> StreamHealthReport? {
        try? await Task.detached(priority: .utility) {
            try decode(cobham_stream_health())
        }.value
    }

    static func readAudioStream(handle: UInt64, buffer: inout [Float]) -> Int32 {
        let count = UInt32(buffer.count)
        return buffer.withUnsafeMutableBufferPointer { ptr in
            guard let base = ptr.baseAddress else { return -1 }
            return cobham_audio_stream_read(handle, base, count)
        }
    }

    static func seekAudioStream(handle: UInt64, targetSecs: Double) -> Double {
        cobham_audio_stream_seek(handle, targetSecs)
    }

    static func closeAudioStream(handle: UInt64) {
        cobham_audio_stream_close(handle)
    }

    static func spotifyProfile(cred: String) async throws -> SpotifyProfile {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_spotify_profile(cred))
        }.value
    }

    static func spotifyPlaylists(cred: String) async throws -> [SpotifyCollection] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_spotify_playlists(cred))
        }.value
    }

    static func spotifyImport(urlOrId: String, cred: String = "") async throws -> SpotifyPlaylistTracks {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_spotify_import(urlOrId, cred))
        }.value
    }

    static func spotifySync(
        ytmCookie: String,
        lang: String,
        playlistTitle: String,
        tracks: [SpotifyTrack],
        saveToPlaylist: Bool
    ) async throws -> SpotifySyncResult {
        let data = try JSONEncoder().encode(tracks)
        let json = String(data: data, encoding: .utf8) ?? "[]"
        return try await Task.detached(priority: .userInitiated) {
            try decode(cobham_spotify_sync(ytmCookie, lang, playlistTitle, json, saveToPlaylist ? 1 : 0))
        }.value
    }
}
