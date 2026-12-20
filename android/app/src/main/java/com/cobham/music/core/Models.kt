package com.cobham.music.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class FfiEnvelope<T>(
    val ok: T? = null,
    val error: String? = null,
)

@Serializable
data class AccountInfo(
    val name: String = "",
    val handle: String = "",
    val avatar: String = "",
)

@Serializable
data class SavedGoogleAccount(
    val id: String,
    val name: String = "",
    val handle: String = "",
    val avatar: String = "",
    val cookie: String = "",
)

@Serializable
data class MusicItem(
    val kind: String = "Song",
    val title: String = "",
    val artists: String = "",
    @SerialName("artist_id") val artistId: String = "",
    val album: String = "",
    val duration: String = "",
    val subtitle: String = "",
    val thumbnail: String = "",
    @SerialName("video_id") val videoId: String = "",
    @SerialName("browse_id") val browseId: String = "",
    @SerialName("set_video_id") val setVideoId: String = "",
    val explicit: Boolean = false,
) {
    val stableId: String
        get() = if (videoId.isNotEmpty()) videoId else "$browseId-$title"

    val playable: Boolean
        get() = videoId.isNotEmpty()

    val displaySubtitle: String
        get() = when {
            artists.isNotEmpty() && album.isNotEmpty() -> "$artists • $album"
            artists.isNotEmpty() -> artists
            subtitle.isNotEmpty() -> subtitle
            else -> album
        }
}

@Serializable
data class MoodChip(
    val title: String = "",
    val params: String = "",
    val selected: Boolean = false,
)

@Serializable
data class MoodTile(
    val title: String = "",
    val params: String = "",
    val color: Long = 0L,
)

@Serializable
data class MoodGroup(
    val title: String = "",
    val moods: List<MoodTile> = emptyList(),
)

@Serializable
data class MusicShelf(
    val title: String = "",
    val style: String = "",
    val items: List<MusicItem> = emptyList(),
)

@Serializable
data class MusicFeed(
    val chips: List<MoodChip> = emptyList(),
    val shelves: List<MusicShelf> = emptyList(),
)

@Serializable
data class BrowsePage(
    val title: String = "",
    @SerialName("save_id") val saveId: String = "",
    val items: List<MusicItem> = emptyList(),
)

@Serializable
data class ArtistInfo(
    @SerialName("artist_id") val artistId: String = "",
    val name: String = "",
    val banner: String = "",
    @SerialName("monthly_audience") val monthlyAudience: String = "",
    val subscribers: String = "",
    val description: String = "",
)

@Serializable
data class ArtistPage(
    @SerialName("artist_id") val artistId: String = "",
    val name: String = "",
    val banner: String = "",
    @SerialName("monthly_audience") val monthlyAudience: String = "",
    val subscribers: String = "",
    val description: String = "",
    val subscribed: Boolean = false,
    @SerialName("top_songs") val topSongs: List<MusicItem> = emptyList(),
    @SerialName("top_songs_browse_id") val topSongsBrowseId: String = "",
    val shelves: List<MusicShelf> = emptyList(),
)

@Serializable
data class SyncedLine(
    @SerialName("time_secs") val timeSecs: Double = 0.0,
    val text: String = "",
)

@Serializable
data class LyricsData(
    val lines: List<SyncedLine> = emptyList(),
    val plain: String = "",
    val source: String = "",
) {
    val isSynced: Boolean get() = lines.isNotEmpty()

    fun activeIndex(seconds: Double, offsetMs: Int = 0): Int? {
        if (lines.isEmpty()) return null
        val lead = seconds + 0.18 + offsetMs / 1000.0
        if (lead < 0.0) return null
        var active: Int? = null
        for (i in lines.indices) {
            if (lines[i].timeSecs <= lead) {
                active = i
            } else {
                break
            }
        }
        return active
    }
}

@Serializable
data class LyricsExtras(
    val roman: List<String?> = emptyList(),
    val trans: List<String?> = emptyList(),
)

@Serializable
data class TrackDetails(
    val artist: ArtistInfo? = null,
    val lyrics: LyricsData? = null,
    val liked: Boolean? = null,
)

@Serializable
data class ResolvedStream(
    val url: String = "",
    @SerialName("hls_url") val hlsUrl: String? = null,
    @SerialName("video_hls_url") val videoHlsUrl: String? = null,
    @SerialName("mime_type") val mimeType: String = "",
    val bitrate: Long = 0L,
    @SerialName("duration_secs") val durationSecs: Double = 0.0,
    @SerialName("content_length") val contentLength: Long? = null,
    @SerialName("user_agent") val userAgent: String = "",
    @SerialName("loudness_db") val loudnessDb: Double? = null,
)

@Serializable
data class SponsorSegment(
    val start: Double = 0.0,
    val end: Double = 0.0,
    val category: String = "",
    @SerialName("video_duration") val videoDuration: Double = 0.0,
) {
    fun fits(duration: Double): Boolean {
        return videoDuration <= 0.0 || duration <= 0.0 || kotlin.math.abs(videoDuration - duration) < 3.0
    }
}

@Serializable
data class EqPresetInfo(
    val id: String = "flat",
    val category: String = "genre",
    val gains: List<Float> = List(10) { 0f },
)

@Serializable
data class SpacePresetInfo(
    val id: String = "off",
    @SerialName("apple_preset") val applePreset: String = "none",
    @SerialName("default_reverb_mix") val defaultReverbMix: Float = 0f,
    @SerialName("default_echo_mix") val defaultEchoMix: Float = 0f,
    @SerialName("echo_delay_secs") val echoDelaySecs: Float = 0.12f,
    @SerialName("echo_feedback") val echoFeedback: Float = 18f,
)

@Serializable
data class EqPresetsPayload(
    @SerialName("band_freqs") val bandFreqs: List<Float> = EqConfig.FALLBACK_FREQS,
    @SerialName("band_labels") val bandLabels: List<String> = EqConfig.FALLBACK_LABELS,
    @SerialName("min_db") val minDb: Float = -12f,
    @SerialName("max_db") val maxDb: Float = 12f,
    val presets: List<EqPresetInfo> = EqConfig.FALLBACK_PRESETS,
    val spaces: List<SpacePresetInfo> = AcousticSpaceConfig.FALLBACK_SPACES,
)

@Serializable
data class EqConfig(
    val enabled: Boolean = false,
    val presetId: String = "flat",
    val bands: List<Float> = List(10) { 0f },
    val preventClipping: Boolean = true,
) {
    fun normalized(): EqConfig {
        val norm = if (bands.size == 10) bands else List(10) { i -> bands.getOrElse(i) { 0f } }
        return copy(bands = norm)
    }

    companion object {
        val FALLBACK_FREQS = listOf(31.25f, 62.5f, 125f, 250f, 500f, 1000f, 2000f, 4000f, 8000f, 16000f)
        val FALLBACK_LABELS = listOf("31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k")
        val FALLBACK_PRESETS = listOf(
            EqPresetInfo("flat", "genre", listOf(0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f)),
            EqPresetInfo("bass_boost", "genre", listOf(6.5f, 5.5f, 4.0f, 2.0f, 0.5f, 0.0f, 0.0f, 0.5f, 1.0f, 1.5f)),
            EqPresetInfo("deep_bass", "genre", listOf(9.0f, 7.5f, 4.5f, 1.5f, -1.0f, -0.5f, 0.5f, 1.5f, 2.5f, 3.0f)),
            EqPresetInfo("treble_boost", "genre", listOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 2.0f, 4.0f, 5.5f, 6.5f)),
            EqPresetInfo("vocal", "genre", listOf(-2.5f, -2.0f, -1.0f, 0.5f, 2.5f, 4.0f, 4.0f, 2.5f, 0.5f, -1.0f)),
            EqPresetInfo("pop", "genre", listOf(-1.0f, 1.5f, 2.5f, 3.0f, 1.5f, 0.0f, -0.5f, 0.5f, 1.5f, 1.5f)),
            EqPresetInfo("rock", "genre", listOf(4.5f, 3.5f, 2.0f, 0.0f, -1.5f, -1.0f, 1.5f, 3.0f, 4.0f, 4.5f)),
            EqPresetInfo("electronic", "genre", listOf(6.0f, 4.5f, 1.5f, 0.0f, -2.0f, 0.0f, 1.5f, 3.0f, 4.5f, 5.5f)),
            EqPresetInfo("acoustic", "genre", listOf(3.0f, 3.0f, 2.0f, 1.0f, 1.0f, 1.5f, 2.5f, 3.0f, 2.5f, 2.0f)),
            EqPresetInfo("classical", "genre", listOf(3.0f, 2.0f, 1.0f, 0.0f, 0.0f, 0.0f, -1.0f, 1.5f, 2.5f, 3.5f)),
            EqPresetInfo("jazz", "genre", listOf(3.0f, 2.0f, 1.5f, 2.0f, -1.0f, -1.0f, 0.5f, 1.5f, 3.0f, 3.5f)),
            EqPresetInfo("hip_hop", "genre", listOf(6.5f, 5.5f, 3.0f, 1.0f, -1.5f, -1.0f, 1.0f, 1.5f, 2.5f, 3.5f)),
            EqPresetInfo("rnb", "genre", listOf(5.0f, 6.0f, 3.5f, 0.5f, -1.5f, 0.0f, 1.5f, 2.0f, 3.0f, 3.5f)),
            EqPresetInfo("late_night", "genre", listOf(5.0f, 4.0f, 2.0f, 0.0f, 0.0f, 0.0f, -0.5f, 0.5f, 2.5f, 3.5f)),
            EqPresetInfo("studio_reference", "studio", listOf(1.0f, 0.5f, 0.0f, -0.5f, 0.0f, 0.5f, 1.0f, 1.5f, 1.0f, 0.5f)),
            EqPresetInfo("karaoke_vocal", "studio", listOf(-2.0f, -1.5f, -0.5f, 1.5f, 3.5f, 4.5f, 4.0f, 3.0f, 1.5f, 0.0f)),
            EqPresetInfo("airpods_pro", "headphone", listOf(2.5f, 1.5f, -1.0f, -1.5f, 0.5f, 1.0f, 2.0f, 1.5f, 2.5f, 3.5f)),
            EqPresetInfo("harman_target", "headphone", listOf(4.0f, 3.0f, 1.0f, -1.0f, 0.0f, 0.5f, 2.0f, 3.0f, 2.0f, 1.0f)),
        )
    }
}

@Serializable
data class AcousticSpaceConfig(
    val spaceId: String = "off",
    val reverbMix: Float = 0f,
    val echoMix: Float = 0f,
    val echoDelaySecs: Float = 0.12f,
    val echoFeedback: Float = 18f,
) {
    val isActive: Boolean
        get() = (spaceId != "off" && reverbMix > 0.5f) || echoMix > 0.5f

    companion object {
        val FALLBACK_SPACES = listOf(
            SpacePresetInfo("off", "none", 0f, 0f, 0.12f, 18f),
            SpacePresetInfo("studio", "smallRoom", 22f, 0f, 0.08f, 12f),
            SpacePresetInfo("room", "mediumRoom", 30f, 0f, 0.09f, 14f),
            SpacePresetInfo("lounge", "mediumChamber", 38f, 0f, 0.11f, 16f),
            SpacePresetInfo("plate", "plate", 34f, 0f, 0.10f, 15f),
            SpacePresetInfo("hall", "mediumHall", 46f, 0f, 0.13f, 18f),
            SpacePresetInfo("grand_hall", "largeHall2", 58f, 8f, 0.15f, 20f),
            SpacePresetInfo("cathedral", "cathedral", 66f, 10f, 0.18f, 24f),
            SpacePresetInfo("arena", "largeRoom2", 54f, 20f, 0.11f, 22f),
            SpacePresetInfo("karaoke", "mediumHall2", 44f, 26f, 0.145f, 28f),
        )
    }
}

@Serializable
data class DownloadedItem(
    val item: MusicItem,
    val durationSecs: Double = 0.0,
    val sizeBytes: Long = 0L,
) {
    val videoId: String get() = item.videoId
}

@Serializable
data class SpotifyProfile(
    val id: String = "",
    val name: String = "",
    val email: String = "",
    val avatar: String = "",
)

@Serializable
data class SpotifyCollection(
    val id: String = "",
    val kind: String = "playlist",
    val title: String = "",
    val owner: String = "",
    val cover: String = "",
    @SerialName("track_count") val trackCount: Int = 0,
)

@Serializable
data class SpotifyTrack(
    val title: String = "",
    val artists: String = "",
    val album: String = "",
    @SerialName("duration_ms") val durationMs: Long = 0L,
    val cover: String = "",
)

@Serializable
data class SpotifyPlaylistTracks(
    val id: String = "",
    val kind: String = "playlist",
    val title: String = "",
    val cover: String = "",
    val tracks: List<SpotifyTrack> = emptyList(),
)

@Serializable
data class SpotifySyncResult(
    @SerialName("playlist_id") val playlistId: String = "",
    @SerialName("playlist_title") val playlistTitle: String = "",
    @SerialName("matched_count") val matchedCount: Int = 0,
    @SerialName("total_count") val totalCount: Int = 0,
    val items: List<MusicItem> = emptyList(),
)

data class ActiveDownload(
    val item: MusicItem,
    val bytesReceived: Long = 0L,
    val totalBytes: Long? = null,
    val error: String? = null,
) {
    val fraction: Float?
        get() {
            val total = totalBytes ?: return null
            if (total <= 0L) return null
            return (bytesReceived.toFloat() / total.toFloat()).coerceIn(0.02f, 1f)
        }
}

enum class RepeatOption(val raw: String) {
    OFF("off"),
    ALL("all"),
    ONE("one");

    fun next(): RepeatOption = when (this) {
        OFF -> ALL
        ALL -> ONE
        ONE -> OFF
    }

    companion object {
        fun fromRaw(raw: String?): RepeatOption = entries.firstOrNull { it.raw == raw } ?: OFF
    }
}

enum class AudioQualityOption(val raw: String) {
    HIGH("high"),
    MEDIUM("medium"),
    LOW("low");

    companion object {
        fun fromRaw(raw: String?): AudioQualityOption = entries.firstOrNull { it.raw == raw } ?: HIGH
    }
}

enum class SearchFilterOption(val raw: String) {
    SONGS("songs"),
    VIDEOS("videos"),
    ALBUMS("albums"),
    ARTISTS("artists"),
    PLAYLISTS("playlists"),
}

enum class ContentCountry(val code: String, val displayName: String) {
    AUTO("", "Auto"),
    VN("VN", "Vietnam (VN)"),
    US("US", "United States (US)"),
    JP("JP", "Japan (JP)"),
    KR("KR", "South Korea (KR)"),
    TW("TW", "Taiwan (TW)"),
    CN("CN", "China (CN)"),
    GB("GB", "United Kingdom (GB)"),
    SG("SG", "Singapore (SG)"),
    DE("DE", "Germany (DE)"),
    FR("FR", "France (FR)");

    companion object {
        fun fromCode(code: String?): ContentCountry = entries.firstOrNull { it.code == code } ?: AUTO
    }
}

enum class DspStatus {
    INACTIVE,
    ACTIVE_DYNAMICS,
    ACTIVE_LEGACY,
    UNAVAILABLE,
}

sealed class SleepTimerState {
    data object Off : SleepTimerState()
    data object EndOfTrack : SleepTimerState()
    data class Countdown(val remainingSecs: Int) : SleepTimerState()
}

object ImageUrl {
    private val googleWhRegex = Regex("=w(\\d+)-h(\\d+)([^?&#]*)")
    private val googleSquareRegex = Regex("=s(\\d+)([^?&#]*)")
    private val ytLowResRegex = Regex("/(default|mqdefault)\\.(jpg|webp)", RegexOption.IGNORE_CASE)

    fun bucketedPx(dp: Float): Int {
        val px = kotlin.math.ceil(dp * 3.0f).toInt()
        for (bucket in intArrayOf(240, 480, 720, 1080)) {
            if (px <= bucket) return bucket
        }
        return 1200
    }

    fun sized(url: String, size: Int = 544): String {
        if (url.isBlank()) return ""
        // Upgrade low-res YouTube video thumbnails (default/mqdefault -> hqdefault/sddefault)
        if (url.contains("ytimg.com") || url.contains("img.youtube.com")) {
            val target = if (size >= 540) "sddefault" else "hqdefault"
            val upgraded = ytLowResRegex.replace(url) { m -> "/$target.${m.groupValues[2]}" }
            if (upgraded != url) return upgraded
            return url
        }
        // Mirror iOS ImageURL.sized(): match all googleusercontent.com & ggpht.com hosts and preserve suffix flags
        if (url.contains("googleusercontent.com") || url.contains("ggpht.com")) {
            val whMatch = googleWhRegex.find(url)
            if (whMatch != null) {
                val suffix = whMatch.groupValues[3]
                return url.replaceRange(whMatch.range, "=w$size-h$size$suffix")
            }
            val sqMatch = googleSquareRegex.find(url)
            if (sqMatch != null) {
                return url.replaceRange(sqMatch.range, "=w$size-h$size-p-l90-rj")
            }
        }
        return url
    }
}

fun formatDuration(seconds: Double): String {
    if (!seconds.isFinite() || seconds <= 0.0) return "0:00"
    val total = seconds.toInt()
    val hrs = total / 3600
    val mins = (total % 3600) / 60
    val secs = total % 60
    return if (hrs > 0) {
        "%d:%02d:%02d".format(hrs, mins, secs)
    } else {
        "%d:%02d".format(mins, secs)
    }
}

fun formatBytes(bytes: Long): String {
    if (bytes < 1024L) return "$bytes B"
    val kb = bytes / 1024.0
    if (kb < 1024.0) return "%.1f KB".format(kb)
    val mb = kb / 1024.0
    if (mb < 1024.0) return "%.1f MB".format(mb)
    return "%.2f GB".format(mb / 1024.0)
}

@Serializable
data class PoTokenStatus(
    val active: Boolean = false,
    @SerialName("has_visitor_data") val hasVisitorData: Boolean = false,
    val source: String? = null,
    @SerialName("expires_in_secs") val expiresInSecs: Long = 0L,
)

@Serializable
data class ClientHealthStatus(
    val client: String = "",
    val label: String = "",
    val healthy: Boolean = true,
    @SerialName("cooldown_remaining_secs") val cooldownRemainingSecs: Long = 0L,
    @SerialName("consecutive_failures") val consecutiveFailures: Int = 0,
    val successes: Long = 0L,
    val failures: Long = 0L,
    @SerialName("last_failure") val lastFailure: String? = null,
)

@Serializable
data class StreamHealthReport(
    @SerialName("po_token") val poToken: PoTokenStatus = PoTokenStatus(),
    val clients: List<ClientHealthStatus> = emptyList(),
)

// --- Unified Cross-Platform Themes & Seasonal Atmosphere ---

@Serializable
data class LocalizedText(
    val en: String = "",
    val vi: String = "",
    @SerialName("zh_hans") val zhHans: String = "",
    @SerialName("zh_hant") val zhHant: String = "",
) {
    fun localized(lang: AppLanguage): String = when (lang.resolvedCode()) {
        "vi" -> vi.ifBlank { en }
        "zh-CN" -> zhHans.ifBlank { en }
        "zh-TW" -> zhHant.ifBlank { en }
        else -> en
    }
}

@Serializable
data class ThemePresetSpec(
    val id: String = "cobham_music",
    val category: String = "signature",
    @SerialName("is_light") val isLight: Boolean = false,
    @SerialName("use_dynamic_cover_accent") val useDynamicCoverAccent: Boolean = false,
    @SerialName("bg_hex") val bgHex: String = "#0E0E11",
    @SerialName("surface_hex") val surfaceHex: String = "#1C1C21",
    @SerialName("surface_elevated_hex") val surfaceElevatedHex: String = "#25252C",
    @SerialName("accent_hex") val accentHex: String = "#FF4261",
    @SerialName("gradient_start_hex") val gradientStartHex: String = "#2E1A26",
    @SerialName("gradient_end_hex") val gradientEndHex: String = "#0E0E11",
    @SerialName("now_playing_style") val nowPlayingStyle: String = "carousel",
    @SerialName("glass_alpha") val glassAlpha: Float = 0.20f,
    @SerialName("lyric_glow") val lyricGlow: Boolean = false,
    @SerialName("card_radius") val cardRadius: Float = 14f,
    val name: LocalizedText = LocalizedText("Cobham Music", "Cobham Music", "Cobham Music", "Cobham Music"),
    val blurb: LocalizedText = LocalizedText(
        "Signature dark obsidian with ambient album-art tint.",
        "Nền đen Obsidian đặc trưng kèm ánh màu động theo bìa nhạc.",
        "经典黑曜石深色与专辑封面氛围光。",
        "經典黑曜石深色與專輯封面氛圍光。",
    ),
)

@Serializable
data class AccentPresetSpec(
    val id: String = "crimson",
    val hex: String = "#FF4261",
    @SerialName("is_dynamic") val isDynamic: Boolean = false,
    val name: LocalizedText = LocalizedText("Crimson", "Đỏ Hồng", "绯红", "緋紅"),
)

@Serializable
data class ThemeCatalogPayload(
    @SerialName("default_preset_id") val defaultPresetId: String = "cobham_music",
    val presets: List<ThemePresetSpec> = listOf(ThemePresetSpec()),
    val accents: List<AccentPresetSpec> = emptyList(),
)

@Serializable
data class LunarDate(
    val day: Int = 1,
    val month: Int = 1,
    val year: Int = 2025,
    @SerialName("is_leap") val isLeap: Boolean = false,
)

@Serializable
data class OccasionSpec(
    val id: String = "",
    val kind: String = "season",
    @SerialName("particle_kind") val particleKind: String = "snowflakes",
    val emoji: String = "",
    @SerialName("colors_hex") val colorsHex: List<String> = emptyList(),
    @SerialName("accent_tint_hex") val accentTintHex: String = "#FF4261",
    @SerialName("banner_bg_hex") val bannerBgHex: String = "#1C1C24",
    @SerialName("default_density") val defaultDensity: Float = 0.8f,
    @SerialName("drift_speed") val driftSpeed: Float = 0.9f,
    @SerialName("sway_amplitude") val swayAmplitude: Float = 0.6f,
    @SerialName("show_greeting_banner") val showGreetingBanner: Boolean = false,
    val name: LocalizedText = LocalizedText(),
    val greeting: LocalizedText = LocalizedText(),
)

@Serializable
data class ActiveOccasionResult(
    val occasion: OccasionSpec? = null,
    val lunar: LunarDate = LunarDate(),
)
