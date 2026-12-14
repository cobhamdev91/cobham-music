package com.cobham.music.ui

import androidx.annotation.OptIn
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.DownloadDone
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.RepeatOne
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.media3.common.util.UnstableApi
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.IosPillChip
import com.cobham.music.core.IosSegmentedControl
import com.cobham.music.core.IosSlider
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.core.RepeatOption
import com.cobham.music.core.SleepTimerState
import com.cobham.music.core.formatDuration
import com.cobham.music.player.PlayerController

@OptIn(UnstableApi::class)
@Composable
fun NowPlayingScreen(
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
    onOpenEffects: () -> Unit,
    onAddToPlaylist: (MusicItem) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val item by controller.currentItem.collectAsState()
    val isPlaying by controller.isPlaying.collectAsState()
    val isLoading by controller.isLoading.collectAsState()
    val positionSecs by controller.positionSecs.collectAsState()
    val durationSecs by controller.durationSecs.collectAsState()
    val shuffle by controller.shuffleEnabled.collectAsState()
    val repeat by controller.repeatMode.collectAsState()
    val liked by controller.liked.collectAsState()
    val videoMode by controller.videoMode.collectAsState()
    val canPlayVideo by controller.canPlayVideo.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val eq by controller.eqConfig.collectAsState()
    val space by controller.spaceConfig.collectAsState()
    val sleepTimer by controller.sleepTimer.collectAsState()
    val errorMsg by controller.errorMessage.collectAsState()
    val lyrics by controller.lyrics.collectAsState()
    val offsetMs by controller.lyricsOffsetMs.collectAsState()

    val track = item ?: return
    val isDownloaded = remember(downloads, track.videoId) { downloads.any { it.videoId == track.videoId } }
    val effectsActive = eq.enabled || space.isActive

    var showLyrics by remember { mutableStateOf(false) }
    var showQueueSheet by remember { mutableStateOf(false) }
    var showSleepSheet by remember { mutableStateOf(false) }
    var draggingSlider by remember { mutableStateOf(false) }
    var sliderVal by remember { mutableFloatStateOf(0f) }

    val displayPos = if (draggingSlider) sliderVal.toDouble() else positionSecs
    val safeDur = durationSecs.coerceAtLeast(1.0)

    val liveLyricLine = remember(lyrics, positionSecs, offsetMs) {
        val data = lyrics ?: return@remember null
        if (!data.isSynced) return@remember null
        val idx = data.activeIndex(positionSecs, offsetMs) ?: return@remember null
        data.lines.getOrNull(idx)?.text?.takeIf { it.isNotBlank() }
    }

    // Solid opaque base + ambient gradient, absorbing all stray touches & scrolls so background never moves
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg)
            .background(
                Brush.verticalGradient(
                    colorStops = arrayOf(
                        0.0f to palette.accent.copy(alpha = 0.24f),
                        0.42f to palette.surface,
                        1.0f to palette.bg,
                    ),
                ),
            )
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = {},
            )
            .pointerInput(Unit) {
                awaitPointerEventScope {
                    while (true) {
                        val event = awaitPointerEvent()
                        if (event.type == PointerEventType.Scroll) {
                            event.changes.forEach { it.consume() }
                        }
                    }
                }
            }
            .pointerInput(Unit) {
                var dragY = 0f
                detectVerticalDragGestures(
                    onDragStart = { dragY = 0f },
                    onDragEnd = {
                        if (dragY > 140f) onDismiss()
                        dragY = 0f
                    },
                    onVerticalDrag = { change, dragAmount ->
                        change.consume()
                        dragY += dragAmount
                    },
                )
            },
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp),
        ) {
            // Subtle iOS grabber pill
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 6.dp),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .width(36.dp)
                        .height(4.dp)
                        .clip(CircleShape)
                        .background(Color.White.copy(alpha = 0.28f)),
                )
            }

            // Top chrome
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 2.dp, bottom = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                IconButton(onClick = onDismiss) {
                    Icon(Icons.Rounded.KeyboardArrowDown, null, tint = Color.White, modifier = Modifier.size(28.dp))
                }

                if (canPlayVideo) {
                    IosSegmentedControl(
                        options = listOf(L10n.t("audio_mode", lang), L10n.t("video_mode", lang)),
                        selectedIndex = if (videoMode) 1 else 0,
                        onSelect = { idx ->
                            if ((idx == 1) != videoMode) controller.toggleVideoMode()
                        },
                    )
                } else {
                    Spacer(Modifier.width(40.dp))
                }

                IconButton(onClick = onOpenEffects) {
                    Icon(
                        imageVector = Icons.Rounded.Equalizer,
                        contentDescription = L10n.t("audio_effects", lang),
                        tint = if (effectsActive) palette.accent else Color.White.copy(alpha = 0.9f),
                    )
                }
            }

            // Main center stage: Lyrics OR Video MV OR Swipeable Artwork + Live Lyric Pill
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.Center,
            ) {
                when {
                    showLyrics -> {
                        LyricsPanel(controller = controller, lang = lang)
                    }
                    videoMode -> {
                        AndroidView(
                            modifier = Modifier
                                .fillMaxWidth()
                                .aspectRatio(16f / 9f)
                                .clip(RoundedCornerShape(16.dp))
                                .background(Color.Black),
                            factory = { ctx ->
                                PlayerView(ctx).apply {
                                    useController = false
                                    resizeMode = AspectRatioFrameLayout.RESIZE_MODE_FIT
                                    player = controller.player
                                }
                            },
                            update = { view ->
                                if (view.player !== controller.player) {
                                    view.player = controller.player
                                }
                            },
                            onRelease = { view ->
                                view.player = null
                            },
                        )
                    }
                    else -> {
                        Box(
                            modifier = Modifier.pointerInput(track.videoId) {
                                var dragX = 0f
                                detectHorizontalDragGestures(
                                    onDragStart = { dragX = 0f },
                                    onDragEnd = {
                                        if (dragX < -72f) controller.next()
                                        else if (dragX > 72f) controller.previous()
                                        dragX = 0f
                                    },
                                    onHorizontalDrag = { change, dragAmount ->
                                        change.consume()
                                        dragX += dragAmount
                                    },
                                )
                            },
                        ) {
                            CoverArtwork(
                                url = track.thumbnail,
                                size = 286.dp,
                                cornerRadius = 18.dp,
                                imagePx = 800,
                                modifier = Modifier.shadow(22.dp, RoundedCornerShape(18.dp)),
                            )
                        }
                        if (!liveLyricLine.isNullOrBlank()) {
                            Spacer(Modifier.height(12.dp))
                            Box(
                                modifier = Modifier
                                    .clip(RoundedCornerShape(12.dp))
                                    .background(Color.White.copy(alpha = 0.11f))
                                    .clickable { showLyrics = true }
                                    .padding(horizontal = 14.dp, vertical = 6.dp),
                            ) {
                                Text(
                                    text = liveLyricLine,
                                    color = Color.White.copy(alpha = 0.94f),
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    maxLines = 2,
                                    textAlign = TextAlign.Center,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                    }
                }
            }

            if (errorMsg != null) {
                Text(
                    text = errorMsg ?: "",
                    color = Color(0xFFFF6B6B),
                    fontSize = 12.sp,
                    maxLines = 2,
                    modifier = Modifier.padding(bottom = 4.dp),
                )
            }

            // Track title & Like
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = track.title,
                        color = Color.White,
                        fontSize = 19.sp,
                        fontWeight = FontWeight.Bold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = track.artists.ifBlank { track.subtitle },
                        color = Color.White.copy(alpha = 0.68f),
                        fontSize = 14.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(onClick = { controller.toggleLike() }) {
                    Icon(
                        imageVector = if (liked == true) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                        contentDescription = null,
                        tint = if (liked == true) palette.accent else Color.White.copy(alpha = 0.78f),
                    )
                }
            }

            Spacer(Modifier.height(6.dp))

            // Slim Apple Music / iOS Scrubber
            IosSlider(
                value = displayPos.toFloat().coerceIn(0f, safeDur.toFloat()),
                valueRange = 0f..safeDur.toFloat(),
                onValueChange = {
                    draggingSlider = true
                    sliderVal = it
                },
                onValueChangeFinished = {
                    controller.seekTo(sliderVal.toDouble())
                    draggingSlider = false
                },
                activeColor = Color.White,
                inactiveColor = Color.White.copy(alpha = 0.22f),
                thumbColor = Color.White,
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(formatDuration(displayPos), color = Color.White.copy(alpha = 0.55f), fontSize = 11.sp)
                Text(formatDuration(durationSecs), color = Color.White.copy(alpha = 0.55f), fontSize = 11.sp)
            }

            Spacer(Modifier.height(8.dp))

            // Apple Music / iOS transport controls
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                IconButton(onClick = { controller.toggleShuffle() }) {
                    Icon(
                        Icons.Rounded.Shuffle,
                        null,
                        tint = if (shuffle) palette.accent else Color.White.copy(alpha = 0.65f),
                    )
                }
                IconButton(onClick = { controller.previous() }) {
                    Icon(Icons.Rounded.SkipPrevious, null, tint = Color.White, modifier = Modifier.size(34.dp))
                }
                Box(
                    modifier = Modifier
                        .size(62.dp)
                        .clip(CircleShape)
                        .background(Color.White)
                        .clickable { controller.togglePlayPause() },
                    contentAlignment = Alignment.Center,
                ) {
                    if (isLoading) {
                        CircularProgressIndicator(color = Color.Black, strokeWidth = 2.5.dp, modifier = Modifier.size(24.dp))
                    } else {
                        Icon(
                            imageVector = if (isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            contentDescription = null,
                            tint = Color.Black,
                            modifier = Modifier.size(34.dp),
                        )
                    }
                }
                IconButton(onClick = { controller.next() }) {
                    Icon(Icons.Rounded.SkipNext, null, tint = Color.White, modifier = Modifier.size(34.dp))
                }
                IconButton(onClick = { controller.cycleRepeatMode() }) {
                    Icon(
                        imageVector = if (repeat == RepeatOption.ONE) Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                        contentDescription = null,
                        tint = if (repeat != RepeatOption.OFF) palette.accent else Color.White.copy(alpha = 0.65f),
                    )
                }
            }

            Spacer(Modifier.height(10.dp))

            // Compact bottom utility bar
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = 10.dp),
                horizontalArrangement = Arrangement.SpaceEvenly,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                IconButton(onClick = { showLyrics = !showLyrics }) {
                    Icon(
                        Icons.Rounded.Lyrics,
                        contentDescription = L10n.t("lyrics", lang),
                        tint = if (showLyrics) palette.accent else Color.White.copy(alpha = 0.72f),
                        modifier = Modifier.size(22.dp),
                    )
                }
                IconButton(onClick = onOpenEffects) {
                    Icon(
                        Icons.Rounded.Equalizer,
                        contentDescription = L10n.t("audio_effects", lang),
                        tint = if (effectsActive) palette.accent else Color.White.copy(alpha = 0.72f),
                        modifier = Modifier.size(22.dp),
                    )
                }
                IconButton(onClick = { if (!isDownloaded) controller.downloadTrack(track) }) {
                    Icon(
                        imageVector = if (isDownloaded) Icons.Rounded.DownloadDone else Icons.Rounded.Download,
                        contentDescription = L10n.t("download", lang),
                        tint = if (isDownloaded) palette.accent else Color.White.copy(alpha = 0.72f),
                        modifier = Modifier.size(22.dp),
                    )
                }
                if (controller.isSignedIn) {
                    IconButton(onClick = { onAddToPlaylist(track) }) {
                        Icon(Icons.Rounded.PlaylistAdd, null, tint = Color.White.copy(alpha = 0.72f), modifier = Modifier.size(22.dp))
                    }
                }
                IconButton(onClick = { showSleepSheet = true }) {
                    Icon(
                        Icons.Rounded.Bedtime,
                        contentDescription = L10n.t("sleep_timer", lang),
                        tint = if (sleepTimer !is SleepTimerState.Off) palette.accent else Color.White.copy(alpha = 0.72f),
                        modifier = Modifier.size(22.dp),
                    )
                }
                IconButton(onClick = { showQueueSheet = true }) {
                    Icon(Icons.Rounded.QueueMusic, null, tint = Color.White.copy(alpha = 0.72f), modifier = Modifier.size(22.dp))
                }
            }
        }
    }

    if (showQueueSheet) {
        QueueBottomSheet(controller = controller, lang = lang, onDismiss = { showQueueSheet = false })
    }
    if (showSleepSheet) {
        SleepTimerBottomSheet(controller = controller, lang = lang, onDismiss = { showSleepSheet = false })
    }
}

@Composable
private fun LyricsPanel(
    controller: PlayerController,
    lang: AppLanguage,
) {
    val palette = LocalCobhamPalette.current
    val lyrics by controller.lyrics.collectAsState()
    val extras by controller.lyricsExtras.collectAsState()
    val offsetMs by controller.lyricsOffsetMs.collectAsState()
    val showTrans by controller.showTranslation.collectAsState()
    val showRoman by controller.showRomanization.collectAsState()
    val translating by controller.translatingLyrics.collectAsState()
    val posSecs by controller.positionSecs.collectAsState()

    val data = lyrics
    if (data == null || (!data.isSynced && data.plain.isBlank())) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(L10n.t("no_lyrics", lang), color = palette.textMuted, fontSize = 15.sp)
        }
        return
    }

    val activeIdx = remember(data, posSecs, offsetMs) { data.activeIndex(posSecs, offsetMs) }
    val listState = rememberLazyListState()

    LaunchedEffect(activeIdx) {
        if (activeIdx != null && activeIdx >= 0) {
            listState.animateScrollToItem((activeIdx - 2).coerceAtLeast(0))
        }
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            IosPillChip(
                label = L10n.t("translate", lang),
                selected = showTrans,
                onClick = { controller.toggleTranslation() },
            )
            IosPillChip(
                label = L10n.t("romanize", lang),
                selected = showRoman,
                onClick = { controller.toggleRomanization() },
            )
            Spacer(Modifier.weight(1f))
            if (data.isSynced) {
                TextButton(onClick = { controller.adjustLyricsOffset(-200) }, contentPadding = PaddingValues(4.dp)) {
                    Text("-0.2s", fontSize = 11.sp, color = Color.White.copy(alpha = 0.72f))
                }
                TextButton(onClick = { controller.adjustLyricsOffset(200) }, contentPadding = PaddingValues(4.dp)) {
                    Text("+0.2s", fontSize = 11.sp, color = Color.White.copy(alpha = 0.72f))
                }
            }
        }

        if (translating) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(bottom = 6.dp),
                horizontalArrangement = Arrangement.Center,
            ) {
                CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp, color = Color.White)
            }
        }

        if (data.isSynced) {
            LazyColumn(
                state = listState,
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(vertical = 24.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                itemsIndexed(data.lines) { idx, line ->
                    val isCur = idx == activeIdx
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(8.dp))
                            .clickable { controller.seekTo(line.timeSecs) }
                            .padding(vertical = 4.dp),
                    ) {
                        Text(
                            text = line.text,
                            color = if (isCur) Color.White else Color.White.copy(alpha = 0.42f),
                            fontSize = if (isCur) 21.sp else 16.sp,
                            fontWeight = if (isCur) FontWeight.Bold else FontWeight.SemiBold,
                        )
                        if (showRoman) {
                            extras?.roman?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { rom ->
                                Text(text = rom, color = Color.White.copy(alpha = 0.65f), fontSize = 13.sp)
                            }
                        }
                        if (showTrans) {
                            extras?.trans?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { tr ->
                                Text(text = tr, color = palette.accent, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                            }
                        }
                    }
                }
            }
        } else {
            val plainLines = remember(data.plain) { data.plain.lines() }
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(vertical = 16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                itemsIndexed(plainLines) { idx, line ->
                    Column {
                        Text(text = line, color = Color.White, fontSize = 16.sp)
                        if (showRoman) {
                            extras?.roman?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { rom ->
                                Text(text = rom, color = Color.White.copy(alpha = 0.65f), fontSize = 13.sp)
                            }
                        }
                        if (showTrans) {
                            extras?.trans?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { tr ->
                                Text(text = tr, color = palette.accent, fontSize = 14.sp)
                            }
                        }
                    }
                }
            }
        }
    }
}

@kotlin.OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun QueueBottomSheet(
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val queue by controller.queue.collectAsState()
    val currentIdx by controller.currentIndex.collectAsState()

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = palette.surface,
    ) {
        Column(modifier = Modifier.fillMaxWidth().padding(bottom = 24.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    "${L10n.t("queue", lang)} (${queue.size})",
                    color = palette.textPrimary,
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                )
                IconButton(onClick = onDismiss) {
                    Icon(Icons.Rounded.Close, null, tint = palette.textSecondary)
                }
            }
            if (queue.isEmpty()) {
                Text(
                    L10n.t("queue_empty", lang),
                    color = palette.textMuted,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.fillMaxWidth().padding(32.dp),
                )
            } else {
                LazyColumn(modifier = Modifier.height(380.dp)) {
                    itemsIndexed(queue, key = { i, it -> "q_${i}_${it.stableId}" }) { idx, item ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .background(if (idx == currentIdx) palette.accentSoft else Color.Transparent)
                                .clickable { controller.jumpToQueueIndex(idx) }
                                .padding(horizontal = 16.dp, vertical = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            CoverArtwork(url = item.thumbnail, size = 42.dp, cornerRadius = 6.dp, imagePx = 128)
                            Spacer(Modifier.width(10.dp))
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    item.title,
                                    color = if (idx == currentIdx) palette.accent else palette.textPrimary,
                                    fontSize = 14.sp,
                                    fontWeight = FontWeight.Medium,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    item.artists,
                                    color = palette.textSecondary,
                                    fontSize = 12.sp,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            IconButton(onClick = { controller.removeFromQueue(idx) }) {
                                Icon(Icons.Rounded.DeleteOutline, null, tint = palette.textMuted, modifier = Modifier.size(18.dp))
                            }
                        }
                    }
                }
            }
        }
    }
}

@kotlin.OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SleepTimerBottomSheet(
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val state by controller.sleepTimer.collectAsState()

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = palette.surface,
    ) {
        Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 8.dp)) {
            Text(
                text = L10n.t("sleep_timer", lang),
                color = palette.textPrimary,
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
            )
            if (state is SleepTimerState.Countdown) {
                Text(
                    text = formatDuration((state as SleepTimerState.Countdown).remainingSecs.toDouble()),
                    color = palette.accent,
                    fontSize = 14.sp,
                    modifier = Modifier.padding(top = 4.dp),
                )
            }
            Spacer(Modifier.height(10.dp))

            val entries = listOf(
                L10n.t("sleep_off", lang) to { controller.cancelSleepTimer() },
                L10n.t("sleep_end_of_track", lang) to { controller.setSleepTimerEndOfTrack() },
                L10n.t("sleep_15m", lang) to { controller.setSleepTimerMinutes(15) },
                L10n.t("sleep_30m", lang) to { controller.setSleepTimerMinutes(30) },
                L10n.t("sleep_45m", lang) to { controller.setSleepTimerMinutes(45) },
                L10n.t("sleep_60m", lang) to { controller.setSleepTimerMinutes(60) },
            )
            entries.forEach { (label, action) ->
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 4.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .clickable {
                            action()
                            onDismiss()
                        },
                    color = palette.surfaceElevated,
                ) {
                    Text(
                        text = label,
                        color = palette.textPrimary,
                        fontSize = 15.sp,
                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
                    )
                }
            }
            Spacer(Modifier.height(24.dp))
        }
    }
}
