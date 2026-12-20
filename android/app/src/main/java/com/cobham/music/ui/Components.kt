package com.cobham.music.ui

import android.annotation.SuppressLint
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.DownloadDone
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.MoreHoriz
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import coil.compose.AsyncImage
import coil.request.ImageRequest
import coil.size.Size as CoilSize
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.CoreBridge
import com.cobham.music.core.ImageUrl
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.player.PlayerController
import kotlinx.coroutines.launch

@Composable
fun CoverArtwork(
    url: String,
    size: Dp,
    cornerRadius: Dp = 10.dp,
    imagePx: Int = 0,
    modifier: Modifier = Modifier,
) {
    val palette = LocalCobhamPalette.current
    val context = LocalContext.current
    val targetPx = remember(size, imagePx) {
        maxOf(imagePx, ImageUrl.bucketedPx(size.value))
    }
    val resolved = remember(url, targetPx) { ImageUrl.sized(url, targetPx) }
    val request = remember(resolved, url, context) {
        ImageRequest.Builder(context)
            .data(resolved)
            .size(CoilSize.ORIGINAL)
            .crossfade(180)
            .build()
    }
    Box(
        modifier = modifier
            .size(size)
            .clip(RoundedCornerShape(cornerRadius))
            .background(palette.surface),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = Icons.Rounded.MusicNote,
            contentDescription = null,
            tint = palette.textMuted,
            modifier = Modifier.size(size * 0.34f),
        )
        if (resolved.isNotBlank()) {
            AsyncImage(
                model = request,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                filterQuality = FilterQuality.High,
                modifier = Modifier.fillMaxSize(),
            )
        }
    }
}

@Composable
fun TrackRow(
    item: MusicItem,
    controller: PlayerController,
    lang: AppLanguage,
    isActive: Boolean = false,
    compact: Boolean = false,
    onClick: () -> Unit,
    onAddToPlaylist: ((MusicItem) -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    val palette = LocalCobhamPalette.current
    val downloads by controller.downloads.collectAsState()
    val downloaded = remember(downloads, item.videoId) { downloads.any { it.videoId == item.videoId } }
    var menuExpanded by remember { mutableStateOf(false) }

    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(10.dp))
            .background(if (isActive) palette.accentSoft else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(
                horizontal = if (compact) 6.dp else 16.dp,
                vertical = if (compact) 5.dp else 7.dp,
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box {
            CoverArtwork(
                url = item.thumbnail,
                size = if (compact) 46.dp else 48.dp,
                cornerRadius = 8.dp,
                imagePx = 226,
            )
            if (isActive) {
                Box(
                    modifier = Modifier
                        .size(if (compact) 46.dp else 48.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .background(Color.Black.copy(alpha = 0.52f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.GraphicEq,
                        contentDescription = null,
                        tint = palette.accent,
                        modifier = Modifier.size(20.dp),
                    )
                }
            }
        }
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = item.title,
                color = if (isActive) palette.accent else palette.textPrimary,
                fontSize = 14.sp,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(Modifier.height(2.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (downloaded) {
                    Icon(
                        imageVector = Icons.Rounded.DownloadDone,
                        contentDescription = null,
                        tint = palette.accent,
                        modifier = Modifier.size(13.dp),
                    )
                    Spacer(Modifier.width(4.dp))
                }
                Text(
                    text = item.displaySubtitle.ifBlank { item.kind },
                    color = palette.textSecondary,
                    fontSize = 12.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        if (!compact && item.duration.isNotBlank()) {
            Spacer(Modifier.width(8.dp))
            Text(
                text = item.duration,
                color = palette.textMuted,
                fontSize = 11.sp,
            )
        }
        if (item.playable) {
            Box {
                IconButton(
                    onClick = { menuExpanded = true },
                    modifier = Modifier.size(34.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.MoreHoriz,
                        contentDescription = null,
                        tint = palette.textMuted,
                        modifier = Modifier.size(19.dp),
                    )
                }
                DropdownMenu(
                    expanded = menuExpanded,
                    onDismissRequest = { menuExpanded = false },
                ) {
                    DropdownMenuItem(
                        text = { Text(L10n.t("play_next", lang)) },
                        leadingIcon = { Icon(Icons.Rounded.PlayArrow, null) },
                        onClick = {
                            menuExpanded = false
                            controller.playNext(item)
                        },
                    )
                    DropdownMenuItem(
                        text = { Text(L10n.t("add_to_queue", lang)) },
                        leadingIcon = { Icon(Icons.Rounded.QueueMusic, null) },
                        onClick = {
                            menuExpanded = false
                            controller.enqueue(item)
                        },
                    )
                    DropdownMenuItem(
                        text = { Text(L10n.t("start_radio", lang)) },
                        leadingIcon = { Icon(Icons.Rounded.Radio, null) },
                        onClick = {
                            menuExpanded = false
                            controller.startRadio(item)
                        },
                    )
                    if (!downloaded) {
                        DropdownMenuItem(
                            text = { Text(L10n.t("download", lang)) },
                            leadingIcon = { Icon(Icons.Rounded.Download, null) },
                            onClick = {
                                menuExpanded = false
                                controller.downloadTrack(item)
                            },
                        )
                    }
                    if (controller.isSignedIn && onAddToPlaylist != null) {
                        DropdownMenuItem(
                            text = { Text(L10n.t("add_to_playlist", lang)) },
                            leadingIcon = { Icon(Icons.Rounded.PlaylistAdd, null) },
                            onClick = {
                                menuExpanded = false
                                onAddToPlaylist(item)
                            },
                        )
                    }
                }
            }
        }
    }
}

/**
 * iOS-style docked Mini Player with razor-thin top progress line, live synced lyric subtitle,
 * and horizontal swipe gestures for previous/next track.
 */
@Composable
fun MiniPlayerBar(
    controller: PlayerController,
    onOpenNowPlaying: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalCobhamPalette.current
    val item by controller.currentItem.collectAsState()
    val isPlaying by controller.isPlaying.collectAsState()
    val isLoading by controller.isLoading.collectAsState()
    val pos by controller.positionSecs.collectAsState()
    val dur by controller.durationSecs.collectAsState()
    val lyrics by controller.lyrics.collectAsState()
    val offsetMs by controller.lyricsOffsetMs.collectAsState()
    val errMsg by controller.errorMessage.collectAsState()

    val track = item ?: return
    val progress = if (dur > 0.0) (pos / dur).toFloat().coerceIn(0f, 1f) else 0f

    val liveSubtitle = remember(errMsg, lyrics, pos, offsetMs, track) {
        when {
            !errMsg.isNullOrBlank() -> errMsg!!
            lyrics != null && lyrics!!.isSynced -> {
                val idx = lyrics!!.activeIndex(pos, offsetMs)
                val line = idx?.let { lyrics!!.lines.getOrNull(it)?.text }
                if (!line.isNullOrBlank()) line else track.artists.ifBlank { track.subtitle }
            }
            else -> track.artists.ifBlank { track.subtitle }
        }
    }

    val queue by controller.queue.collectAsState()
    val queueIdx by controller.currentIndex.collectAsState()
    val shuffle by controller.shuffleEnabled.collectAsState()
    val repeat by controller.repeatMode.collectAsState()
    val peekNext = remember(queue, queueIdx, shuffle, repeat, track.videoId) { controller.peekNextItem() }
    val peekPrev = remember(queue, queueIdx, shuffle, repeat, track.videoId) { controller.peekPreviousItem() }
    val density = LocalDensity.current
    val haptic = LocalHapticFeedback.current
    val swipeScope = rememberCoroutineScope()
    val maxPullPx = with(density) { 110.dp.toPx() }
    val exitPx = with(density) { 140.dp.toPx() }
    val enterPx = with(density) { 86.dp.toPx() }
    val dragX = remember { Animatable(0f) }
    var swipeAnimating by remember { mutableStateOf(false) }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 10.dp, vertical = 5.dp)
            .clip(RoundedCornerShape(13.dp))
            .background(palette.surface)
            .border(0.5.dp, palette.border, RoundedCornerShape(13.dp)),
    ) {
        // Razor-thin top progress line matching iOS MiniPlayerBar.swift
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(2.5.dp)
                .background(Color.White.copy(alpha = 0.11f)),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(progress)
                    .height(2.5.dp)
                    .background(palette.accent),
            )
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // Swipeable track strip (Play/Next buttons remain cleanly anchored)
            Box(
                modifier = Modifier
                    .weight(1f)
                    .clipToBounds()
                    .clickable(onClick = onOpenNowPlaying)
                    .pointerInput(track.videoId, peekNext?.videoId, peekPrev?.videoId) {
                        val velocityTracker = VelocityTracker()
                        detectHorizontalDragGestures(
                            onDragStart = {
                                if (!swipeAnimating) velocityTracker.resetTracking()
                            },
                            onDragCancel = {
                                if (!swipeAnimating) {
                                    swipeScope.launch {
                                        dragX.animateTo(
                                            0f,
                                            spring(Spring.DampingRatioNoBouncy, Spring.StiffnessMediumLow),
                                        )
                                    }
                                }
                            },
                            onDragEnd = {
                                if (swipeAnimating) return@detectHorizontalDragGestures
                                val vx = velocityTracker.calculateVelocity().x
                                val cur = dragX.value
                                val threshold = maxPullPx * 0.42f
                                val goNext = peekNext != null && (cur < -threshold || (cur < -18f && vx < -550f))
                                val goPrev = peekPrev != null && (cur > threshold || (cur > 18f && vx > 550f))

                                swipeScope.launch {
                                    if (goNext) {
                                        swipeAnimating = true
                                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                        dragX.animateTo(-exitPx, tween(140, easing = FastOutSlowInEasing))
                                        controller.next()
                                        dragX.snapTo(enterPx)
                                        dragX.animateTo(0f, spring(Spring.DampingRatioNoBouncy, Spring.StiffnessMediumLow))
                                        swipeAnimating = false
                                    } else if (goPrev) {
                                        swipeAnimating = true
                                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                        dragX.animateTo(exitPx, tween(140, easing = FastOutSlowInEasing))
                                        controller.previous(forceTrack = true)
                                        dragX.snapTo(-enterPx)
                                        dragX.animateTo(0f, spring(Spring.DampingRatioNoBouncy, Spring.StiffnessMediumLow))
                                        swipeAnimating = false
                                    } else {
                                        dragX.animateTo(0f, spring(Spring.DampingRatioNoBouncy, Spring.StiffnessMediumLow))
                                    }
                                }
                            },
                            onHorizontalDrag = { change, amount ->
                                if (swipeAnimating) return@detectHorizontalDragGestures
                                change.consume()
                                velocityTracker.addPosition(change.uptimeMillis, change.position)
                                val hasTarget = (dragX.value + amount < 0f && peekNext != null) ||
                                    (dragX.value + amount > 0f && peekPrev != null)
                                val nextVal = if (hasTarget) {
                                    (dragX.value + amount * 0.8f).coerceIn(-maxPullPx, maxPullPx)
                                } else {
                                    (dragX.value + amount * 0.25f).coerceIn(-maxPullPx * 0.35f, maxPullPx * 0.35f)
                                }
                                swipeScope.launch { dragX.snapTo(nextVal) }
                            },
                        )
                    },
                contentAlignment = Alignment.CenterStart,
            ) {
                val curX = dragX.value
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .graphicsLayer {
                            translationX = curX
                            alpha = (1f - kotlin.math.abs(curX) / (exitPx * 1.1f)).coerceIn(0.15f, 1f)
                        },
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CoverArtwork(url = track.thumbnail, size = 38.dp, cornerRadius = 7.dp, imagePx = 180)
                    Spacer(Modifier.width(11.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = track.title,
                            color = palette.textPrimary,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = liveSubtitle,
                            color = if (errMsg == null) palette.textSecondary else palette.accent,
                            fontSize = 12.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
            if (isLoading) {
                CircularProgressIndicator(
                    modifier = Modifier
                        .padding(horizontal = 8.dp)
                        .size(18.dp),
                    color = Color.White,
                    strokeWidth = 2.dp,
                )
            } else {
                IconButton(
                    onClick = { controller.togglePlayPause() },
                    modifier = Modifier.size(36.dp),
                ) {
                    Icon(
                        imageVector = if (isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = null,
                        tint = Color.White,
                        modifier = Modifier.size(24.dp),
                    )
                }
            }
            IconButton(
                onClick = { controller.next() },
                modifier = Modifier.size(36.dp),
            ) {
                Icon(
                    imageVector = Icons.Rounded.SkipNext,
                    contentDescription = null,
                    tint = Color.White.copy(alpha = 0.9f),
                    modifier = Modifier.size(23.dp),
                )
            }
        }
    }
}

@SuppressLint("SetJavaScriptEnabled")
@Composable
fun GoogleSignInDialog(
    lang: AppLanguage,
    freshSession: Boolean = false,
    onCookieCaptured: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    var captured by remember { mutableStateOf(false) }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(palette.bg),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(palette.surface)
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = if (freshSession) L10n.t("add_account", lang) else L10n.t("sign_in_title", lang),
                        color = palette.textPrimary,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 16.sp,
                    )
                    Text(
                        text = L10n.t("sign_in_hint", lang),
                        color = palette.textSecondary,
                        fontSize = 12.sp,
                    )
                }
                IconButton(onClick = onDismiss) {
                    Icon(Icons.Rounded.Close, contentDescription = null, tint = palette.textPrimary)
                }
            }
            AndroidView(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                factory = { ctx ->
                    val loginUrl = "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F"
                    val cm = CookieManager.getInstance()
                    cm.setAcceptCookie(true)
                    WebView(ctx).apply {
                        settings.javaScriptEnabled = true
                        settings.domStorageEnabled = true
                        settings.userAgentString =
                            "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Mobile Safari/537.36"
                        cm.setAcceptThirdPartyCookies(this, true)
                        webChromeClient = WebChromeClient()
                        webViewClient = object : WebViewClient() {
                            override fun onPageFinished(view: WebView?, url: String?) {
                                super.onPageFinished(view, url)
                                if (captured) return
                                if (url?.contains("music.youtube.com") != true) return
                                cm.flush()
                                val ytCookie = cm.getCookie("https://music.youtube.com") ?: ""
                                if (ytCookie.contains("SAPISID=") || ytCookie.contains("__Secure-3PAPISID=")) {
                                    captured = true
                                    onCookieCaptured(ytCookie)
                                }
                            }
                        }
                        if (freshSession) {
                            cm.removeAllCookies {
                                cm.flush()
                                post { loadUrl(loginUrl) }
                            }
                        } else {
                            loadUrl(loginUrl)
                        }
                    }
                },
            )
        }
    }
}

@Composable
fun AddToPlaylistDialog(
    item: MusicItem,
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
) {
    val cookie by controller.cookie.collectAsState()
    val scope = rememberCoroutineScope()
    var playlists by remember { mutableStateOf<List<MusicItem>>(emptyList()) }
    var loading by remember { mutableStateOf(true) }
    var newTitle by remember { mutableStateOf("") }
    var creating by remember { mutableStateOf(false) }

    LaunchedEffect(cookie) {
        loading = true
        CoreBridge.libraryPlaylists(cookie, controller.effectiveLangCode).onSuccess {
            playlists = it
        }
        loading = false
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(L10n.t("add_to_playlist", lang)) },
        text = {
            Column(modifier = Modifier.fillMaxWidth()) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    OutlinedTextField(
                        value = newTitle,
                        onValueChange = { newTitle = it },
                        placeholder = { Text(L10n.t("playlist_name", lang)) },
                        singleLine = true,
                        modifier = Modifier.weight(1f),
                    )
                    IconButton(
                        enabled = newTitle.isNotBlank() && !creating,
                        onClick = {
                            creating = true
                            scope.launch {
                                CoreBridge.createPlaylist(cookie, controller.effectiveLangCode, newTitle.trim(), item.videoId)
                                    .onSuccess {
                                        controller.showToast("${L10n.t("new_playlist", lang)}: ${newTitle.trim()}")
                                        onDismiss()
                                    }
                                creating = false
                            }
                        },
                    ) {
                        Icon(Icons.Rounded.Add, contentDescription = null)
                    }
                }
                Spacer(Modifier.height(10.dp))
                if (loading) {
                    Box(modifier = Modifier.fillMaxWidth().padding(16.dp), contentAlignment = Alignment.Center) {
                        CircularProgressIndicator(modifier = Modifier.size(24.dp))
                    }
                } else {
                    LazyColumn(modifier = Modifier.height(220.dp)) {
                        items(playlists, key = { it.stableId }) { pl ->
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable {
                                        val pid = pl.browseId.removePrefix("VL")
                                        scope.launch {
                                            CoreBridge.addToPlaylist(cookie, controller.effectiveLangCode, pid, item.videoId)
                                                .onSuccess {
                                                    controller.showToast("${pl.title}: +1")
                                                    onDismiss()
                                                }
                                        }
                                    }
                                    .padding(vertical = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                CoverArtwork(url = pl.thumbnail, size = 40.dp, cornerRadius = 6.dp, imagePx = 128)
                                Spacer(Modifier.width(10.dp))
                                Text(pl.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) { Text(L10n.t("close", lang)) }
        },
    )
}
