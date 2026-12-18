package com.cobham.music.ui

import android.graphics.Bitmap
import android.graphics.drawable.BitmapDrawable
import androidx.activity.compose.BackHandler
import androidx.annotation.OptIn
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.captionBarPadding
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.FormatListBulleted
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.CloseFullscreen
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.DownloadForOffline
import androidx.compose.material.icons.rounded.FastForward
import androidx.compose.material.icons.rounded.FastRewind
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.FormatQuote
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.MoreHoriz
import androidx.compose.material.icons.rounded.OpenInFull
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.RepeatOne
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.media3.common.util.UnstableApi
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView
import coil.ImageLoader
import coil.compose.AsyncImage
import coil.request.ImageRequest
import coil.request.SuccessResult
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.ImageUrl
import com.cobham.music.core.IosGroupedCard
import com.cobham.music.core.IosHorizontalPillRow
import com.cobham.music.core.IosNavRow
import com.cobham.music.core.IosRowDivider
import com.cobham.music.core.IosSegmentedControl
import com.cobham.music.core.IosSlider
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.core.NowPlayingStyleOption
import com.cobham.music.core.RepeatOption
import com.cobham.music.core.SleepTimerState
import com.cobham.music.core.formatDuration
import com.cobham.music.player.PlayerController
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlin.math.abs

private data class AmbientTones(
    val primary: Color = Color(0xFF2E1C26),
    val secondary: Color = Color(0xFF14141C),
    val vibrantAccent: Color = Color(0xFFFF4261),
)

private suspend fun extractAmbientTones(context: android.content.Context, url: String): AmbientTones {
    if (url.isBlank()) return AmbientTones()
    return withContext(Dispatchers.IO) {
        runCatching {
            val loader = ImageLoader(context)
            val req = ImageRequest.Builder(context)
                .data(ImageUrl.sized(url, 180))
                .size(32)
                .allowHardware(false)
                .build()
            val result = loader.execute(req) as? SuccessResult ?: return@runCatching AmbientTones()
            val src = (result.drawable as? BitmapDrawable)?.bitmap ?: return@runCatching AmbientTones()
            val bmp = Bitmap.createScaledBitmap(src, 16, 16, true)

            fun pickTone(upperHalf: Boolean): Color {
                var rSum = 0.0
                var gSum = 0.0
                var bSum = 0.0
                var wSum = 0.0
                for (y in 0 until 16) {
                    for (x in 0 until 16) {
                        val isUpper = (x + y) < 16
                        if (isUpper != upperHalf) continue
                        val px = bmp.getPixel(x, y)
                        val r = ((px shr 16) and 0xFF) / 255.0
                        val g = ((px shr 8) and 0xFF) / 255.0
                        val b = (px and 0xFF) / 255.0
                        val mx = maxOf(r, g, b)
                        val mn = minOf(r, g, b)
                        val sat = if (mx > 0.01) (mx - mn) / mx else 0.0
                        val weight = 0.25 + sat * sat * 2.2
                        rSum += r * weight
                        gSum += g * weight
                        bSum += b * weight
                        wSum += weight
                    }
                }
                if (wSum <= 0.0) return Color(0xFF1C1C24)
                val r = ((rSum / wSum) * 0.55 + 0.06).coerceAtMost(0.42).toFloat()
                val g = ((gSum / wSum) * 0.55 + 0.06).coerceAtMost(0.42).toFloat()
                val b = ((bSum / wSum) * 0.55 + 0.08).coerceAtMost(0.46).toFloat()
                return Color(r, g, b, 1f)
            }

            var bestR = 1.0
            var bestG = 0.26
            var bestB = 0.38
            var bestScore = 0.0
            for (y in 0 until 16) {
                for (x in 0 until 16) {
                    val px = bmp.getPixel(x, y)
                    val r = ((px shr 16) and 0xFF) / 255.0
                    val g = ((px shr 8) and 0xFF) / 255.0
                    val b = (px and 0xFF) / 255.0
                    val mx = maxOf(r, g, b)
                    val mn = minOf(r, g, b)
                    val sat = if (mx > 0.01) (mx - mn) / mx else 0.0
                    val lum = 0.299 * r + 0.587 * g + 0.114 * b
                    val lumFit = 1.0 - abs(lum - 0.56) * 1.4
                    val score = sat * sat * lumFit.coerceAtLeast(0.1)
                    if (score > bestScore) {
                        bestScore = score
                        bestR = r
                        bestG = g
                        bestB = b
                    }
                }
            }
            val vibrant = if (bestScore > 0.08) {
                val boost = if (maxOf(bestR, bestG, bestB) < 0.72) 1.25 else 1.0
                Color(
                    red = (bestR * boost).coerceAtMost(1.0).toFloat(),
                    green = (bestG * boost).coerceAtMost(1.0).toFloat(),
                    blue = (bestB * boost).coerceAtMost(1.0).toFloat(),
                    alpha = 1f,
                )
            } else {
                Color(0xFFFF4261)
            }

            AmbientTones(primary = pickTone(true), secondary = pickTone(false), vibrantAccent = vibrant)
        }.getOrElse { AmbientTones() }
    }
}

/**
 * 1:1 Android counterpart to iOS `NowPlayingSheet.swift`:
 * - Artwork-sampled dual-tone ambient backdrop (100% opaque, zero bleed-through)
 * - Top chrome: Chevron Down | "Playing from ..." | Circular Queue & Unified Actions buttons
 * - Capsule Audio / Video switch above artwork
 * - Swipeable artwork -> Track header + Heart -> Slim Apple Music scrubber -> 5 Transport controls
 * - Inline scrollable Lyrics card (Translate / Romanize / AA / Sync offset) & Artist / Related cards below
 */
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
    val context = LocalContext.current

    val item by controller.currentItem.collectAsState()
    val contextTitle by controller.contextTitle.collectAsState()
    val isPlaying by controller.isPlaying.collectAsState()
    val isLoading by controller.isLoading.collectAsState()
    val positionSecs by controller.positionSecs.collectAsState()
    val durationSecs by controller.durationSecs.collectAsState()
    val shuffle by controller.shuffleEnabled.collectAsState()
    val repeat by controller.repeatMode.collectAsState()
    val liked by controller.liked.collectAsState()
    val videoMode by controller.videoMode.collectAsState()
    val canPlayVideo by controller.canPlayVideo.collectAsState()
    val eq by controller.eqConfig.collectAsState()
    val space by controller.spaceConfig.collectAsState()
    val pitch by controller.pitchSemitones.collectAsState()
    val speed by controller.playbackSpeed.collectAsState()
    val sleepTimer by controller.sleepTimer.collectAsState()
    val activeDownloads by controller.activeDownloads.collectAsState()
    val errorMsg by controller.errorMessage.collectAsState()
    val nowPlayingStyle by controller.nowPlayingStyle.collectAsState()
    val activeOccasionResult by controller.activeOccasionResult.collectAsState()
    val effectIntensity by controller.effectIntensity.collectAsState()

    val track = item ?: return

    var ambient by remember { mutableStateOf(AmbientTones()) }
    LaunchedEffect(track.thumbnail) {
        val extracted = extractAmbientTones(context, track.thumbnail)
        ambient = extracted
        controller.updateDynamicAccentArgb(extracted.vibrantAccent.toArgb())
    }
    val topAmbient by animateColorAsState(ambient.primary, tween(550), label = "ambientTop")
    val midAmbient by animateColorAsState(ambient.secondary, tween(550), label = "ambientMid")

    val hasActiveUtility = eq.enabled ||
        space.isActive ||
        pitch != 0 ||
        sleepTimer !is SleepTimerState.Off ||
        abs(speed - 1.0f) > 0.01f ||
        activeDownloads.containsKey(track.videoId)

    var showQueueSheet by remember { mutableStateOf(false) }
    var showActionsSheet by remember { mutableStateOf(false) }
    var showLyricsLookSheet by remember { mutableStateOf(false) }
    var showFullscreenLyrics by remember { mutableStateOf(false) }
    var draggingSlider by remember { mutableStateOf(false) }
    var sliderVal by remember { mutableFloatStateOf(0f) }

    val displayPos = if (draggingSlider) sliderVal.toDouble() else positionSecs
    val safeDur = durationSecs.coerceAtLeast(1.0)
    val pageScroll = rememberScrollState()

    // Solid opaque backdrop + touch/scroll blocker so underlying tab never scrolls or shows through
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xFF0E0E11))
            .background(
                Brush.verticalGradient(
                    colorStops = arrayOf(
                        0.0f to topAmbient,
                        0.52f to midAmbient,
                        1.0f to Color(0xFF0E0E11),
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
            },
    ) {
        if (nowPlayingStyle == NowPlayingStyleOption.FULLBLEED && track.thumbnail.isNotBlank()) {
            AsyncImage(
                model = ImageUrl.sized(track.thumbnail, 800),
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier
                    .fillMaxSize()
                    .blur(26.dp),
            )
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = 0.56f)),
            )
        }

        SeasonalAtmosphereOverlay(
            occasion = activeOccasionResult.occasion,
            intensity = effectIntensity,
            subtleScale = 0.72f,
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .captionBarPadding()
                .navigationBarsPadding(),
        ) {
            // Top Chrome matching iOS NowPlayingSheet.swift
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .pointerInput(Unit) {
                        var dy = 0f
                        detectVerticalDragGestures(
                            onDragStart = { dy = 0f },
                            onDragEnd = {
                                if (dy > 90f) onDismiss()
                                dy = 0f
                            },
                            onVerticalDrag = { change, amount ->
                                change.consume()
                                dy += amount
                            },
                        )
                    }
                    .padding(horizontal = 14.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                IconButton(
                    onClick = onDismiss,
                    modifier = Modifier.size(36.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.KeyboardArrowDown,
                        contentDescription = null,
                        tint = Color.White,
                        modifier = Modifier.size(28.dp),
                    )
                }

                Spacer(Modifier.width(6.dp))

                Text(
                    text = if (contextTitle.isNotBlank()) {
                        "${L10n.t("playing_from", lang)} $contextTitle"
                    } else {
                        L10n.t("now_playing", lang)
                    },
                    color = Color.White.copy(alpha = 0.78f),
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.weight(1f),
                )

                Spacer(Modifier.width(6.dp))

                // Circular Queue button immediately left of unified Actions button
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(CircleShape)
                        .background(Color.White.copy(alpha = 0.11f))
                        .clickable { showQueueSheet = true },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.AutoMirrored.Rounded.FormatListBulleted,
                        contentDescription = L10n.t("queue", lang),
                        tint = Color.White,
                        modifier = Modifier.size(19.dp),
                    )
                }

                Spacer(Modifier.width(7.dp))

                // Unified Actions button (Playlist, Download, EQ & Spaces, Sleep Timer, Speed)
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(CircleShape)
                        .background(Color.White.copy(alpha = 0.11f))
                        .clickable { showActionsSheet = true },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.MoreHoriz,
                        contentDescription = L10n.t("actions", lang),
                        tint = Color.White,
                        modifier = Modifier.size(20.dp),
                    )
                    if (hasActiveUtility) {
                        Box(
                            modifier = Modifier
                                .align(Alignment.TopEnd)
                                .offset(x = (-2).dp, y = 2.dp)
                                .size(8.dp)
                                .clip(CircleShape)
                                .background(palette.accent),
                        )
                    }
                }
            }

            // Vertically scrollable flow: Hero Player -> Inline Lyrics Card -> Artist & Related Cards
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .verticalScroll(pageScroll)
                    .padding(bottom = 32.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                // Capsule Audio / Video Mode Switch (white active pill, matching screenshot)
                if (canPlayVideo) {
                    Spacer(Modifier.height(4.dp))
                    AudioVideoCapsuleToggle(
                        videoMode = videoMode,
                        audioLabel = L10n.t("audio_mode", lang),
                        videoLabel = L10n.t("video_mode", lang),
                        onSelectVideo = { wantVideo ->
                            if (wantVideo != videoMode) controller.toggleVideoMode()
                        },
                    )
                }

                Spacer(Modifier.height(16.dp))

                // Swipeable Artwork / Inline Video MV
                if (videoMode && canPlayVideo) {
                    AndroidView(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 20.dp)
                            .aspectRatio(16f / 9f)
                            .clip(RoundedCornerShape(18.dp))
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
                        onRelease = { view -> view.player = null },
                    )
                } else {
                    val queue by controller.queue.collectAsState()
                    val queueIdx by controller.currentIndex.collectAsState()
                    val peekNext = remember(queue, queueIdx, shuffle, repeat, track.videoId) {
                        controller.peekNextItem()
                    }
                    val peekPrev = remember(queue, queueIdx, shuffle, repeat, track.videoId) {
                        controller.peekPreviousItem()
                    }
                    val density = LocalDensity.current
                    val haptic = LocalHapticFeedback.current
                    val swipeScope = rememberCoroutineScope()
                    val artSizeDp = if (nowPlayingStyle == NowPlayingStyleOption.LYRICS_FOCUS) 216.dp else 292.dp
                    val stridePx = with(density) { (artSizeDp + 28.dp).toPx() }
                    val dragOffsetX = remember { Animatable(0f) }
                    var swipeAnimating by remember { mutableStateOf(false) }

                    // Ensure clean center alignment if track changes via Next/Prev buttons or auto-advance
                    LaunchedEffect(track.videoId) {
                        if (!swipeAnimating && dragOffsetX.value != 0f) {
                            dragOffsetX.snapTo(0f)
                        }
                    }

                    val offsetVal = dragOffsetX.value
                    val progress = (abs(offsetVal) / stridePx).coerceIn(0f, 1f)

                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(artSizeDp + 16.dp)
                            .clipToBounds()
                            .pointerInput(track.videoId, peekNext?.videoId, peekPrev?.videoId) {
                                val velocityTracker = VelocityTracker()
                                detectHorizontalDragGestures(
                                    onDragStart = {
                                        if (swipeAnimating) return@detectHorizontalDragGestures
                                        velocityTracker.resetTracking()
                                    },
                                    onDragCancel = {
                                        if (swipeAnimating) return@detectHorizontalDragGestures
                                        swipeScope.launch {
                                            dragOffsetX.animateTo(
                                                0f,
                                                spring(
                                                    dampingRatio = Spring.DampingRatioNoBouncy,
                                                    stiffness = Spring.StiffnessMediumLow,
                                                ),
                                            )
                                        }
                                    },
                                    onDragEnd = {
                                        if (swipeAnimating) return@detectHorizontalDragGestures
                                        val vx = velocityTracker.calculateVelocity().x
                                        val cur = dragOffsetX.value
                                        val commitDist = stridePx * 0.25f
                                        val commitNext = peekNext != null && (cur < -commitDist || (cur < -24f && vx < -650f))
                                        val commitPrev = peekPrev != null && (cur > commitDist || (cur > 24f && vx > 650f))

                                        swipeScope.launch {
                                            if (commitNext) {
                                                swipeAnimating = true
                                                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                                dragOffsetX.animateTo(
                                                    -stridePx,
                                                    tween(durationMillis = 200, easing = FastOutSlowInEasing),
                                                )
                                                controller.next()
                                                dragOffsetX.snapTo(0f)
                                                swipeAnimating = false
                                            } else if (commitPrev) {
                                                swipeAnimating = true
                                                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                                dragOffsetX.animateTo(
                                                    stridePx,
                                                    tween(durationMillis = 200, easing = FastOutSlowInEasing),
                                                )
                                                controller.previous(forceTrack = true)
                                                dragOffsetX.snapTo(0f)
                                                swipeAnimating = false
                                            } else {
                                                dragOffsetX.animateTo(
                                                    0f,
                                                    spring(
                                                        dampingRatio = Spring.DampingRatioNoBouncy,
                                                        stiffness = Spring.StiffnessMediumLow,
                                                    ),
                                                )
                                            }
                                        }
                                    },
                                    onHorizontalDrag = { change, amount ->
                                        if (swipeAnimating) return@detectHorizontalDragGestures
                                        change.consume()
                                        velocityTracker.addPosition(change.uptimeMillis, change.position)
                                        val rawNext = dragOffsetX.value + amount
                                        val damped = when {
                                            rawNext < 0f && peekNext != null -> rawNext.coerceAtLeast(-stridePx)
                                            rawNext < 0f -> (dragOffsetX.value + amount * 0.28f).coerceAtLeast(-stridePx * 0.22f)
                                            rawNext > 0f && peekPrev != null -> rawNext.coerceAtMost(stridePx)
                                            else -> (dragOffsetX.value + amount * 0.28f).coerceAtMost(stridePx * 0.22f)
                                        }
                                        swipeScope.launch { dragOffsetX.snapTo(damped) }
                                    },
                                )
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        // Peeking previous artwork gliding in from the left
                        if (offsetVal > 1f && peekPrev != null) {
                            CoverArtwork(
                                url = peekPrev.thumbnail,
                                size = artSizeDp,
                                cornerRadius = 18.dp,
                                imagePx = 800,
                                modifier = Modifier
                                    .graphicsLayer {
                                        translationX = offsetVal - stridePx
                                        val s = 0.90f + 0.10f * progress
                                        scaleX = s
                                        scaleY = s
                                        alpha = 0.45f + 0.55f * progress
                                    }
                                    .shadow(18.dp, RoundedCornerShape(18.dp)),
                            )
                        }

                        // Peeking next artwork gliding in from the right
                        if (offsetVal < -1f && peekNext != null) {
                            CoverArtwork(
                                url = peekNext.thumbnail,
                                size = artSizeDp,
                                cornerRadius = 18.dp,
                                imagePx = 800,
                                modifier = Modifier
                                    .graphicsLayer {
                                        translationX = offsetVal + stridePx
                                        val s = 0.90f + 0.10f * progress
                                        scaleX = s
                                        scaleY = s
                                        alpha = 0.45f + 0.55f * progress
                                    }
                                    .shadow(18.dp, RoundedCornerShape(18.dp)),
                            )
                        }

                        // Active artwork tracking 1:1 on GPU render thread
                        if (nowPlayingStyle == NowPlayingStyleOption.VINYL) {
                            SpinningVinylDisc(
                                url = track.thumbnail,
                                size = artSizeDp,
                                isPlaying = isPlaying,
                                accent = palette.accent,
                                modifier = Modifier
                                    .graphicsLayer {
                                        translationX = offsetVal
                                        val s = 1f - 0.07f * progress
                                        scaleX = s
                                        scaleY = s
                                        alpha = 1f - 0.22f * progress
                                    }
                                    .shadow(24.dp, CircleShape),
                            )
                        } else {
                            CoverArtwork(
                                url = track.thumbnail,
                                size = artSizeDp,
                                cornerRadius = 18.dp,
                                imagePx = 800,
                                modifier = Modifier
                                    .graphicsLayer {
                                        translationX = offsetVal
                                        val s = 1f - 0.07f * progress
                                        scaleX = s
                                        scaleY = s
                                        alpha = 1f - 0.22f * progress
                                    }
                                    .shadow(24.dp, RoundedCornerShape(18.dp)),
                            )
                        }
                    }
                }

                Spacer(Modifier.height(22.dp))

                // Track Title + Artists + Heart
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 24.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = track.title,
                            color = Color.White,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.Bold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Spacer(Modifier.height(3.dp))
                        Text(
                            text = track.artists.ifBlank { track.subtitle },
                            color = Color.White.copy(alpha = 0.72f),
                            fontSize = 14.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Spacer(Modifier.width(8.dp))
                    IconButton(
                        onClick = { controller.toggleLike() },
                        modifier = Modifier.size(38.dp),
                    ) {
                        Icon(
                            imageVector = if (liked == true) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                            contentDescription = null,
                            tint = if (liked == true) palette.accent else Color.White.copy(alpha = 0.85f),
                            modifier = Modifier.size(24.dp),
                        )
                    }
                }

                if (errorMsg != null) {
                    Text(
                        text = errorMsg ?: "",
                        color = palette.accent,
                        fontSize = 12.sp,
                        maxLines = 2,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.padding(horizontal = 24.dp, vertical = 4.dp),
                    )
                }

                Spacer(Modifier.height(10.dp))

                // Slim Apple Music Scrubber
                Column(modifier = Modifier.padding(horizontal = 24.dp)) {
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
                        Text(
                            text = formatDuration(displayPos),
                            color = Color.White.copy(alpha = 0.62f),
                            fontSize = 11.sp,
                        )
                        Text(
                            text = formatDuration(durationSecs),
                            color = Color.White.copy(alpha = 0.62f),
                            fontSize = 11.sp,
                        )
                    }
                }

                Spacer(Modifier.height(14.dp))

                // 5 Transport Controls matching iOS screenshot (Shuffle / Rewind / White Circle Play / Forward / Repeat)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 24.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        modifier = Modifier
                            .size(42.dp)
                            .clip(CircleShape)
                            .clickable { controller.toggleShuffle() },
                        verticalArrangement = Arrangement.Center,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Shuffle,
                            contentDescription = null,
                            tint = if (shuffle) palette.accent else Color.White.copy(alpha = 0.65f),
                            modifier = Modifier.size(21.dp),
                        )
                        Spacer(Modifier.height(3.dp))
                        Box(
                            modifier = Modifier
                                .size(4.dp)
                                .clip(CircleShape)
                                .background(if (shuffle) palette.accent else Color.Transparent),
                        )
                    }

                    IconButton(onClick = { controller.previous() }) {
                        Icon(
                            imageVector = Icons.Rounded.FastRewind,
                            contentDescription = null,
                            tint = Color.White,
                            modifier = Modifier.size(34.dp),
                        )
                    }

                    Box(
                        modifier = Modifier
                            .size(64.dp)
                            .clip(CircleShape)
                            .background(Color.White)
                            .clickable { controller.togglePlayPause() },
                        contentAlignment = Alignment.Center,
                    ) {
                        if (isLoading) {
                            CircularProgressIndicator(
                                color = Color.Black,
                                strokeWidth = 2.5.dp,
                                modifier = Modifier.size(26.dp),
                            )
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
                        Icon(
                            imageVector = Icons.Rounded.FastForward,
                            contentDescription = null,
                            tint = Color.White,
                            modifier = Modifier.size(34.dp),
                        )
                    }

                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        modifier = Modifier
                            .size(42.dp)
                            .clip(CircleShape)
                            .clickable { controller.cycleRepeatMode() },
                        verticalArrangement = Arrangement.Center,
                    ) {
                        Icon(
                            imageVector = if (repeat == RepeatOption.ONE) Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                            contentDescription = null,
                            tint = if (repeat != RepeatOption.OFF) palette.accent else Color.White.copy(alpha = 0.65f),
                            modifier = Modifier.size(21.dp),
                        )
                        Spacer(Modifier.height(3.dp))
                        Box(
                            modifier = Modifier
                                .size(4.dp)
                                .clip(CircleShape)
                                .background(if (repeat != RepeatOption.OFF) palette.accent else Color.Transparent),
                        )
                    }
                }

                Spacer(Modifier.height(22.dp))

                // Inline Lyrics Card directly below transport controls (matching iOS screenshot!)
                InlineLyricsCard(
                    controller = controller,
                    lang = lang,
                    onOpenLyricsLook = { showLyricsLookSheet = true },
                    onOpenFullscreenLyrics = { showFullscreenLyrics = true },
                )

                Spacer(Modifier.height(16.dp))

                // Inline Artist Info & Related Tracks below Lyrics
                InlineArtistAndRelatedCard(
                    controller = controller,
                    lang = lang,
                )
            }
        }

        AnimatedVisibility(
            visible = showFullscreenLyrics,
            enter = fadeIn(tween(220)) + slideInVertically(tween(260)) { it / 6 },
            exit = fadeOut(tween(180)) + slideOutVertically(tween(220)) { it / 6 },
        ) {
            FullscreenLyricsOverlay(
                track = track,
                topAmbient = topAmbient,
                midAmbient = midAmbient,
                controller = controller,
                lang = lang,
                onOpenLyricsLook = { showLyricsLookSheet = true },
                onDismiss = { showFullscreenLyrics = false },
            )
        }
    }

    if (showQueueSheet) {
        QueueBottomSheet(controller = controller, lang = lang, onDismiss = { showQueueSheet = false })
    }
    if (showActionsSheet) {
        NowPlayingActionsSheet(
            item = track,
            controller = controller,
            lang = lang,
            onDismiss = { showActionsSheet = false },
            onOpenPlaylist = {
                showActionsSheet = false
                onAddToPlaylist(track)
            },
            onOpenEffects = {
                showActionsSheet = false
                onOpenEffects()
            },
        )
    }
    if (showLyricsLookSheet) {
        LyricsLookSheet(
            controller = controller,
            lang = lang,
            onDismiss = { showLyricsLookSheet = false },
        )
    }
}

@Composable
private fun AudioVideoCapsuleToggle(
    videoMode: Boolean,
    audioLabel: String,
    videoLabel: String,
    onSelectVideo: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier
            .clip(CircleShape)
            .background(Color.White.copy(alpha = 0.13f))
            .padding(3.dp),
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .clip(CircleShape)
                .background(if (!videoMode) Color.White else Color.Transparent)
                .clickable { onSelectVideo(false) }
                .padding(horizontal = 14.dp, vertical = 6.dp),
        ) {
            Text(
                text = audioLabel,
                color = if (!videoMode) Color.Black else Color.White,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
            )
        }
        Box(
            modifier = Modifier
                .clip(CircleShape)
                .background(if (videoMode) Color.White else Color.Transparent)
                .clickable { onSelectVideo(true) }
                .padding(horizontal = 14.dp, vertical = 6.dp),
        ) {
            Text(
                text = videoLabel,
                color = if (videoMode) Color.Black else Color.White,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
            )
        }
    }
}

@Composable
private fun InlineLyricsCard(
    controller: PlayerController,
    lang: AppLanguage,
    onOpenLyricsLook: () -> Unit,
    onOpenFullscreenLyrics: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val lyrics by controller.lyrics.collectAsState()
    val extras by controller.lyricsExtras.collectAsState()
    val offsetMs by controller.lyricsOffsetMs.collectAsState()
    val showTrans by controller.showTranslation.collectAsState()
    val showRoman by controller.showRomanization.collectAsState()
    val translating by controller.translatingLyrics.collectAsState()
    val posSecs by controller.positionSecs.collectAsState()
    val fontScale by controller.lyricsFontScale.collectAsState()
    val centered by controller.lyricsCentered.collectAsState()

    val activeFontSp = when (fontScale) {
        0 -> 17.sp
        2 -> 23.sp
        else -> 20.sp
    }
    val inactiveFontSp = when (fontScale) {
        0 -> 14.sp
        2 -> 18.sp
        else -> 16.sp
    }
    val textAlign = if (centered) TextAlign.Center else TextAlign.Start

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp)
            .clip(RoundedCornerShape(20.dp))
            .background(Color.White.copy(alpha = 0.08f))
            .border(0.8.dp, Color.White.copy(alpha = 0.10f), RoundedCornerShape(20.dp))
            .padding(16.dp),
    ) {
        // Card header: Quote icon + "Lời bài hát" | "Dịch lời" "Phiên âm" "AA"
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = Icons.Rounded.FormatQuote,
                contentDescription = null,
                tint = Color.White,
                modifier = Modifier.size(20.dp),
            )
            Spacer(Modifier.width(6.dp))
            Text(
                text = L10n.t("lyrics", lang),
                color = Color.White,
                fontSize = 16.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                modifier = Modifier.weight(1f),
            )
            if (lyrics != null) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    LyricsHeaderChip(
                        label = L10n.t("translate", lang),
                        active = showTrans,
                        onClick = { controller.toggleTranslation() },
                    )
                    LyricsHeaderChip(
                        label = L10n.t("romanize", lang),
                        active = showRoman,
                        onClick = { controller.toggleRomanization() },
                    )
                    LyricsHeaderChip(
                        label = "AA",
                        active = false,
                        onClick = onOpenLyricsLook,
                    )
                    Box(
                        modifier = Modifier
                            .clip(CircleShape)
                            .background(Color.White.copy(alpha = 0.14f))
                            .clickable(onClick = onOpenFullscreenLyrics)
                            .padding(horizontal = 8.dp, vertical = 5.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.OpenInFull,
                            contentDescription = L10n.t("fullscreen_lyrics", lang),
                            tint = Color.White,
                            modifier = Modifier.size(14.dp),
                        )
                    }
                }
            }
        }

        val data = lyrics
        if (data == null || (!data.isSynced && data.plain.isBlank())) {
            Spacer(Modifier.height(12.dp))
            Text(
                text = L10n.t("no_lyrics", lang),
                color = Color.White.copy(alpha = 0.55f),
                fontSize = 14.sp,
            )
            return@Column
        }

        if (translating) {
            Spacer(Modifier.height(8.dp))
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center) {
                CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp, color = Color.White)
            }
        }

        if (data.isSynced) {
            Spacer(Modifier.height(10.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Box(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(Color.White.copy(alpha = 0.15f))
                        .padding(horizontal = 9.dp, vertical = 3.dp),
                ) {
                    Text(
                        text = L10n.t("synced_badge", lang),
                        color = Color.White,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                    )
                }
                Row(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(Color.White.copy(alpha = 0.12f))
                        .padding(horizontal = 8.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "-0.2s",
                        color = Color.White.copy(alpha = 0.85f),
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        modifier = Modifier.clickable { controller.adjustLyricsOffset(-200) },
                    )
                    Text(
                        text = if (offsetMs == 0) "0.0s" else "%+.1fs".format(offsetMs / 1000.0),
                        color = Color.White,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        modifier = Modifier.clickable { controller.resetLyricsOffset() },
                    )
                    Text(
                        text = "+0.2s",
                        color = Color.White.copy(alpha = 0.85f),
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        modifier = Modifier.clickable { controller.adjustLyricsOffset(200) },
                    )
                }
            }

            Spacer(Modifier.height(10.dp))

            val activeIdx = remember(data, posSecs, offsetMs) { data.activeIndex(posSecs, offsetMs) }
            val listState = rememberLazyListState()
            LaunchedEffect(activeIdx) {
                if (activeIdx != null && activeIdx >= 0) {
                    listState.animateScrollToItem((activeIdx - 1).coerceAtLeast(0))
                }
            }

            LazyColumn(
                state = listState,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(300.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
                contentPadding = PaddingValues(vertical = 4.dp),
            ) {
                itemsIndexed(data.lines) { idx, line ->
                    val isCur = idx == activeIdx
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(8.dp))
                            .clickable { controller.seekTo(line.timeSecs) }
                            .padding(vertical = 2.dp),
                        horizontalAlignment = if (centered) Alignment.CenterHorizontally else Alignment.Start,
                    ) {
                        Text(
                            text = line.text,
                            color = if (isCur) Color.White else Color.White.copy(alpha = 0.45f),
                            fontSize = if (isCur) activeFontSp else inactiveFontSp,
                            fontWeight = if (isCur) FontWeight.Bold else FontWeight.SemiBold,
                            style = if (isCur && palette.lyricGlow) {
                                TextStyle(
                                    shadow = Shadow(
                                        color = palette.accent.copy(alpha = 0.85f),
                                        offset = Offset.Zero,
                                        blurRadius = 18f,
                                    ),
                                )
                            } else {
                                TextStyle.Default
                            },
                            textAlign = textAlign,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        if (showRoman) {
                            extras?.roman?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { rom ->
                                Spacer(Modifier.height(3.dp))
                                Text(
                                    text = rom,
                                    color = Color.White.copy(alpha = if (isCur) 0.85f else 0.45f),
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    modifier = Modifier
                                        .clip(CircleShape)
                                        .background(Color.White.copy(alpha = if (isCur) 0.14f else 0.08f))
                                        .padding(horizontal = 8.dp, vertical = 2.dp),
                                )
                            }
                        }
                        if (showTrans) {
                            extras?.trans?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { tr ->
                                Spacer(Modifier.height(2.dp))
                                Text(
                                    text = tr,
                                    color = Color.White.copy(alpha = if (isCur) 0.84f else 0.42f),
                                    fontSize = 14.sp,
                                    textAlign = textAlign,
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            }
                        }
                    }
                }
            }
        } else {
            Spacer(Modifier.height(12.dp))
            val plainLines = remember(data.plain) { data.plain.lines() }
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                plainLines.forEachIndexed { idx, line ->
                    Column(modifier = Modifier.fillMaxWidth()) {
                        Text(
                            text = line,
                            color = Color.White.copy(alpha = 0.88f),
                            fontSize = inactiveFontSp,
                            textAlign = textAlign,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        if (showRoman) {
                            extras?.roman?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { rom ->
                                Text(text = rom, color = Color.White.copy(alpha = 0.65f), fontSize = 12.sp)
                            }
                        }
                        if (showTrans) {
                            extras?.trans?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { tr ->
                                Text(text = tr, color = palette.accent, fontSize = 13.sp)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun FullscreenLyricsOverlay(
    track: MusicItem,
    topAmbient: Color,
    midAmbient: Color,
    controller: PlayerController,
    lang: AppLanguage,
    onOpenLyricsLook: () -> Unit,
    onDismiss: () -> Unit,
) {
    BackHandler(onBack = onDismiss)

    val palette = LocalCobhamPalette.current
    val haptic = LocalHapticFeedback.current
    val lyrics by controller.lyrics.collectAsState()
    val extras by controller.lyricsExtras.collectAsState()
    val offsetMs by controller.lyricsOffsetMs.collectAsState()
    val showTrans by controller.showTranslation.collectAsState()
    val showRoman by controller.showRomanization.collectAsState()
    val translating by controller.translatingLyrics.collectAsState()
    val posSecs by controller.positionSecs.collectAsState()
    val durSecs by controller.durationSecs.collectAsState()
    val isPlaying by controller.isPlaying.collectAsState()
    val isLoading by controller.isLoading.collectAsState()
    val liked by controller.liked.collectAsState()
    val fontScale by controller.lyricsFontScale.collectAsState()
    val centered by controller.lyricsCentered.collectAsState()

    var draggingSlider by remember { mutableStateOf(false) }
    var sliderVal by remember { mutableFloatStateOf(0f) }
    val displayPos = if (draggingSlider) sliderVal.toDouble() else posSecs
    val safeDur = durSecs.coerceAtLeast(1.0)

    val activeFontSp = when (fontScale) {
        0 -> 24.sp
        2 -> 31.sp
        else -> 27.sp
    }
    val inactiveFontSp = when (fontScale) {
        0 -> 19.sp
        2 -> 24.sp
        else -> 21.sp
    }
    val textAlign = if (centered) TextAlign.Center else TextAlign.Start

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xFF0E0E11))
            .background(
                Brush.verticalGradient(
                    colorStops = arrayOf(
                        0.0f to topAmbient,
                        0.55f to midAmbient,
                        1.0f to Color(0xFF0E0E11),
                    ),
                ),
            )
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = {},
            ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .captionBarPadding()
                .navigationBarsPadding(),
        ) {
            // Compact Spotify-style header: mini artwork + title/artist + collapse button
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                CoverArtwork(
                    url = track.thumbnail,
                    size = 40.dp,
                    cornerRadius = 8.dp,
                    imagePx = 160,
                )
                Spacer(Modifier.width(12.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = track.title,
                        color = Color.White,
                        fontSize = 15.sp,
                        fontWeight = FontWeight.Bold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = track.artists.ifBlank { track.subtitle },
                        color = Color.White.copy(alpha = 0.72f),
                        fontSize = 12.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Spacer(Modifier.width(8.dp))
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(CircleShape)
                        .background(Color.White.copy(alpha = 0.16f))
                        .clickable(onClick = onDismiss),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.CloseFullscreen,
                        contentDescription = null,
                        tint = Color.White,
                        modifier = Modifier.size(18.dp),
                    )
                }
            }

            // Quick controls strip (Translate, Romanize, AA, Sync offset)
            val data = lyrics
            if (data != null) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState())
                        .padding(horizontal = 20.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    LyricsHeaderChip(
                        label = L10n.t("translate", lang),
                        active = showTrans,
                        onClick = { controller.toggleTranslation() },
                    )
                    LyricsHeaderChip(
                        label = L10n.t("romanize", lang),
                        active = showRoman,
                        onClick = { controller.toggleRomanization() },
                    )
                    LyricsHeaderChip(
                        label = "AA",
                        active = false,
                        onClick = onOpenLyricsLook,
                    )
                    if (data.isSynced) {
                        Row(
                            modifier = Modifier
                                .clip(CircleShape)
                                .background(Color.White.copy(alpha = 0.14f))
                                .padding(horizontal = 10.dp, vertical = 5.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = "-0.2s",
                                color = Color.White.copy(alpha = 0.88f),
                                fontSize = 11.sp,
                                fontWeight = FontWeight.SemiBold,
                                modifier = Modifier.clickable { controller.adjustLyricsOffset(-200) },
                            )
                            Text(
                                text = if (offsetMs == 0) "0.0s" else "%+.1fs".format(offsetMs / 1000.0),
                                color = Color.White,
                                fontSize = 11.sp,
                                fontWeight = FontWeight.SemiBold,
                                modifier = Modifier.clickable { controller.resetLyricsOffset() },
                            )
                            Text(
                                text = "+0.2s",
                                color = Color.White.copy(alpha = 0.88f),
                                fontSize = 11.sp,
                                fontWeight = FontWeight.SemiBold,
                                modifier = Modifier.clickable { controller.adjustLyricsOffset(200) },
                            )
                        }
                    }
                }
            }

            if (translating) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 4.dp),
                    horizontalArrangement = Arrangement.Center,
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp, color = Color.White)
                }
            }

            // Fullscreen Lyrics Stage
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
            ) {
                if (data == null || (!data.isSynced && data.plain.isBlank())) {
                    Column(
                        modifier = Modifier.align(Alignment.Center),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.FormatQuote,
                            contentDescription = null,
                            tint = Color.White.copy(alpha = 0.42f),
                            modifier = Modifier.size(40.dp),
                        )
                        Spacer(Modifier.height(8.dp))
                        Text(
                            text = L10n.t("no_lyrics", lang),
                            color = Color.White.copy(alpha = 0.68f),
                            fontSize = 16.sp,
                            fontWeight = FontWeight.Medium,
                        )
                    }
                } else if (data.isSynced) {
                    val activeIdx = remember(data, posSecs, offsetMs) { data.activeIndex(posSecs, offsetMs) }
                    val listState = rememberLazyListState()
                    LaunchedEffect(activeIdx) {
                        if (activeIdx != null && activeIdx >= 0) {
                            listState.animateScrollToItem((activeIdx - 2).coerceAtLeast(0))
                        }
                    }

                    LazyColumn(
                        state = listState,
                        modifier = Modifier.fillMaxSize(),
                        contentPadding = PaddingValues(horizontal = 24.dp, vertical = 72.dp),
                        verticalArrangement = Arrangement.spacedBy(22.dp),
                    ) {
                        itemsIndexed(data.lines) { idx, line ->
                            val isCur = idx == activeIdx
                            val isPast = activeIdx != null && idx < activeIdx
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(10.dp))
                                    .clickable {
                                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                        controller.seekTo(line.timeSecs)
                                    }
                                    .padding(vertical = 2.dp),
                                horizontalAlignment = if (centered) Alignment.CenterHorizontally else Alignment.Start,
                            ) {
                                Text(
                                    text = line.text,
                                    color = Color.White.copy(
                                        alpha = when {
                                            isCur -> 1f
                                            isPast -> 0.38f
                                            else -> 0.62f
                                        },
                                    ),
                                    fontSize = if (isCur) activeFontSp else inactiveFontSp,
                                    lineHeight = if (isCur) (activeFontSp.value * 1.24f).sp else (inactiveFontSp.value * 1.24f).sp,
                                    fontWeight = if (isCur) FontWeight.ExtraBold else FontWeight.Bold,
                                    style = if (isCur && palette.lyricGlow) {
                                        TextStyle(
                                            shadow = Shadow(
                                                color = palette.accent.copy(alpha = 0.85f),
                                                offset = Offset.Zero,
                                                blurRadius = 22f,
                                            ),
                                        )
                                    } else {
                                        TextStyle.Default
                                    },
                                    textAlign = textAlign,
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                if (showRoman) {
                                    extras?.roman?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { rom ->
                                        Spacer(Modifier.height(5.dp))
                                        Text(
                                            text = rom,
                                            color = Color.White.copy(alpha = if (isCur) 0.88f else 0.48f),
                                            fontSize = 13.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            modifier = Modifier
                                                .clip(CircleShape)
                                                .background(Color.White.copy(alpha = if (isCur) 0.16f else 0.08f))
                                                .padding(horizontal = 10.dp, vertical = 3.dp),
                                        )
                                    }
                                }
                                if (showTrans) {
                                    extras?.trans?.getOrNull(idx)?.takeIf { it.isNotBlank() }?.let { tr ->
                                        Spacer(Modifier.height(4.dp))
                                        Text(
                                            text = tr,
                                            color = Color.White.copy(alpha = if (isCur) 0.86f else 0.45f),
                                            fontSize = 15.sp,
                                            textAlign = textAlign,
                                            modifier = Modifier.fillMaxWidth(),
                                        )
                                    }
                                }
                            }
                        }
                    }
                } else {
                    val plainLines = remember(data.plain) { data.plain.lines() }
                    LazyColumn(
                        modifier = Modifier.fillMaxSize(),
                        contentPadding = PaddingValues(horizontal = 24.dp, vertical = 40.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        itemsIndexed(plainLines) { idx, line ->
                            Column(modifier = Modifier.fillMaxWidth()) {
                                Text(
                                    text = line,
                                    color = Color.White.copy(alpha = 0.92f),
                                    fontSize = inactiveFontSp,
                                    fontWeight = FontWeight.Bold,
                                    textAlign = textAlign,
                                    modifier = Modifier.fillMaxWidth(),
                                )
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

                // Soft top & bottom gradient edge fades
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(32.dp)
                        .align(Alignment.TopCenter)
                        .background(
                            Brush.verticalGradient(listOf(topAmbient.copy(alpha = 0.85f), Color.Transparent)),
                        ),
                )
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(36.dp)
                        .align(Alignment.BottomCenter)
                        .background(
                            Brush.verticalGradient(listOf(Color.Transparent, Color(0xFF0E0E11).copy(alpha = 0.90f))),
                        ),
                )
            }

            // Pinned minimal bottom transport dock (Spotify-style)
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 24.dp, vertical = 12.dp),
            ) {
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
                    Text(text = formatDuration(displayPos), color = Color.White.copy(alpha = 0.65f), fontSize = 11.sp)
                    Text(text = formatDuration(durSecs), color = Color.White.copy(alpha = 0.65f), fontSize = 11.sp)
                }

                Spacer(Modifier.height(8.dp))

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    IconButton(onClick = { controller.toggleLike() }) {
                        Icon(
                            imageVector = if (liked == true) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                            contentDescription = null,
                            tint = if (liked == true) palette.accent else Color.White.copy(alpha = 0.75f),
                            modifier = Modifier.size(22.dp),
                        )
                    }

                    IconButton(onClick = { controller.previous() }) {
                        Icon(
                            imageVector = Icons.Rounded.FastRewind,
                            contentDescription = null,
                            tint = Color.White,
                            modifier = Modifier.size(30.dp),
                        )
                    }

                    Box(
                        modifier = Modifier
                            .size(56.dp)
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
                                modifier = Modifier.size(30.dp),
                            )
                        }
                    }

                    IconButton(onClick = { controller.next() }) {
                        Icon(
                            imageVector = Icons.Rounded.FastForward,
                            contentDescription = null,
                            tint = Color.White,
                            modifier = Modifier.size(30.dp),
                        )
                    }

                    IconButton(onClick = onDismiss) {
                        Icon(
                            imageVector = Icons.Rounded.KeyboardArrowDown,
                            contentDescription = null,
                            tint = Color.White.copy(alpha = 0.8f),
                            modifier = Modifier.size(26.dp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun LyricsHeaderChip(
    label: String,
    active: Boolean,
    onClick: () -> Unit,
) {
    Box(
        modifier = Modifier
            .clip(CircleShape)
            .background(if (active) Color.White else Color.White.copy(alpha = 0.14f))
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 5.dp),
    ) {
        Text(
            text = label,
            color = if (active) Color.Black else Color.White,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
        )
    }
}

@Composable
private fun InlineArtistAndRelatedCard(
    controller: PlayerController,
    lang: AppLanguage,
) {
    val artist by controller.artistInfo.collectAsState()
    val relatedShelves by controller.relatedShelves.collectAsState()

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        artist?.let { art ->
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(20.dp))
                    .background(Color.White.copy(alpha = 0.08f))
                    .border(0.8.dp, Color.White.copy(alpha = 0.10f), RoundedCornerShape(20.dp))
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Rounded.Person, null, tint = Color.White, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text(L10n.t("about_artist", lang), color = Color.White, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                }
                Row(verticalAlignment = Alignment.CenterVertically) {
                    CoverArtwork(url = art.banner, size = 56.dp, cornerRadius = 28.dp, imagePx = 180)
                    Spacer(Modifier.width(12.dp))
                    Column {
                        Text(art.name, color = Color.White, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                        val stats = listOf(art.monthlyAudience, art.subscribers).filter { it.isNotBlank() }.joinToString(" · ")
                        if (stats.isNotBlank()) {
                            Text(stats, color = Color.White.copy(alpha = 0.72f), fontSize = 12.sp)
                        }
                    }
                }
                if (art.description.isNotBlank()) {
                    Text(
                        text = art.description,
                        color = Color.White.copy(alpha = 0.84f),
                        fontSize = 13.sp,
                        maxLines = 6,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }

        relatedShelves.filter { it.items.any { it.playable } }.forEach { shelf ->
            val playable = shelf.items.filter { it.playable }.take(8)
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(20.dp))
                    .background(Color.White.copy(alpha = 0.06f))
                    .border(0.8.dp, Color.White.copy(alpha = 0.09f), RoundedCornerShape(20.dp))
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text(
                    text = shelf.title.ifBlank { L10n.t("related_title", lang) },
                    color = Color.White,
                    fontSize = 16.sp,
                    fontWeight = FontWeight.Bold,
                )
                playable.forEachIndexed { idx, rel ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(8.dp))
                            .clickable { controller.playList(playable, idx, shelf.title.ifBlank { rel.title }) }
                            .padding(vertical = 3.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CoverArtwork(url = rel.thumbnail, size = 42.dp, cornerRadius = 6.dp, imagePx = 140)
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = rel.title,
                                color = Color.White,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.SemiBold,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = rel.artists,
                                color = Color.White.copy(alpha = 0.68f),
                                fontSize = 12.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }
        }
    }
}

/**
 * Unified Actions Bottom Sheet mirroring iOS `NowPlayingActionsSheet` (opened via top-right `•••` button).
 */
@kotlin.OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun NowPlayingActionsSheet(
    item: MusicItem,
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
    onOpenPlaylist: () -> Unit,
    onOpenEffects: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val downloads by controller.downloads.collectAsState()
    val activeDownloads by controller.activeDownloads.collectAsState()
    val eq by controller.eqConfig.collectAsState()
    val space by controller.spaceConfig.collectAsState()
    val pitch by controller.pitchSemitones.collectAsState()
    val speed by controller.playbackSpeed.collectAsState()
    val sleepState by controller.sleepTimer.collectAsState()

    val isDownloaded = remember(downloads, item.videoId) { downloads.any { it.videoId == item.videoId } }
    val isDownloading = activeDownloads.containsKey(item.videoId)

    val eqValue = when {
        space.isActive -> L10n.spaceName(space.spaceId, lang)
        pitch != 0 -> "%+d st".format(pitch)
        eq.enabled -> "EQ"
        else -> null
    }

    val sleepValue = when (val st = sleepState) {
        is SleepTimerState.Off -> L10n.t("sleep_off", lang)
        is SleepTimerState.EndOfTrack -> L10n.t("sleep_end_of_track", lang)
        is SleepTimerState.Countdown -> "${(st.remainingSecs / 60).coerceAtLeast(1)}m"
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = palette.bg,
        contentColor = palette.textPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp)
                .padding(bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            // Header
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(L10n.t("actions", lang), color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                TextButton(onClick = onDismiss) {
                    Text(L10n.t("done", lang), color = palette.accent, fontWeight = FontWeight.SemiBold)
                }
            }

            // Track summary
            IosGroupedCard {
                Row(
                    modifier = Modifier.padding(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CoverArtwork(url = item.thumbnail, size = 46.dp, cornerRadius = 8.dp, imagePx = 160)
                    Spacer(Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        Text(item.title, color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(item.artists, color = palette.textSecondary, fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                }
            }

            // Playlist, Download, Equalizer & Audio Effects
            IosGroupedCard {
                IosNavRow(
                    icon = Icons.Rounded.PlaylistAdd,
                    title = L10n.t("add_to_playlist", lang),
                    value = if (!controller.isSignedIn) L10n.t("not_signed_in", lang) else null,
                    valueColor = palette.accent,
                    onClick = {
                        if (controller.isSignedIn) onOpenPlaylist()
                        else controller.showToast(L10n.t("not_signed_in", lang))
                    },
                )
                IosRowDivider()
                IosNavRow(
                    icon = if (isDownloaded) Icons.Rounded.CheckCircle else Icons.Rounded.DownloadForOffline,
                    title = when {
                        isDownloading -> L10n.t("downloading", lang)
                        isDownloaded -> L10n.t("remove_download", lang)
                        else -> L10n.t("download", lang)
                    },
                    iconTint = if (isDownloaded) Color(0xFF29CC85) else palette.accent,
                    showChevron = false,
                    onClick = {
                        if (!isDownloading) controller.toggleDownload(item)
                    },
                )
                IosRowDivider()
                IosNavRow(
                    icon = Icons.Rounded.Tune,
                    title = L10n.t("audio_effects", lang),
                    value = eqValue,
                    valueColor = palette.accent,
                    onClick = onOpenEffects,
                )
            }

            // Sleep Mode & Playback Speed chips (matching iOS NowPlayingActionsSheet!)
            IosGroupedCard {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.Bedtime, null, tint = palette.accent, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(8.dp))
                        Text(L10n.t("sleep_timer", lang), color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Medium, modifier = Modifier.weight(1f))
                        Text(
                            text = sleepValue,
                            color = if (sleepState !is SleepTimerState.Off) palette.accent else palette.textSecondary,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                    IosHorizontalPillRow(horizontalPaddingDp = 0) {
                        ActionCapsuleChip(L10n.t("sleep_off", lang), sleepState is SleepTimerState.Off) {
                            controller.cancelSleepTimer()
                        }
                        listOf(15, 30, 45, 60).forEach { mins ->
                            val curMins = (sleepState as? SleepTimerState.Countdown)?.let { (it.remainingSecs + 30) / 60 }
                            ActionCapsuleChip("${mins}m", curMins == mins) {
                                controller.setSleepTimerMinutes(mins)
                            }
                        }
                        ActionCapsuleChip(L10n.t("sleep_end_of_track", lang), sleepState is SleepTimerState.EndOfTrack) {
                            controller.setSleepTimerEndOfTrack()
                        }
                    }
                }
                IosRowDivider(insetStart = false)
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.Speed, null, tint = palette.accent, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(8.dp))
                        Text(L10n.t("speed", lang), color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Medium, modifier = Modifier.weight(1f))
                        Text(
                            text = "%.2gx".format(speed),
                            color = if (abs(speed - 1.0f) > 0.01f) palette.accent else palette.textSecondary,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(0.75f, 1.0f, 1.25f, 1.5f, 2.0f).forEach { sp ->
                            val active = abs(speed - sp) < 0.01f
                            val label = if (sp == 1.0f) "1×" else if (sp == 2.0f) "2×" else "${sp}×"
                            Box(
                                modifier = Modifier
                                    .weight(1f)
                                    .clip(CircleShape)
                                    .background(if (active) Color.White else Color.White.copy(alpha = 0.12f))
                                    .clickable { controller.setPlaybackSpeed(sp) }
                                    .padding(vertical = 6.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = label,
                                    color = if (active) Color.Black else Color.White,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ActionCapsuleChip(label: String, active: Boolean, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .clip(CircleShape)
            .background(if (active) Color.White else Color.White.copy(alpha = 0.12f))
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 6.dp),
    ) {
        Text(
            text = label,
            color = if (active) Color.Black else Color.White,
            fontSize = 12.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
        )
    }
}

@kotlin.OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun LyricsLookSheet(
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val fontScale by controller.lyricsFontScale.collectAsState()
    val centered by controller.lyricsCentered.collectAsState()

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = palette.bg,
        contentColor = palette.textPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp)
                .padding(bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Text(L10n.t("lyrics_look", lang), color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
            IosGroupedCard {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(L10n.t("lyrics_size", lang), color = palette.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Medium)
                    IosSegmentedControl(
                        options = listOf("S", "M", "L"),
                        selectedIndex = fontScale,
                        onSelect = { controller.setLyricsFontScale(it) },
                    )
                }
                IosRowDivider(insetStart = false)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(L10n.t("lyrics_center", lang), color = palette.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.Medium)
                    Switch(
                        checked = centered,
                        onCheckedChange = { controller.setLyricsCentered(it) },
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = Color.White,
                            checkedTrackColor = palette.accent,
                            uncheckedTrackColor = Color.White.copy(alpha = 0.16f),
                            uncheckedBorderColor = Color.Transparent,
                        ),
                    )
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
        containerColor = palette.bg,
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
                                .background(if (idx == currentIdx) Color.White.copy(alpha = 0.08f) else Color.Transparent)
                                .clickable { controller.jumpToQueueIndex(idx) }
                                .padding(horizontal = 16.dp, vertical = 9.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            CoverArtwork(url = item.thumbnail, size = 44.dp, cornerRadius = 6.dp, imagePx = 128)
                            Spacer(Modifier.width(12.dp))
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    item.title,
                                    color = if (idx == currentIdx) palette.accent else palette.textPrimary,
                                    fontSize = 14.sp,
                                    fontWeight = FontWeight.SemiBold,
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
                            if (idx == currentIdx) {
                                Icon(Icons.Rounded.GraphicEq, null, tint = palette.accent, modifier = Modifier.size(18.dp))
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
