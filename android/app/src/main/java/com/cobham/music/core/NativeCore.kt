package com.cobham.music.core

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.KSerializer
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.builtins.serializer
import kotlinx.serialization.json.Json

object NativeCore {
    init {
        System.loadLibrary("cobham_android_jni")
    }

    @JvmStatic external fun home(cookie: String, lang: String, gl: String, moodParams: String): String
    @JvmStatic external fun explore(cookie: String, lang: String, gl: String): String
    @JvmStatic external fun moods(cookie: String, lang: String, gl: String): String
    @JvmStatic external fun moodCategory(cookie: String, lang: String, gl: String, params: String): String
    @JvmStatic external fun search(cookie: String, lang: String, query: String, filter: String): String
    @JvmStatic external fun searchSuggestions(cookie: String, lang: String, query: String): String
    @JvmStatic external fun browse(cookie: String, lang: String, browseId: String): String
    @JvmStatic external fun radio(cookie: String, lang: String, videoId: String): String
    @JvmStatic external fun likedSongs(cookie: String, lang: String): String
    @JvmStatic external fun libraryPlaylists(cookie: String, lang: String): String
    @JvmStatic external fun libraryAlbums(cookie: String, lang: String): String
    @JvmStatic external fun libraryArtists(cookie: String, lang: String): String
    @JvmStatic external fun history(cookie: String, lang: String): String
    @JvmStatic external fun account(cookie: String, lang: String): String
    @JvmStatic external fun setLike(cookie: String, lang: String, videoId: String, like: Boolean): String
    @JvmStatic external fun createPlaylist(cookie: String, lang: String, title: String, videoId: String): String
    @JvmStatic external fun addToPlaylist(cookie: String, lang: String, playlistId: String, videoId: String): String
    @JvmStatic external fun removeFromPlaylist(
        cookie: String,
        lang: String,
        playlistId: String,
        videoId: String,
        setVideoId: String,
    ): String
    @JvmStatic external fun playlistsWithVideo(cookie: String, lang: String, videoId: String): String
    @JvmStatic external fun trackDetails(
        cookie: String,
        lang: String,
        videoId: String,
        title: String,
        artists: String,
        artistId: String,
        duration: String,
    ): String
    @JvmStatic external fun artistPage(cookie: String, lang: String, artistId: String): String
    @JvmStatic external fun related(cookie: String, lang: String, videoId: String): String
    @JvmStatic external fun translateLyrics(videoId: String, linesJson: String, targetLang: String): String
    @JvmStatic external fun resolveStream(cookie: String, videoId: String, quality: String): String
    @JvmStatic external fun sponsorBlock(videoId: String): String
    @JvmStatic external fun eqPresets(): String
    @JvmStatic external fun spotifyProfile(cred: String): String
    @JvmStatic external fun spotifyPlaylists(cred: String): String
    @JvmStatic external fun spotifyImport(urlOrId: String, cred: String): String
    @JvmStatic external fun spotifySync(
        ytmCookie: String,
        lang: String,
        playlistTitle: String,
        tracksJson: String,
        saveToPlaylist: Boolean,
    ): String
    @JvmStatic external fun setPoToken(poToken: String, visitorData: String, ttlSecs: Long): String
    @JvmStatic external fun clearPoToken(): String
    @JvmStatic external fun streamHealth(): String
    @JvmStatic external fun themeCatalog(): String
    @JvmStatic external fun occasionCatalog(): String
    @JvmStatic external fun activeOccasion(
        year: Int,
        month: Int,
        day: Int,
        mode: String,
        manualId: String,
        birthdayMonth: Int,
        birthdayDay: Int,
    ): String
}

object CoreBridge {
    val json = Json {
        ignoreUnknownKeys = true
        coerceInputValues = true
        isLenient = true
    }

    private fun <T> decodeEnvelope(raw: String, serializer: KSerializer<T>): Result<T> {
        return runCatching {
            val env = json.decodeFromString(FfiEnvelope.serializer(serializer), raw)
            if (env.error != null) {
                throw IllegalStateException(env.error)
            }
            env.ok ?: throw IllegalStateException("Empty response from core")
        }
    }

    suspend fun home(cookie: String, lang: String, gl: String, moodParams: String = ""): Result<MusicFeed> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.home(cookie, lang, gl, moodParams), MusicFeed.serializer())
        }

    suspend fun explore(cookie: String, lang: String, gl: String): Result<List<MusicShelf>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.explore(cookie, lang, gl), MusicFeed.serializer()).map { it.shelves }
        }

    suspend fun moods(cookie: String, lang: String, gl: String): Result<List<MoodGroup>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.moods(cookie, lang, gl), ListSerializer(MoodGroup.serializer()))
        }

    suspend fun moodCategory(cookie: String, lang: String, gl: String, params: String): Result<List<MusicShelf>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.moodCategory(cookie, lang, gl, params), MusicFeed.serializer()).map { it.shelves }
        }

    suspend fun search(cookie: String, lang: String, query: String, filter: SearchFilterOption): Result<List<MusicItem>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.search(cookie, lang, query, filter.raw), ListSerializer(MusicItem.serializer()))
        }

    suspend fun searchSuggestions(cookie: String, lang: String, query: String): Result<List<String>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.searchSuggestions(cookie, lang, query), ListSerializer(String.serializer()))
        }

    suspend fun browse(cookie: String, lang: String, browseId: String): Result<BrowsePage> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.browse(cookie, lang, browseId), BrowsePage.serializer())
        }

    suspend fun radio(cookie: String, lang: String, videoId: String): Result<List<MusicItem>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.radio(cookie, lang, videoId), ListSerializer(MusicItem.serializer()))
        }

    suspend fun likedSongs(cookie: String, lang: String): Result<List<MusicItem>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.likedSongs(cookie, lang), BrowsePage.serializer()).map { it.items }
        }

    suspend fun libraryPlaylists(cookie: String, lang: String): Result<List<MusicItem>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.libraryPlaylists(cookie, lang), ListSerializer(MusicItem.serializer()))
        }

    suspend fun libraryAlbums(cookie: String, lang: String): Result<List<MusicItem>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.libraryAlbums(cookie, lang), ListSerializer(MusicItem.serializer()))
        }

    suspend fun libraryArtists(cookie: String, lang: String): Result<List<MusicItem>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.libraryArtists(cookie, lang), ListSerializer(MusicItem.serializer()))
        }

    suspend fun history(cookie: String, lang: String): Result<List<MusicItem>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.history(cookie, lang), ListSerializer(MusicItem.serializer()))
        }

    suspend fun account(cookie: String, lang: String): Result<AccountInfo> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.account(cookie, lang), AccountInfo.serializer())
        }

    suspend fun setLike(cookie: String, lang: String, videoId: String, like: Boolean): Result<Boolean> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.setLike(cookie, lang, videoId, like), Boolean.serializer())
        }

    suspend fun createPlaylist(cookie: String, lang: String, title: String, videoId: String = ""): Result<String> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.createPlaylist(cookie, lang, title, videoId), String.serializer())
        }

    suspend fun addToPlaylist(cookie: String, lang: String, playlistId: String, videoId: String): Result<Boolean> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.addToPlaylist(cookie, lang, playlistId, videoId), Boolean.serializer())
        }

    suspend fun removeFromPlaylist(
        cookie: String,
        lang: String,
        playlistId: String,
        videoId: String,
        setVideoId: String,
    ): Result<Boolean> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(
                NativeCore.removeFromPlaylist(cookie, lang, playlistId, videoId, setVideoId),
                Boolean.serializer(),
            )
        }

    suspend fun playlistsWithVideo(cookie: String, lang: String, videoId: String): Result<List<String>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.playlistsWithVideo(cookie, lang, videoId), ListSerializer(String.serializer()))
        }

    suspend fun trackDetails(cookie: String, lang: String, item: MusicItem): Result<TrackDetails> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(
                NativeCore.trackDetails(
                    cookie,
                    lang,
                    item.videoId,
                    item.title,
                    item.artists,
                    item.artistId,
                    item.duration,
                ),
                TrackDetails.serializer(),
            )
        }

    suspend fun artistPage(cookie: String, lang: String, artistId: String): Result<ArtistPage> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.artistPage(cookie, lang, artistId), ArtistPage.serializer())
        }

    suspend fun related(cookie: String, lang: String, videoId: String): Result<List<MusicShelf>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.related(cookie, lang, videoId), ListSerializer(MusicShelf.serializer()))
        }

    suspend fun translateLyrics(videoId: String, lines: List<String>, targetLang: String): Result<LyricsExtras> =
        withContext(Dispatchers.IO) {
            val encoded = json.encodeToString(ListSerializer(String.serializer()), lines)
            decodeEnvelope(NativeCore.translateLyrics(videoId, encoded, targetLang), LyricsExtras.serializer())
        }

    suspend fun resolveStream(cookie: String, videoId: String, quality: AudioQualityOption): Result<ResolvedStream> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.resolveStream(cookie, videoId, quality.raw), ResolvedStream.serializer())
        }

    suspend fun sponsorBlock(videoId: String): Result<List<SponsorSegment>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.sponsorBlock(videoId), ListSerializer(SponsorSegment.serializer()))
        }

    fun eqPresetsSync(): EqPresetsPayload {
        return decodeEnvelope(NativeCore.eqPresets(), EqPresetsPayload.serializer())
            .getOrElse { EqPresetsPayload() }
    }

    fun themeCatalogSync(): ThemeCatalogPayload {
        return decodeEnvelope(NativeCore.themeCatalog(), ThemeCatalogPayload.serializer())
            .getOrElse { ThemeCatalogPayload() }
    }

    fun occasionCatalogSync(): List<OccasionSpec> {
        return decodeEnvelope(NativeCore.occasionCatalog(), ListSerializer(OccasionSpec.serializer()))
            .getOrElse { emptyList() }
    }

    fun activeOccasionSync(
        year: Int,
        month: Int,
        day: Int,
        mode: String,
        manualId: String,
        birthdayMonth: Int,
        birthdayDay: Int,
    ): ActiveOccasionResult {
        return decodeEnvelope(
            NativeCore.activeOccasion(year, month, day, mode, manualId, birthdayMonth, birthdayDay),
            ActiveOccasionResult.serializer(),
        ).getOrElse { ActiveOccasionResult() }
    }

    suspend fun spotifyProfile(cred: String): Result<SpotifyProfile> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.spotifyProfile(cred), SpotifyProfile.serializer())
        }

    suspend fun spotifyPlaylists(cred: String): Result<List<SpotifyCollection>> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.spotifyPlaylists(cred), ListSerializer(SpotifyCollection.serializer()))
        }

    suspend fun spotifyImport(urlOrId: String, cred: String = ""): Result<SpotifyPlaylistTracks> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.spotifyImport(urlOrId, cred), SpotifyPlaylistTracks.serializer())
        }

    suspend fun spotifySync(
        ytmCookie: String,
        lang: String,
        playlistTitle: String,
        tracks: List<SpotifyTrack>,
        saveToPlaylist: Boolean,
    ): Result<SpotifySyncResult> =
        withContext(Dispatchers.IO) {
            val encoded = json.encodeToString(ListSerializer(SpotifyTrack.serializer()), tracks)
            decodeEnvelope(
                NativeCore.spotifySync(ytmCookie, lang, playlistTitle, encoded, saveToPlaylist),
                SpotifySyncResult.serializer(),
            )
        }

    suspend fun setPoToken(
        poToken: String,
        visitorData: String = "",
        ttlSecs: Long = 21_600L,
    ): Result<PoTokenStatus> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(
                NativeCore.setPoToken(poToken, visitorData, ttlSecs),
                PoTokenStatus.serializer(),
            )
        }

    suspend fun clearPoToken(): Result<PoTokenStatus> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.clearPoToken(), PoTokenStatus.serializer())
        }

    suspend fun streamHealth(): Result<StreamHealthReport> =
        withContext(Dispatchers.IO) {
            decodeEnvelope(NativeCore.streamHealth(), StreamHealthReport.serializer())
        }
}
