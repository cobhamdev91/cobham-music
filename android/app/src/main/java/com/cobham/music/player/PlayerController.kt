package com.cobham.music.player

import android.content.ComponentName
import android.content.Context
import android.net.Uri
import androidx.annotation.OptIn
import androidx.core.content.ContextCompat
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.hls.HlsMediaSource
import androidx.media3.exoplayer.source.ProgressiveMediaSource
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.cobham.music.core.AccentPreset
import com.cobham.music.core.AppIconChoice
import com.cobham.music.core.AccountInfo
import com.cobham.music.core.AcousticSpaceConfig
import com.cobham.music.core.ActiveDownload
import com.cobham.music.core.ActiveOccasionResult
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.AppearanceMode
import com.cobham.music.core.ArtistInfo
import com.cobham.music.core.AudioQualityOption
import com.cobham.music.core.BackgroundStyle
import com.cobham.music.core.ContentCountry
import com.cobham.music.core.CoreBridge
import com.cobham.music.core.DownloadedItem
import com.cobham.music.core.DspStatus
import com.cobham.music.core.EffectIntensityOption
import com.cobham.music.core.EqConfig
import com.cobham.music.core.EqPresetsPayload
import com.cobham.music.core.ImageUrl
import com.cobham.music.core.L10n
import com.cobham.music.core.LyricsData
import com.cobham.music.core.LyricsExtras
import com.cobham.music.core.MusicItem
import com.cobham.music.core.MusicShelf
import com.cobham.music.core.NowPlayingStyleOption
import com.cobham.music.core.OccasionSpec
import com.cobham.music.core.RepeatOption
import com.cobham.music.core.ResolvedStream
import com.cobham.music.core.SavedGoogleAccount
import com.cobham.music.core.SeasonalHomeIcon
import com.cobham.music.core.SeasonalModeOption
import com.cobham.music.core.SleepTimerState
import com.cobham.music.core.SponsorSegment
import com.cobham.music.core.ThemeCatalogPayload
import com.cobham.music.core.ThemePresetSpec
import com.google.common.util.concurrent.ListenableFuture
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.builtins.ListSerializer
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.time.LocalDate
import java.util.UUID
import java.util.concurrent.atomic.AtomicLong
import kotlin.math.pow

@OptIn(UnstableApi::class)
class PlayerController private constructor(private val appContext: Context) {

    private val exceptionHandler = CoroutineExceptionHandler { _, throwable ->
        _isLoading.value = false
        _errorMessage.value = throwable.localizedMessage ?: "Unexpected playback error"
    }
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate + exceptionHandler)
    private val prefs = appContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    private val dsp = AudioDspController()
    private val loadGeneration = AtomicLong(0L)
    private val downloadsDir = File(appContext.filesDir, "downloads").apply { mkdirs() }

    val player: ExoPlayer = ExoPlayer.Builder(appContext)
        .setAudioAttributes(
            AudioAttributes.Builder()
                .setUsage(C.USAGE_MEDIA)
                .setContentType(C.AUDIO_CONTENT_TYPE_MUSIC)
                .build(),
            true,
        )
        .setHandleAudioBecomingNoisy(true)
        .setWakeMode(C.WAKE_MODE_NETWORK)
        .build()

    // Bound MediaController keeping PlaybackService attached and promoted to Foreground cleanly
    private var mediaControllerFuture: ListenableFuture<MediaController>? = null
    private var mediaController: MediaController? = null

    @Volatile
    var isTransitioningTrack: Boolean = false
        private set

    fun shouldKeepForegroundAlive(): Boolean {
        return isTransitioningTrack || player.isPlaying || player.playWhenReady
    }

    val isTransitioningOrPlaying: Boolean
        get() = shouldKeepForegroundAlive()

    // Playback state
    private val _currentItem = MutableStateFlow<MusicItem?>(null)
    val currentItem: StateFlow<MusicItem?> = _currentItem.asStateFlow()

    private val _isPlaying = MutableStateFlow(false)
    val isPlaying: StateFlow<Boolean> = _isPlaying.asStateFlow()

    private val _isLoading = MutableStateFlow(false)
    val isLoading: StateFlow<Boolean> = _isLoading.asStateFlow()

    private val _positionSecs = MutableStateFlow(0.0)
    val positionSecs: StateFlow<Double> = _positionSecs.asStateFlow()

    private val _durationSecs = MutableStateFlow(0.0)
    val durationSecs: StateFlow<Double> = _durationSecs.asStateFlow()

    private val _queue = MutableStateFlow<List<MusicItem>>(emptyList())
    val queue: StateFlow<List<MusicItem>> = _queue.asStateFlow()

    private val _currentIndex = MutableStateFlow(-1)
    val currentIndex: StateFlow<Int> = _currentIndex.asStateFlow()

    private val _contextTitle = MutableStateFlow("")
    val contextTitle: StateFlow<String> = _contextTitle.asStateFlow()

    private val _artistInfo = MutableStateFlow<ArtistInfo?>(null)
    val artistInfo: StateFlow<ArtistInfo?> = _artistInfo.asStateFlow()

    private val _relatedShelves = MutableStateFlow<List<MusicShelf>>(emptyList())
    val relatedShelves: StateFlow<List<MusicShelf>> = _relatedShelves.asStateFlow()

    private val _lyricsFontScale = MutableStateFlow(prefs.getInt(KEY_LYRICS_FONT, 1))
    val lyricsFontScale: StateFlow<Int> = _lyricsFontScale.asStateFlow()

    private val _lyricsCentered = MutableStateFlow(prefs.getBoolean(KEY_LYRICS_CENTER, false))
    val lyricsCentered: StateFlow<Boolean> = _lyricsCentered.asStateFlow()

    private val _shuffleEnabled = MutableStateFlow(false)
    val shuffleEnabled: StateFlow<Boolean> = _shuffleEnabled.asStateFlow()

    private val _repeatMode = MutableStateFlow(RepeatOption.fromRaw(prefs.getString(KEY_REPEAT, null)))
    val repeatMode: StateFlow<RepeatOption> = _repeatMode.asStateFlow()

    private val _liked = MutableStateFlow<Boolean?>(null)
    val liked: StateFlow<Boolean?> = _liked.asStateFlow()

    private val _videoMode = MutableStateFlow(false)
    val videoMode: StateFlow<Boolean> = _videoMode.asStateFlow()

    private val _canPlayVideo = MutableStateFlow(false)
    val canPlayVideo: StateFlow<Boolean> = _canPlayVideo.asStateFlow()

    private val _errorMessage = MutableStateFlow<String?>(null)
    val errorMessage: StateFlow<String?> = _errorMessage.asStateFlow()

    private val _toastMessage = MutableStateFlow<String?>(null)
    val toastMessage: StateFlow<String?> = _toastMessage.asStateFlow()

    // DSP & Audio Effects
    val eqCatalog: EqPresetsPayload = runCatching { CoreBridge.eqPresetsSync() }.getOrElse { EqPresetsPayload() }

    private val _eqConfig = MutableStateFlow(loadEqConfig())
    val eqConfig: StateFlow<EqConfig> = _eqConfig.asStateFlow()

    private val _spaceConfig = MutableStateFlow(loadSpaceConfig())
    val spaceConfig: StateFlow<AcousticSpaceConfig> = _spaceConfig.asStateFlow()

    private val _dspStatus = MutableStateFlow(DspStatus.INACTIVE)
    val dspStatus: StateFlow<DspStatus> = _dspStatus.asStateFlow()

    private val _pitchSemitones = MutableStateFlow(0)
    val pitchSemitones: StateFlow<Int> = _pitchSemitones.asStateFlow()

    private val _playbackSpeed = MutableStateFlow(1.0f)
    val playbackSpeed: StateFlow<Float> = _playbackSpeed.asStateFlow()

    // Lyrics & Extras
    private val _lyrics = MutableStateFlow<LyricsData?>(null)
    val lyrics: StateFlow<LyricsData?> = _lyrics.asStateFlow()

    private val _lyricsExtras = MutableStateFlow<LyricsExtras?>(null)
    val lyricsExtras: StateFlow<LyricsExtras?> = _lyricsExtras.asStateFlow()

    private val _lyricsOffsetMs = MutableStateFlow(0)
    val lyricsOffsetMs: StateFlow<Int> = _lyricsOffsetMs.asStateFlow()

    private val _showTranslation = MutableStateFlow(false)
    val showTranslation: StateFlow<Boolean> = _showTranslation.asStateFlow()

    private val _showRomanization = MutableStateFlow(false)
    val showRomanization: StateFlow<Boolean> = _showRomanization.asStateFlow()

    private val _translatingLyrics = MutableStateFlow(false)
    val translatingLyrics: StateFlow<Boolean> = _translatingLyrics.asStateFlow()

    // Sleep timer
    private val _sleepTimer = MutableStateFlow<SleepTimerState>(SleepTimerState.Off)
    val sleepTimer: StateFlow<SleepTimerState> = _sleepTimer.asStateFlow()

    // Downloads
    private val _downloads = MutableStateFlow(loadDownloads())
    val downloads: StateFlow<List<DownloadedItem>> = _downloads.asStateFlow()

    private val _activeDownloads = MutableStateFlow<Map<String, ActiveDownload>>(emptyMap())
    val activeDownloads: StateFlow<Map<String, ActiveDownload>> = _activeDownloads.asStateFlow()

    // Account & Settings
    private val _cookie = MutableStateFlow(prefs.getString(KEY_COOKIE, "") ?: "")
    val cookie: StateFlow<String> = _cookie.asStateFlow()

    private val _spotifyCred = MutableStateFlow(prefs.getString(KEY_SPOTIFY_CRED, "") ?: "")
    val spotifyCred: StateFlow<String> = _spotifyCred.asStateFlow()

    private val _account = MutableStateFlow<AccountInfo?>(null)
    val account: StateFlow<AccountInfo?> = _account.asStateFlow()

    private val _savedAccounts = MutableStateFlow<List<SavedGoogleAccount>>(emptyList())
    val savedAccounts: StateFlow<List<SavedGoogleAccount>> = _savedAccounts.asStateFlow()

    private val _activeAccountId = MutableStateFlow<String?>(null)
    val activeAccountId: StateFlow<String?> = _activeAccountId.asStateFlow()

    private val _language = MutableStateFlow(AppLanguage.fromCode(prefs.getString(KEY_LANG, null)))
    val language: StateFlow<AppLanguage> = _language.asStateFlow()

    private val _country = MutableStateFlow(ContentCountry.fromCode(prefs.getString(KEY_COUNTRY, null)))
    val country: StateFlow<ContentCountry> = _country.asStateFlow()

    private val _quality = MutableStateFlow(AudioQualityOption.fromRaw(prefs.getString(KEY_QUALITY, null)))
    val quality: StateFlow<AudioQualityOption> = _quality.asStateFlow()

    private val _normalizeVolume = MutableStateFlow(prefs.getBoolean(KEY_NORMALIZE, true))
    val normalizeVolume: StateFlow<Boolean> = _normalizeVolume.asStateFlow()

    private val _sponsorBlockEnabled = MutableStateFlow(prefs.getBoolean(KEY_SPONSORBLOCK, true))
    val sponsorBlockEnabled: StateFlow<Boolean> = _sponsorBlockEnabled.asStateFlow()

    private val _backgroundStyle = MutableStateFlow(BackgroundStyle.fromId(prefs.getString(KEY_BG_STYLE, null)))
    val backgroundStyle: StateFlow<BackgroundStyle> = _backgroundStyle.asStateFlow()

    private val _accentPreset = MutableStateFlow(AccentPreset.fromId(prefs.getString(KEY_ACCENT, null)))
    val accentPreset: StateFlow<AccentPreset> = _accentPreset.asStateFlow()

    // Unified Cross-Platform Themes & Seasonal Atmosphere
    val themeCatalog: ThemeCatalogPayload = runCatching { CoreBridge.themeCatalogSync() }
        .getOrElse { ThemeCatalogPayload() }

    val occasionCatalog: List<OccasionSpec> = runCatching { CoreBridge.occasionCatalogSync() }
        .getOrElse { emptyList() }

    private val _themePresetId = MutableStateFlow(prefs.getString(KEY_THEME_PRESET, null) ?: "cobham_music")
    val themePresetId: StateFlow<String> = _themePresetId.asStateFlow()

    private val _appearanceMode = MutableStateFlow(AppearanceMode.fromId(prefs.getString(KEY_APPEARANCE_MODE, null)))
    val appearanceMode: StateFlow<AppearanceMode> = _appearanceMode.asStateFlow()

    private val _dynamicCoverAccent = MutableStateFlow(prefs.getBoolean(KEY_DYNAMIC_COVER_ACCENT, false))
    val dynamicCoverAccent: StateFlow<Boolean> = _dynamicCoverAccent.asStateFlow()

    private val _dynamicAccentArgb = MutableStateFlow<Int?>(null)
    val dynamicAccentArgb: StateFlow<Int?> = _dynamicAccentArgb.asStateFlow()

    private val _nowPlayingStyle = MutableStateFlow(NowPlayingStyleOption.fromId(prefs.getString(KEY_NOW_PLAYING_STYLE, null)))
    val nowPlayingStyle: StateFlow<NowPlayingStyleOption> = _nowPlayingStyle.asStateFlow()

    private val _seasonalMode = MutableStateFlow(SeasonalModeOption.fromId(prefs.getString(KEY_SEASONAL_MODE, null)))
    val seasonalMode: StateFlow<SeasonalModeOption> = _seasonalMode.asStateFlow()

    private val _seasonalManualId = MutableStateFlow(prefs.getString(KEY_SEASONAL_MANUAL, null) ?: "tet")
    val seasonalManualId: StateFlow<String> = _seasonalManualId.asStateFlow()

    private val _effectIntensity = MutableStateFlow(EffectIntensityOption.fromId(prefs.getString(KEY_EFFECT_INTENSITY, null)))
    val effectIntensity: StateFlow<EffectIntensityOption> = _effectIntensity.asStateFlow()

    private val _birthdayMonth = MutableStateFlow(prefs.getInt(KEY_BIRTHDAY_MONTH, 0).coerceIn(0, 12))
    val birthdayMonth: StateFlow<Int> = _birthdayMonth.asStateFlow()

    private val _birthdayDay = MutableStateFlow(prefs.getInt(KEY_BIRTHDAY_DAY, 0).coerceIn(0, 31))
    val birthdayDay: StateFlow<Int> = _birthdayDay.asStateFlow()

    private val _dismissedOccasionKey = MutableStateFlow(prefs.getString(KEY_DISMISSED_OCCASION, null) ?: "")
    val dismissedOccasionKey: StateFlow<String> = _dismissedOccasionKey.asStateFlow()

    private val _activeOccasionResult = MutableStateFlow(computeActiveOccasion())
    val activeOccasionResult: StateFlow<ActiveOccasionResult> = _activeOccasionResult.asStateFlow()

    private val _appIconChoice = MutableStateFlow(AppIconChoice.current(appContext))
    val appIconChoice: StateFlow<AppIconChoice> = _appIconChoice.asStateFlow()

    private val _seasonalHomeIconAuto = MutableStateFlow(AppIconChoice.isAutoSeasonalHomeIcon(appContext))
    val seasonalHomeIconAuto: StateFlow<Boolean> = _seasonalHomeIconAuto.asStateFlow()

    private val _activeSeasonalHomeIcon = MutableStateFlow(AppIconChoice.activeSeasonalHomeIcon(appContext))
    val activeSeasonalHomeIcon: StateFlow<SeasonalHomeIcon?> = _activeSeasonalHomeIcon.asStateFlow()

    // Internal playback bookkeeping
    private var currentResolved: ResolvedStream? = null
    private var sponsorSegments: List<SponsorSegment> = emptyList()
    private val skippedSegmentIds = mutableSetOf<String>()
    private val shuffleHistory = mutableListOf<Int>()
    private var activeLoadJob: Job? = null
    private var detailsJob: Job? = null
    private var sleepJob: Job? = null
    private var toastJob: Job? = null
    private var streamRetryCount = 0

    val isSignedIn: Boolean get() = _cookie.value.isNotBlank()
    val effectiveLangCode: String get() = _language.value.resolvedCode()

    init {
        dsp.update(_eqConfig.value, _spaceConfig.value)
        syncSeasonalHomeIconIfNeeded()
        attachPlayerListener()
        ensureMediaSessionConnected()
        startProgressLoop()
        bootstrapSavedAccounts()
        if (_cookie.value.isNotBlank()) {
            refreshAccount()
        }
    }

    /**
     * Binds a Media3 MediaController to PlaybackService.
     * MediaSessionService automatically promotes itself to Foreground Service with rich media
     * notification as soon as ExoPlayer starts playing — avoiding Android 12–15
     * ForegroundServiceDidNotStartInTimeException and ForegroundServiceStartNotAllowedException.
     */
    fun ensureMediaSessionConnected() {
        val current = mediaController
        if (current != null && current.isConnected) return
        val existingFuture = mediaControllerFuture
        if (existingFuture != null && !existingFuture.isDone) return

        runCatching {
            val token = SessionToken(appContext, ComponentName(appContext, PlaybackService::class.java))
            val future = MediaController.Builder(appContext, token).buildAsync()
            mediaControllerFuture = future
            future.addListener(
                {
                    runCatching {
                        mediaController = future.get()
                    }.onFailure {
                        mediaControllerFuture = null
                    }
                },
                ContextCompat.getMainExecutor(appContext),
            )
        }
    }

    private fun attachPlayerListener() {
        player.addListener(object : Player.Listener {
            override fun onIsPlayingChanged(playing: Boolean) {
                _isPlaying.value = playing
                if (playing) {
                    isTransitioningTrack = false
                    streamRetryCount = 0
                }
            }

            override fun onPlaybackStateChanged(playbackState: Int) {
                when (playbackState) {
                    Player.STATE_BUFFERING -> _isLoading.value = true
                    Player.STATE_READY -> {
                        _isLoading.value = false
                        isTransitioningTrack = false
                        streamRetryCount = 0
                        val durMs = player.duration
                        if (durMs > 0 && durMs != C.TIME_UNSET) {
                            _durationSecs.value = durMs / 1000.0
                        }
                        val sid = player.audioSessionId
                        if (sid != C.AUDIO_SESSION_ID_UNSET && sid > 0) {
                            _dspStatus.value = dsp.attach(sid)
                        }
                    }
                    Player.STATE_ENDED -> {
                        _isLoading.value = false
                        handleTrackEnded()
                    }
                    Player.STATE_IDLE -> {
                        _isLoading.value = false
                    }
                }
            }

            override fun onAudioSessionIdChanged(audioSessionId: Int) {
                if (audioSessionId != C.AUDIO_SESSION_ID_UNSET && audioSessionId > 0) {
                    _dspStatus.value = dsp.attach(audioSessionId)
                }
            }

            override fun onPlayerError(error: PlaybackException) {
                val item = _currentItem.value
                // Automatically re-resolve expired YouTube stream URLs or recover from network switch once
                if (item != null && streamRetryCount < 1 && !offlineFileFor(item.videoId).exists()) {
                    streamRetryCount += 1
                    val resumeMs = player.currentPosition.coerceAtLeast(0L)
                    recoverCurrentStream(item, resumeMs)
                    return
                }
                _isLoading.value = false
                isTransitioningTrack = false
                _errorMessage.value = error.localizedMessage ?: "Playback failed"
            }
        })
    }

    private fun recoverCurrentStream(item: MusicItem, resumeMs: Long) {
        val gen = loadGeneration.get()
        isTransitioningTrack = true
        _isLoading.value = true
        activeLoadJob?.cancel()
        activeLoadJob = scope.launch {
            delay(500L)
            if (loadGeneration.get() != gen) return@launch
            val res = CoreBridge.resolveStream(_cookie.value, item.videoId, _quality.value)
            if (loadGeneration.get() != gen) return@launch
            res.onSuccess { stream ->
                currentResolved = stream
                _canPlayVideo.value = !stream.videoHlsUrl.isNullOrBlank()
                applyLoudness(stream.loudnessDb)
                prepareExoSource(item, stream, forceVideo = _videoMode.value, startPositionMs = resumeMs, autoPlay = true)
            }.onFailure { err ->
                _isLoading.value = false
                isTransitioningTrack = false
                _errorMessage.value = err.message ?: "Stream recovery failed"
            }
        }
    }

    private fun startProgressLoop() {
        scope.launch {
            while (isActive) {
                runCatching {
                    val st = player.playbackState
                    if (st == Player.STATE_READY || st == Player.STATE_BUFFERING) {
                        val pos = (player.currentPosition.coerceAtLeast(0L)) / 1000.0
                        _positionSecs.value = pos
                        val durMs = player.duration
                        if (durMs > 0 && durMs != C.TIME_UNSET) {
                            _durationSecs.value = durMs / 1000.0
                        }
                        if (_isPlaying.value && _sponsorBlockEnabled.value) {
                            checkSponsorBlock(pos)
                        }
                    }
                }
                delay(250L)
            }
        }
    }

    fun playList(items: List<MusicItem>, startIndex: Int = 0, context: String = "") {
        val playable = items.filter { it.playable }
        if (playable.isEmpty()) return
        val safeIdx = startIndex.coerceIn(0, playable.lastIndex)
        shuffleHistory.clear()
        _contextTitle.value = context
        _queue.value = playable
        _currentIndex.value = safeIdx
        loadTrackAt(safeIdx)
    }

    fun playSingle(item: MusicItem, context: String = "") {
        if (!item.playable) return
        playList(listOf(item), 0, context)
    }

    fun playNext(item: MusicItem) {
        if (!item.playable) return
        val list = _queue.value.toMutableList()
        if (list.isEmpty()) {
            playSingle(item)
            return
        }
        val insertAt = (_currentIndex.value + 1).coerceIn(0, list.size)
        list.add(insertAt, item)
        _queue.value = list
        showToast("${L10n.t("play_next", _language.value)}: ${item.title}")
    }

    fun enqueue(item: MusicItem) {
        if (!item.playable) return
        val list = _queue.value.toMutableList()
        if (list.isEmpty()) {
            playSingle(item)
            return
        }
        list.add(item)
        _queue.value = list
        showToast("${L10n.t("add_to_queue", _language.value)}: ${item.title}")
    }

    fun jumpToQueueIndex(index: Int) {
        if (index !in _queue.value.indices) return
        _currentIndex.value = index
        loadTrackAt(index)
    }

    fun removeFromQueue(index: Int) {
        val list = _queue.value.toMutableList()
        if (index !in list.indices) return
        val cur = _currentIndex.value
        list.removeAt(index)
        _queue.value = list
        when {
            list.isEmpty() -> {
                _currentIndex.value = -1
                _currentItem.value = null
                isTransitioningTrack = false
                player.stop()
                player.clearMediaItems()
            }
            index < cur -> _currentIndex.value = cur - 1
            index == cur -> {
                val nextIdx = cur.coerceAtMost(list.lastIndex)
                _currentIndex.value = nextIdx
                loadTrackAt(nextIdx)
            }
        }
    }

    fun startRadio(item: MusicItem) {
        if (!item.playable) return
        playSingle(item)
        scope.launch {
            CoreBridge.radio(_cookie.value, effectiveLangCode, item.videoId).onSuccess { tracks ->
                val extras = tracks.filter { it.playable && it.videoId != item.videoId }
                if (extras.isNotEmpty() && _currentItem.value?.videoId == item.videoId) {
                    val cur = _queue.value.toMutableList()
                    val existing = cur.map { it.videoId }.toSet()
                    cur.addAll(extras.filter { it.videoId !in existing })
                    _queue.value = cur
                }
            }
        }
    }

    fun togglePlayPause() {
        if (_currentItem.value == null) return
        ensureMediaSessionConnected()
        if (player.isPlaying) {
            player.pause()
        } else {
            if (player.playbackState == Player.STATE_IDLE && _currentIndex.value in _queue.value.indices) {
                loadTrackAt(_currentIndex.value)
            } else {
                player.play()
            }
        }
    }

    fun seekTo(seconds: Double) {
        val ms = (seconds.coerceAtLeast(0.0) * 1000.0).toLong()
        player.seekTo(ms)
        _positionSecs.value = seconds.coerceAtLeast(0.0)
    }

    private var queuedShuffleNext: Int? = null

    fun peekNextItem(): MusicItem? {
        val list = _queue.value
        if (list.isEmpty()) return null
        val cur = _currentIndex.value
        if (_shuffleEnabled.value && list.size > 1) {
            val cached = queuedShuffleNext
            if (cached != null && cached in list.indices && cached != cur) {
                return list[cached]
            }
            val candidates = list.indices.filter { it != cur }
            val picked = candidates.randomOrNull() ?: return null
            queuedShuffleNext = picked
            return list[picked]
        }
        val nextIdx = cur + 1
        if (nextIdx in list.indices) return list[nextIdx]
        if (_repeatMode.value == RepeatOption.ALL && list.size > 1) return list.first()
        return null
    }

    fun peekPreviousItem(): MusicItem? {
        val list = _queue.value
        if (list.isEmpty()) return null
        if (_shuffleEnabled.value && shuffleHistory.isNotEmpty()) {
            val prev = shuffleHistory.last()
            if (prev in list.indices) return list[prev]
        }
        val cur = _currentIndex.value
        if (cur > 0 && (cur - 1) in list.indices) return list[cur - 1]
        if (_repeatMode.value == RepeatOption.ALL && list.size > 1) return list.last()
        return null
    }

    fun next(fromAutoEnd: Boolean = false) {
        val list = _queue.value
        if (list.isEmpty()) return
        val cur = _currentIndex.value

        if (fromAutoEnd && _repeatMode.value == RepeatOption.ONE) {
            seekTo(0.0)
            player.play()
            return
        }

        if (_shuffleEnabled.value && list.size > 1) {
            if (cur >= 0) shuffleHistory.add(cur)
            val prePicked = queuedShuffleNext?.takeIf { it in list.indices && it != cur }
            queuedShuffleNext = null
            val picked = prePicked ?: list.indices.filter { it != cur }.random()
            _currentIndex.value = picked
            loadTrackAt(picked)
            return
        }
        queuedShuffleNext = null

        val nextIdx = cur + 1
        if (nextIdx < list.size) {
            _currentIndex.value = nextIdx
            loadTrackAt(nextIdx)
        } else if (_repeatMode.value == RepeatOption.ALL) {
            _currentIndex.value = 0
            loadTrackAt(0)
        } else {
            val seed = _currentItem.value ?: return
            isTransitioningTrack = true
            scope.launch {
                val res = CoreBridge.radio(_cookie.value, effectiveLangCode, seed.videoId)
                val existing = _queue.value.map { it.videoId }.toSet()
                val more = res.getOrNull()?.filter { it.playable && it.videoId !in existing }.orEmpty()
                if (more.isNotEmpty()) {
                    val newIdx = _queue.value.size
                    _queue.value = _queue.value + more
                    _currentIndex.value = newIdx
                    loadTrackAt(newIdx)
                } else {
                    isTransitioningTrack = false
                }
            }
        }
    }

    fun previous(forceTrack: Boolean = false) {
        if (!forceTrack && _positionSecs.value > 3.5) {
            seekTo(0.0)
            return
        }
        val list = _queue.value
        if (list.isEmpty()) return
        queuedShuffleNext = null
        if (_shuffleEnabled.value && shuffleHistory.isNotEmpty()) {
            val prev = shuffleHistory.removeAt(shuffleHistory.lastIndex)
            if (prev in list.indices) {
                _currentIndex.value = prev
                loadTrackAt(prev)
                return
            }
        }
        val prevIdx = (_currentIndex.value - 1).let {
            if (it >= 0) it else if (_repeatMode.value == RepeatOption.ALL) list.lastIndex else 0
        }
        _currentIndex.value = prevIdx
        loadTrackAt(prevIdx)
    }

    fun toggleShuffle() {
        _shuffleEnabled.value = !_shuffleEnabled.value
    }

    fun cycleRepeatMode() {
        val next = _repeatMode.value.next()
        _repeatMode.value = next
        prefs.edit().putString(KEY_REPEAT, next.raw).apply()
    }

    fun toggleVideoMode() {
        if (!_canPlayVideo.value && !_videoMode.value) return
        val newMode = !_videoMode.value
        _videoMode.value = newMode
        val item = _currentItem.value ?: return
        val resolved = currentResolved ?: return
        val resumeMs = player.currentPosition.coerceAtLeast(0L)
        val wasPlaying = player.isPlaying || player.playWhenReady
        prepareExoSource(item, resolved, forceVideo = newMode, startPositionMs = resumeMs, autoPlay = wasPlaying)
    }

    private fun handleTrackEnded() {
        if (_sleepTimer.value is SleepTimerState.EndOfTrack) {
            _sleepTimer.value = SleepTimerState.Off
            isTransitioningTrack = false
            player.pause()
            return
        }
        next(fromAutoEnd = true)
    }

    private fun loadTrackAt(index: Int) {
        val item = _queue.value.getOrNull(index) ?: return
        val gen = loadGeneration.incrementAndGet()
        activeLoadJob?.cancel()
        detailsJob?.cancel()

        // Pause rather than clearing MediaItems so PlaybackService stays foreground during network resolve
        isTransitioningTrack = true
        streamRetryCount = 0
        player.pause()
        ensureMediaSessionConnected()

        _currentItem.value = item
        _isLoading.value = true
        _errorMessage.value = null
        _positionSecs.value = 0.0
        _durationSecs.value = 0.0
        _liked.value = null
        _lyrics.value = null
        _lyricsExtras.value = null
        _lyricsOffsetMs.value = 0
        _artistInfo.value = null
        _relatedShelves.value = emptyList()
        _canPlayVideo.value = false
        _videoMode.value = false
        currentResolved = null
        sponsorSegments = emptyList()
        skippedSegmentIds.clear()

        detailsJob = scope.launch {
            launch {
                CoreBridge.trackDetails(_cookie.value, effectiveLangCode, item).onSuccess { details ->
                    if (loadGeneration.get() != gen) return@onSuccess
                    _liked.value = details.liked
                    _lyrics.value = details.lyrics
                    _artistInfo.value = details.artist
                }
            }
            launch {
                CoreBridge.related(_cookie.value, effectiveLangCode, item.videoId).onSuccess { shelves ->
                    if (loadGeneration.get() != gen) return@onSuccess
                    _relatedShelves.value = shelves
                }
            }
            if (_sponsorBlockEnabled.value) {
                launch {
                    CoreBridge.sponsorBlock(item.videoId).onSuccess { segs ->
                        if (loadGeneration.get() != gen) return@onSuccess
                        sponsorSegments = segs
                    }
                }
            }
        }

        activeLoadJob = scope.launch {
            val localFile = offlineFileFor(item.videoId)
            if (localFile.exists() && localFile.length() > 1024L) {
                if (loadGeneration.get() != gen) return@launch
                prepareLocalSource(item, localFile)
                return@launch
            }

            val res = CoreBridge.resolveStream(_cookie.value, item.videoId, _quality.value)
            if (loadGeneration.get() != gen) return@launch

            res.onSuccess { stream ->
                currentResolved = stream
                _canPlayVideo.value = !stream.videoHlsUrl.isNullOrBlank()
                if (stream.durationSecs > 0.0) {
                    _durationSecs.value = stream.durationSecs
                }
                applyLoudness(stream.loudnessDb)
                prepareExoSource(item, stream, forceVideo = _videoMode.value, startPositionMs = 0L, autoPlay = true)
            }.onFailure { err ->
                _isLoading.value = false
                isTransitioningTrack = false
                _errorMessage.value = err.message ?: "Failed to resolve audio stream"
            }
        }
    }

    private fun prepareLocalSource(item: MusicItem, file: File) {
        val mediaItem = buildMediaItem(item, Uri.fromFile(file))
        val factory = DefaultDataSource.Factory(appContext)
        val source = ProgressiveMediaSource.Factory(factory).createMediaSource(mediaItem)
        applyLoudness(null)
        applyPlaybackParams()
        player.setMediaSource(source)
        player.prepare()
        player.playWhenReady = true
    }

    private fun prepareExoSource(
        item: MusicItem,
        stream: ResolvedStream,
        forceVideo: Boolean,
        startPositionMs: Long,
        autoPlay: Boolean,
    ) {
        val targetUrl = when {
            forceVideo && !stream.videoHlsUrl.isNullOrBlank() -> stream.videoHlsUrl
            !stream.hlsUrl.isNullOrBlank() -> stream.hlsUrl
            else -> stream.url
        }
        val uri = Uri.parse(targetUrl)
        val mediaItem = buildMediaItem(item, uri)
        val httpFactory = DefaultHttpDataSource.Factory()
            .setAllowCrossProtocolRedirects(true)
            .setConnectTimeoutMs(15_000)
            .setReadTimeoutMs(20_000)
            .apply {
                if (stream.userAgent.isNotBlank()) {
                    setUserAgent(stream.userAgent)
                }
            }

        val isHls = (forceVideo && !stream.videoHlsUrl.isNullOrBlank()) ||
            (!stream.hlsUrl.isNullOrBlank() && targetUrl == stream.hlsUrl) ||
            targetUrl.contains(".m3u8", ignoreCase = true)

        val mediaSource = if (isHls) {
            HlsMediaSource.Factory(httpFactory)
                .setAllowChunklessPreparation(true)
                .createMediaSource(mediaItem)
        } else {
            ProgressiveMediaSource.Factory(httpFactory).createMediaSource(mediaItem)
        }

        applyPlaybackParams()
        player.setMediaSource(mediaSource, startPositionMs)
        player.prepare()
        player.playWhenReady = autoPlay
    }

    private fun buildMediaItem(item: MusicItem, uri: Uri): MediaItem {
        val artwork = ImageUrl.sized(item.thumbnail, 512)
        val metadata = MediaMetadata.Builder()
            .setTitle(item.title)
            .setArtist(item.artists)
            .setAlbumTitle(item.album)
            .apply {
                if (artwork.isNotBlank()) {
                    setArtworkUri(Uri.parse(artwork))
                }
            }
            .build()
        return MediaItem.Builder()
            .setMediaId(item.videoId)
            .setUri(uri)
            .setMediaMetadata(metadata)
            .build()
    }

    private fun applyLoudness(loudnessDb: Double?) {
        if (!_normalizeVolume.value || loudnessDb == null) {
            player.volume = 1.0f
            return
        }
        val gainDb = (-loudnessDb).coerceIn(-12.0, 0.0)
        val linear = 10.0.pow(gainDb / 20.0).toFloat().coerceIn(0.25f, 1.0f)
        player.volume = linear
    }

    private fun applyPlaybackParams() {
        val pitchFactor = 2.0.pow(_pitchSemitones.value / 12.0).toFloat().coerceIn(0.5f, 2.0f)
        val speed = _playbackSpeed.value.coerceIn(0.5f, 2.0f)
        player.playbackParameters = PlaybackParameters(speed, pitchFactor)
    }

    private fun checkSponsorBlock(posSecs: Double) {
        val dur = _durationSecs.value
        for (seg in sponsorSegments) {
            val id = "${seg.start}-${seg.end}-${seg.category}"
            if (id in skippedSegmentIds) continue
            if (!seg.fits(dur)) continue
            if (posSecs >= seg.start && posSecs < seg.end - 0.5) {
                skippedSegmentIds.add(id)
                seekTo(seg.end)
                showToast(L10n.t("skipped_segment", _language.value))
                break
            }
        }
    }

    // --- EQ & Acoustic Space Controls ---
    fun setEqEnabled(enabled: Boolean) {
        updateEq(_eqConfig.value.copy(enabled = enabled))
    }

    fun selectEqPreset(presetId: String) {
        val preset = eqCatalog.presets.firstOrNull { it.id == presetId } ?: return
        val enabled = presetId != "flat" || _eqConfig.value.enabled
        updateEq(_eqConfig.value.copy(enabled = enabled, presetId = preset.id, bands = preset.gains))
    }

    fun setEqBand(index: Int, gainDb: Float) {
        if (index !in 0 until 10) return
        val bands = _eqConfig.value.bands.toMutableList()
        bands[index] = gainDb.coerceIn(-12f, 12f)
        updateEq(_eqConfig.value.copy(enabled = true, presetId = "custom", bands = bands))
    }

    fun setPreventClipping(prevent: Boolean) {
        updateEq(_eqConfig.value.copy(preventClipping = prevent))
    }

    fun resetEqFlat() {
        updateEq(EqConfig(enabled = false, presetId = "flat", bands = List(10) { 0f }, preventClipping = _eqConfig.value.preventClipping))
    }

    private fun updateEq(next: EqConfig) {
        val norm = next.normalized()
        _eqConfig.value = norm
        saveEqConfig(norm)
        _dspStatus.value = dsp.update(norm, _spaceConfig.value)
    }

    fun selectAcousticSpace(spaceId: String) {
        val preset = eqCatalog.spaces.firstOrNull { it.id == spaceId } ?: return
        val next = AcousticSpaceConfig(
            spaceId = preset.id,
            reverbMix = preset.defaultReverbMix,
            echoMix = preset.defaultEchoMix,
            echoDelaySecs = preset.echoDelaySecs,
            echoFeedback = preset.echoFeedback,
        )
        updateSpace(next)
    }

    fun setReverbMix(mix: Float) {
        val clamped = mix.coerceIn(0f, 100f)
        val cur = _spaceConfig.value
        val nextSpaceId = if (cur.spaceId == "off" && clamped > 1f) "hall" else cur.spaceId
        updateSpace(cur.copy(spaceId = nextSpaceId, reverbMix = clamped))
    }

    private fun updateSpace(next: AcousticSpaceConfig) {
        _spaceConfig.value = next
        saveSpaceConfig(next)
        _dspStatus.value = dsp.update(_eqConfig.value, next)
    }

    fun setPitchSemitones(semitones: Int) {
        _pitchSemitones.value = semitones.coerceIn(-12, 12)
        applyPlaybackParams()
    }

    fun setPlaybackSpeed(speed: Float) {
        _playbackSpeed.value = speed.coerceIn(0.5f, 2.0f)
        applyPlaybackParams()
    }

    fun resetPitchAndSpeed() {
        _pitchSemitones.value = 0
        _playbackSpeed.value = 1.0f
        applyPlaybackParams()
    }

    // --- Like, Lyrics, Sleep Timer ---
    fun toggleLike() {
        val item = _currentItem.value ?: return
        if (!isSignedIn) {
            showToast(L10n.t("not_signed_in", _language.value))
            return
        }
        val target = !(_liked.value ?: false)
        _liked.value = target
        scope.launch {
            CoreBridge.setLike(_cookie.value, effectiveLangCode, item.videoId, target).onFailure {
                _liked.value = !target
            }
        }
    }

    fun adjustLyricsOffset(deltaMs: Int) {
        _lyricsOffsetMs.value = (_lyricsOffsetMs.value + deltaMs).coerceIn(-5000, 5000)
    }

    fun resetLyricsOffset() {
        _lyricsOffsetMs.value = 0
    }

    fun setLyricsFontScale(scale: Int) {
        val clamped = scale.coerceIn(0, 2)
        _lyricsFontScale.value = clamped
        prefs.edit().putInt(KEY_LYRICS_FONT, clamped).apply()
    }

    fun setLyricsCentered(centered: Boolean) {
        _lyricsCentered.value = centered
        prefs.edit().putBoolean(KEY_LYRICS_CENTER, centered).apply()
    }

    fun toggleDownload(item: MusicItem) {
        if (isDownloaded(item.videoId)) {
            deleteDownload(item.videoId)
        } else {
            downloadTrack(item)
        }
    }

    fun toggleTranslation() {
        _showTranslation.value = !_showTranslation.value
        if (_showTranslation.value && _lyricsExtras.value == null) {
            fetchLyricsExtras()
        }
    }

    fun toggleRomanization() {
        _showRomanization.value = !_showRomanization.value
        if (_showRomanization.value && _lyricsExtras.value == null) {
            fetchLyricsExtras()
        }
    }

    private fun fetchLyricsExtras() {
        val item = _currentItem.value ?: return
        val data = _lyrics.value ?: return
        val lines = if (data.isSynced) {
            data.lines.map { it.text }
        } else {
            data.plain.lines()
        }
        if (lines.isEmpty() || _translatingLyrics.value) return
        _translatingLyrics.value = true
        scope.launch {
            CoreBridge.translateLyrics(item.videoId, lines, effectiveLangCode).onSuccess { extras ->
                if (_currentItem.value?.videoId == item.videoId) {
                    _lyricsExtras.value = extras
                }
            }
            _translatingLyrics.value = false
        }
    }

    fun setSleepTimerMinutes(minutes: Int) {
        sleepJob?.cancel()
        if (minutes <= 0) {
            _sleepTimer.value = SleepTimerState.Off
            return
        }
        var remaining = minutes * 60
        _sleepTimer.value = SleepTimerState.Countdown(remaining)
        sleepJob = scope.launch {
            while (remaining > 0 && isActive) {
                delay(1000L)
                remaining -= 1
                _sleepTimer.value = SleepTimerState.Countdown(remaining)
            }
            if (remaining <= 0) {
                _sleepTimer.value = SleepTimerState.Off
                player.pause()
            }
        }
    }

    fun setSleepTimerEndOfTrack() {
        sleepJob?.cancel()
        _sleepTimer.value = SleepTimerState.EndOfTrack
    }

    fun cancelSleepTimer() {
        sleepJob?.cancel()
        _sleepTimer.value = SleepTimerState.Off
    }

    // --- Offline Downloads ---
    fun isDownloaded(videoId: String): Boolean = _downloads.value.any { it.videoId == videoId }

    fun offlineFileFor(videoId: String): File = File(downloadsDir, "$videoId.m4a")

    fun downloadTrack(item: MusicItem) {
        if (!item.playable || isDownloaded(item.videoId) || _activeDownloads.value.containsKey(item.videoId)) return
        _activeDownloads.value = _activeDownloads.value + (item.videoId to ActiveDownload(item))
        scope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching {
                    val stream = CoreBridge.resolveStream(_cookie.value, item.videoId, _quality.value).getOrThrow()
                    val urlStr = stream.url.ifBlank { throw IllegalStateException("No direct audio stream available") }
                    val conn = (URL(urlStr).openConnection() as HttpURLConnection).apply {
                        connectTimeout = 15_000
                        readTimeout = 30_000
                        if (stream.userAgent.isNotBlank()) {
                            setRequestProperty("User-Agent", stream.userAgent)
                        }
                    }
                    val total = conn.contentLengthLong.takeIf { it > 0 } ?: stream.contentLength
                    val tmpFile = File(downloadsDir, "${item.videoId}.tmp")
                    val outFile = offlineFileFor(item.videoId)
                    var received = 0L
                    var lastEmit = 0L
                    conn.inputStream.use { input ->
                        FileOutputStream(tmpFile).use { out ->
                            val buf = ByteArray(16 * 1024)
                            while (true) {
                                val read = input.read(buf)
                                if (read <= 0) break
                                out.write(buf, 0, read)
                                received += read
                                val now = System.currentTimeMillis()
                                if (now - lastEmit > 200L) {
                                    lastEmit = now
                                    _activeDownloads.value = _activeDownloads.value + (
                                        item.videoId to ActiveDownload(item, received, total)
                                    )
                                }
                            }
                        }
                    }
                    conn.disconnect()
                    if (outFile.exists()) outFile.delete()
                    tmpFile.renameTo(outFile)
                    DownloadedItem(item = item, durationSecs = stream.durationSecs, sizeBytes = outFile.length())
                }
            }
            _activeDownloads.value = _activeDownloads.value - item.videoId
            result.onSuccess { dl ->
                val updated = listOf(dl) + _downloads.value.filterNot { it.videoId == dl.videoId }
                _downloads.value = updated
                saveDownloads(updated)
                showToast("${L10n.t("downloaded", _language.value)}: ${item.title}")
            }.onFailure { err ->
                showToast(err.message ?: "Download failed")
            }
        }
    }

    fun deleteDownload(videoId: String) {
        offlineFileFor(videoId).delete()
        val updated = _downloads.value.filterNot { it.videoId == videoId }
        _downloads.value = updated
        saveDownloads(updated)
    }

    fun clearAllDownloads() {
        downloadsDir.listFiles()?.forEach { it.delete() }
        _downloads.value = emptyList()
        saveDownloads(emptyList())
    }

    fun totalDownloadsBytes(): Long = _downloads.value.sumOf { it.sizeBytes }

    // --- Account & Settings ---
    private fun bootstrapSavedAccounts() {
        val loaded = loadSavedAccounts().toMutableList()
        var activeId = prefs.getString(KEY_ACTIVE_ACCOUNT_ID, null)?.takeIf { it.isNotBlank() }
        val currentCookie = _cookie.value.trim()

        if (loaded.isEmpty() && currentCookie.isNotBlank()) {
            val migrated = SavedGoogleAccount(
                id = UUID.randomUUID().toString(),
                cookie = currentCookie,
            )
            loaded.add(migrated)
            activeId = migrated.id
            saveSavedAccounts(loaded)
            prefs.edit().putString(KEY_ACTIVE_ACCOUNT_ID, activeId).apply()
        } else if (currentCookie.isNotBlank() && loaded.none { it.id == activeId }) {
            val existing = loaded.firstOrNull { it.cookie == currentCookie }
            if (existing != null) {
                activeId = existing.id
            } else {
                val entry = SavedGoogleAccount(
                    id = UUID.randomUUID().toString(),
                    cookie = currentCookie,
                )
                loaded.add(entry)
                activeId = entry.id
                saveSavedAccounts(loaded)
            }
            prefs.edit().putString(KEY_ACTIVE_ACCOUNT_ID, activeId).apply()
        }

        _savedAccounts.value = loaded
        _activeAccountId.value = activeId

        val active = activeId?.let { id -> loaded.firstOrNull { it.id == id } }
        if (active != null) {
            if (_cookie.value.isBlank() && active.cookie.isNotBlank()) {
                _cookie.value = active.cookie
                prefs.edit().putString(KEY_COOKIE, active.cookie).apply()
            }
            if (active.name.isNotBlank() || active.handle.isNotBlank()) {
                _account.value = AccountInfo(
                    name = active.name,
                    handle = active.handle,
                    avatar = active.avatar,
                )
            }
        }
    }

    fun setCookie(newCookie: String) {
        val trimmed = newCookie.trim()
        if (trimmed.isBlank()) {
            signOut()
            return
        }
        val currentList = _savedAccounts.value.toMutableList()
        val existing = currentList.firstOrNull { it.cookie == trimmed }
        val targetId: String
        if (existing != null) {
            targetId = existing.id
            _account.value = if (existing.name.isNotBlank() || existing.handle.isNotBlank()) {
                AccountInfo(existing.name, existing.handle, existing.avatar)
            } else {
                null
            }
        } else {
            val entry = SavedGoogleAccount(
                id = UUID.randomUUID().toString(),
                cookie = trimmed,
            )
            currentList.add(entry)
            _savedAccounts.value = currentList
            saveSavedAccounts(currentList)
            targetId = entry.id
            _account.value = null
        }
        _activeAccountId.value = targetId
        _cookie.value = trimmed
        prefs.edit()
            .putString(KEY_ACTIVE_ACCOUNT_ID, targetId)
            .putString(KEY_COOKIE, trimmed)
            .apply()
        refreshAccount()
    }

    fun switchAccount(id: String) {
        val target = _savedAccounts.value.firstOrNull { it.id == id } ?: return
        _activeAccountId.value = target.id
        _cookie.value = target.cookie
        prefs.edit()
            .putString(KEY_ACTIVE_ACCOUNT_ID, target.id)
            .putString(KEY_COOKIE, target.cookie)
            .apply()
        _account.value = if (target.name.isNotBlank() || target.handle.isNotBlank()) {
            AccountInfo(target.name, target.handle, target.avatar)
        } else {
            null
        }
        refreshAccount()
    }

    fun removeAccount(id: String) {
        val remaining = _savedAccounts.value.filterNot { it.id == id }
        _savedAccounts.value = remaining
        saveSavedAccounts(remaining)
        if (_activeAccountId.value == id) {
            val next = remaining.firstOrNull()
            if (next != null) {
                switchAccount(next.id)
            } else {
                signOut()
            }
        }
    }

    fun signOut() {
        _activeAccountId.value = null
        _cookie.value = ""
        _account.value = null
        prefs.edit()
            .remove(KEY_ACTIVE_ACCOUNT_ID)
            .putString(KEY_COOKIE, "")
            .apply()
    }

    fun setSpotifyCred(cred: String) {
        val trimmed = cred.trim()
        _spotifyCred.value = trimmed
        prefs.edit().putString(KEY_SPOTIFY_CRED, trimmed).apply()
    }

    fun refreshAccount() {
        val c = _cookie.value
        if (c.isBlank()) {
            _account.value = null
            return
        }
        scope.launch {
            CoreBridge.account(c, effectiveLangCode).onSuccess { info ->
                if (c != _cookie.value) return@onSuccess
                _account.value = info
                val activeId = _activeAccountId.value ?: return@onSuccess
                val currentList = _savedAccounts.value.toMutableList()
                val idx = currentList.indexOfFirst { it.id == activeId }
                if (idx >= 0) {
                    currentList[idx] = currentList[idx].copy(
                        name = info.name,
                        handle = info.handle,
                        avatar = info.avatar,
                    )
                    val handleKey = info.handle.trim().lowercase()
                    if (handleKey.isNotEmpty()) {
                        currentList.removeAll { it.id != activeId && it.handle.trim().lowercase() == handleKey }
                    }
                    _savedAccounts.value = currentList
                    saveSavedAccounts(currentList)
                }
            }
        }
    }

    fun setLanguage(lang: AppLanguage) {
        _language.value = lang
        prefs.edit().putString(KEY_LANG, lang.code).apply()
    }

    fun setCountry(country: ContentCountry) {
        _country.value = country
        prefs.edit().putString(KEY_COUNTRY, country.code).apply()
    }

    fun setQuality(quality: AudioQualityOption) {
        _quality.value = quality
        prefs.edit().putString(KEY_QUALITY, quality.raw).apply()
    }

    fun setNormalizeVolume(enabled: Boolean) {
        _normalizeVolume.value = enabled
        prefs.edit().putBoolean(KEY_NORMALIZE, enabled).apply()
        applyLoudness(currentResolved?.loudnessDb)
    }

    fun setSponsorBlockEnabled(enabled: Boolean) {
        _sponsorBlockEnabled.value = enabled
        prefs.edit().putBoolean(KEY_SPONSORBLOCK, enabled).apply()
    }

    fun setBackgroundStyle(style: BackgroundStyle) {
        _backgroundStyle.value = style
        prefs.edit().putString(KEY_BG_STYLE, style.id).apply()
    }

    fun setAccentPreset(preset: AccentPreset) {
        _dynamicCoverAccent.value = false
        _accentPreset.value = preset
        prefs.edit()
            .putBoolean(KEY_DYNAMIC_COVER_ACCENT, false)
            .putString(KEY_ACCENT, preset.id)
            .apply()
    }

    fun activeThemePreset(id: String = _themePresetId.value): ThemePresetSpec {
        return themeCatalog.presets.firstOrNull { it.id == id }
            ?: themeCatalog.presets.firstOrNull()
            ?: ThemePresetSpec()
    }

    fun applyThemePreset(preset: ThemePresetSpec) {
        val nextAppearance = if (preset.isLight) AppearanceMode.LIGHT else AppearanceMode.DARK
        val nextStyle = NowPlayingStyleOption.fromId(preset.nowPlayingStyle)
        val mappedAccent = when (preset.accentHex.uppercase()) {
            "#38BDF8", "#38B6FF", "#60A5FA", "#339EFF" -> AccentPreset.COBALT
            "#1ED760", "#29CC85" -> AccentPreset.EMERALD
            "#F59E0B", "#D97706", "#FFA82E" -> AccentPreset.AMBER
            "#A870FF" -> AccentPreset.VIOLET
            "#FF7EB6", "#EC4899" -> AccentPreset.SAKURA
            "#FBBF24", "#FACC15" -> AccentPreset.GOLD
            else -> AccentPreset.COBHAM_RED
        }
        _themePresetId.value = preset.id
        _appearanceMode.value = nextAppearance
        _dynamicCoverAccent.value = preset.useDynamicCoverAccent
        _nowPlayingStyle.value = nextStyle
        if (!preset.useDynamicCoverAccent) {
            _accentPreset.value = mappedAccent
        }
        prefs.edit()
            .putString(KEY_THEME_PRESET, preset.id)
            .putString(KEY_APPEARANCE_MODE, nextAppearance.id)
            .putBoolean(KEY_DYNAMIC_COVER_ACCENT, preset.useDynamicCoverAccent)
            .putString(KEY_NOW_PLAYING_STYLE, nextStyle.id)
            .putString(KEY_ACCENT, _accentPreset.value.id)
            .apply()
    }

    fun setAppearanceMode(mode: AppearanceMode) {
        _appearanceMode.value = mode
        prefs.edit().putString(KEY_APPEARANCE_MODE, mode.id).apply()
    }

    fun setDynamicCoverAccent(enabled: Boolean) {
        _dynamicCoverAccent.value = enabled
        prefs.edit().putBoolean(KEY_DYNAMIC_COVER_ACCENT, enabled).apply()
    }

    fun updateDynamicAccentArgb(argb: Int?) {
        _dynamicAccentArgb.value = argb
    }

    fun setNowPlayingStyle(style: NowPlayingStyleOption) {
        _nowPlayingStyle.value = style
        prefs.edit().putString(KEY_NOW_PLAYING_STYLE, style.id).apply()
    }

    fun setSeasonalMode(mode: SeasonalModeOption) {
        _seasonalMode.value = mode
        prefs.edit().putString(KEY_SEASONAL_MODE, mode.id).apply()
        refreshActiveOccasion()
    }

    fun setSeasonalManualId(id: String) {
        _seasonalMode.value = SeasonalModeOption.MANUAL
        _seasonalManualId.value = id
        prefs.edit()
            .putString(KEY_SEASONAL_MODE, SeasonalModeOption.MANUAL.id)
            .putString(KEY_SEASONAL_MANUAL, id)
            .apply()
        refreshActiveOccasion()
    }

    fun setEffectIntensity(intensity: EffectIntensityOption) {
        _effectIntensity.value = intensity
        prefs.edit().putString(KEY_EFFECT_INTENSITY, intensity.id).apply()
    }

    fun setBirthday(month: Int, day: Int) {
        val m = month.coerceIn(0, 12)
        val d = day.coerceIn(0, 31)
        _birthdayMonth.value = m
        _birthdayDay.value = d
        prefs.edit()
            .putInt(KEY_BIRTHDAY_MONTH, m)
            .putInt(KEY_BIRTHDAY_DAY, d)
            .apply()
        refreshActiveOccasion()
    }

    fun refreshActiveOccasion() {
        _activeOccasionResult.value = computeActiveOccasion()
        syncSeasonalHomeIconIfNeeded()
    }

    private fun currentLogoOccasionId(): String? =
        if (_seasonalMode.value == SeasonalModeOption.OFF) null else _activeOccasionResult.value.occasion?.id

    private fun syncSeasonalHomeIconIfNeeded() {
        if (_seasonalHomeIconAuto.value) {
            _activeSeasonalHomeIcon.value = AppIconChoice.syncSeasonalHomeIcon(appContext, currentLogoOccasionId())
        }
    }

    fun setAppIcon(choice: AppIconChoice) {
        _appIconChoice.value = choice
        _seasonalHomeIconAuto.value = false
        _activeSeasonalHomeIcon.value = null
        AppIconChoice.apply(appContext, choice)
    }

    fun setSeasonalHomeIconAuto(enabled: Boolean) {
        _seasonalHomeIconAuto.value = enabled
        if (enabled) _appIconChoice.value = AppIconChoice.COBHAM
        _activeSeasonalHomeIcon.value = AppIconChoice.setAutoSeasonalHomeIcon(appContext, enabled, currentLogoOccasionId())
    }

    fun setSeasonalHomeIcon(icon: SeasonalHomeIcon) {
        _appIconChoice.value = AppIconChoice.COBHAM
        _seasonalHomeIconAuto.value = false
        _activeSeasonalHomeIcon.value = icon
        AppIconChoice.applySeasonalHomeIcon(appContext, icon, autoSync = false)
    }

    fun dismissOccasionBanner(occasionId: String) {
        val key = todayOccasionDismissKey(occasionId)
        _dismissedOccasionKey.value = key
        prefs.edit().putString(KEY_DISMISSED_OCCASION, key).apply()
    }

    fun shouldShowOccasionBanner(occasion: OccasionSpec?, dismissedKey: String): Boolean {
        if (occasion == null || !occasion.showGreetingBanner) return false
        return dismissedKey != todayOccasionDismissKey(occasion.id)
    }

    private fun todayOccasionDismissKey(id: String): String {
        val now = LocalDate.now()
        return "${now.year}-${now.monthValue}-${now.dayOfMonth}:$id"
    }

    private fun computeActiveOccasion(): ActiveOccasionResult {
        val now = LocalDate.now()
        return runCatching {
            CoreBridge.activeOccasionSync(
                year = now.year,
                month = now.monthValue,
                day = now.dayOfMonth,
                mode = _seasonalMode.value.id,
                manualId = _seasonalManualId.value,
                birthdayMonth = _birthdayMonth.value,
                birthdayDay = _birthdayDay.value,
            )
        }.getOrElse { ActiveOccasionResult() }
    }

    fun showToast(msg: String) {
        toastJob?.cancel()
        _toastMessage.value = msg
        toastJob = scope.launch {
            delay(2800L)
            _toastMessage.value = null
        }
    }

    // --- Persistence helpers ---
    private fun loadEqConfig(): EqConfig {
        val raw = prefs.getString(KEY_EQ, null) ?: return EqConfig()
        return runCatching { CoreBridge.json.decodeFromString(EqConfig.serializer(), raw).normalized() }
            .getOrElse { EqConfig() }
    }

    private fun saveEqConfig(cfg: EqConfig) {
        val raw = CoreBridge.json.encodeToString(EqConfig.serializer(), cfg)
        prefs.edit().putString(KEY_EQ, raw).apply()
    }

    private fun loadSpaceConfig(): AcousticSpaceConfig {
        val raw = prefs.getString(KEY_SPACE, null) ?: return AcousticSpaceConfig()
        return runCatching { CoreBridge.json.decodeFromString(AcousticSpaceConfig.serializer(), raw) }
            .getOrElse { AcousticSpaceConfig() }
    }

    private fun saveSpaceConfig(cfg: AcousticSpaceConfig) {
        val raw = CoreBridge.json.encodeToString(AcousticSpaceConfig.serializer(), cfg)
        prefs.edit().putString(KEY_SPACE, raw).apply()
    }

    private fun loadDownloads(): List<DownloadedItem> {
        val raw = prefs.getString(KEY_DOWNLOADS, null) ?: return emptyList()
        return runCatching {
            CoreBridge.json.decodeFromString(ListSerializer(DownloadedItem.serializer()), raw)
                .filter { offlineFileFor(it.videoId).exists() }
        }.getOrElse { emptyList() }
    }

    private fun saveDownloads(items: List<DownloadedItem>) {
        val raw = CoreBridge.json.encodeToString(ListSerializer(DownloadedItem.serializer()), items)
        prefs.edit().putString(KEY_DOWNLOADS, raw).apply()
    }

    private fun loadSavedAccounts(): List<SavedGoogleAccount> {
        val raw = prefs.getString(KEY_SAVED_ACCOUNTS, null) ?: return emptyList()
        return runCatching {
            CoreBridge.json.decodeFromString(ListSerializer(SavedGoogleAccount.serializer()), raw)
        }.getOrElse { emptyList() }
    }

    private fun saveSavedAccounts(items: List<SavedGoogleAccount>) {
        val raw = CoreBridge.json.encodeToString(ListSerializer(SavedGoogleAccount.serializer()), items)
        prefs.edit().putString(KEY_SAVED_ACCOUNTS, raw).apply()
    }

    companion object {
        private const val PREFS_NAME = "cobham_music_prefs"
        private const val KEY_COOKIE = "cookie"
        private const val KEY_SAVED_ACCOUNTS = "saved_accounts"
        private const val KEY_ACTIVE_ACCOUNT_ID = "active_account_id"
        private const val KEY_SPOTIFY_CRED = "spotify_cred"
        private const val KEY_LANG = "lang"
        private const val KEY_COUNTRY = "country"
        private const val KEY_QUALITY = "quality"
        private const val KEY_NORMALIZE = "normalize"
        private const val KEY_SPONSORBLOCK = "sponsorblock"
        private const val KEY_BG_STYLE = "bg_style"
        private const val KEY_ACCENT = "accent"
        private const val KEY_REPEAT = "repeat"
        private const val KEY_EQ = "eq_config"
        private const val KEY_SPACE = "space_config"
        private const val KEY_DOWNLOADS = "downloads_index"
        private const val KEY_LYRICS_FONT = "lyrics_font_scale"
        private const val KEY_LYRICS_CENTER = "lyrics_centered"
        private const val KEY_THEME_PRESET = "theme_preset_id"
        private const val KEY_APPEARANCE_MODE = "appearance_mode"
        private const val KEY_DYNAMIC_COVER_ACCENT = "dynamic_cover_accent"
        private const val KEY_NOW_PLAYING_STYLE = "now_playing_style"
        private const val KEY_SEASONAL_MODE = "seasonal_mode"
        private const val KEY_SEASONAL_MANUAL = "seasonal_manual_id"
        private const val KEY_EFFECT_INTENSITY = "effect_intensity"
        private const val KEY_BIRTHDAY_MONTH = "birthday_month"
        private const val KEY_BIRTHDAY_DAY = "birthday_day"
        private const val KEY_DISMISSED_OCCASION = "dismissed_occasion_key"

        @Volatile
        private var instance: PlayerController? = null

        fun getInstance(context: Context): PlayerController {
            return instance ?: synchronized(this) {
                instance ?: PlayerController(context.applicationContext).also { instance = it }
            }
        }
    }
}
