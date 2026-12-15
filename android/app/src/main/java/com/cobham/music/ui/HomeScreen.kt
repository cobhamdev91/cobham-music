package com.cobham.music.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.ArtistPage
import com.cobham.music.core.BrowsePage
import com.cobham.music.core.CoreBridge
import com.cobham.music.core.IosHorizontalPillRow
import com.cobham.music.core.IosPillChip
import com.cobham.music.core.IosSegmentedControl
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MoodGroup
import com.cobham.music.core.MusicFeed
import com.cobham.music.core.MusicItem
import com.cobham.music.core.MusicShelf
import com.cobham.music.player.PlayerController
import kotlinx.coroutines.launch

@Composable
fun HomeScreen(
    controller: PlayerController,
    lang: AppLanguage,
    onOpenBrowse: (title: String, browseId: String, isArtist: Boolean) -> Unit,
    onAddToPlaylist: (MusicItem) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val cookie by controller.cookie.collectAsState()
    val country by controller.country.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    val activeOccasionResult by controller.activeOccasionResult.collectAsState()
    val dismissedOccasionKey by controller.dismissedOccasionKey.collectAsState()
    val scope = rememberCoroutineScope()

    var selectedMoodParams by remember { mutableStateOf("") }
    var feed by remember { mutableStateOf<MusicFeed?>(null) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }

    fun loadHome(mood: String = selectedMoodParams) {
        scope.launch {
            loading = true
            error = null
            CoreBridge.home(cookie, controller.effectiveLangCode, country.code, mood)
                .onSuccess { feed = it }
                .onFailure { error = it.message }
            loading = false
        }
    }

    LaunchedEffect(cookie, lang, country) {
        loadHome()
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    colorStops = arrayOf(
                        0.0f to palette.accent.copy(alpha = 0.14f),
                        0.28f to palette.bg,
                        1.0f to palette.bg,
                    ),
                ),
            ),
    ) {
        Column(modifier = Modifier.fillMaxSize()) {
            // Clean iOS-style Home header (no segmented tabs; Explore now lives in the bottom bar)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .size(30.dp)
                        .clip(CircleShape)
                        .background(palette.accent),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.MusicNote,
                        contentDescription = null,
                        tint = Color.White,
                        modifier = Modifier.size(17.dp),
                    )
                }
                Spacer(Modifier.width(10.dp))
                Text(
                    text = "Cobham Music",
                    color = palette.textPrimary,
                    fontSize = 21.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                )
            }

            val occ = activeOccasionResult.occasion
            if (occ != null && controller.shouldShowOccasionBanner(occ, dismissedOccasionKey)) {
                SeasonalGreetingBanner(
                    occasion = occ,
                    lunar = activeOccasionResult.lunar,
                    lang = lang,
                    onDismiss = { controller.dismissOccasionBanner(occ.id) },
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                )
            }

            if (loading && feed == null) {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator(color = palette.accent, strokeWidth = 2.5.dp)
                }
            } else if (error != null && feed == null) {
                Column(
                    modifier = Modifier.fillMaxSize().padding(28.dp),
                    verticalArrangement = Arrangement.Center,
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(error ?: "", color = palette.textSecondary, fontSize = 14.sp, textAlign = TextAlign.Center)
                    Spacer(Modifier.height(14.dp))
                    Button(
                        onClick = { loadHome() },
                        colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                        shape = RoundedCornerShape(12.dp),
                    ) {
                        Text(L10n.t("retry", lang), color = Color.White, fontWeight = FontWeight.SemiBold)
                    }
                }
            } else {
                val data = feed
                if (data != null && data.chips.isNotEmpty()) {
                    IosHorizontalPillRow(modifier = Modifier.padding(bottom = 6.dp)) {
                        data.chips.forEach { chip ->
                            val active = chip.selected || (selectedMoodParams.isNotEmpty() && selectedMoodParams == chip.params)
                            IosPillChip(
                                label = chip.title,
                                selected = active,
                                onClick = {
                                    val next = if (active) "" else chip.params
                                    selectedMoodParams = next
                                    loadHome(next)
                                },
                            )
                        }
                    }
                }
                LazyColumn(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    contentPadding = PaddingValues(bottom = 28.dp),
                ) {
                    val shelves = data?.shelves.orEmpty()
                    items(shelves, key = { "${it.title}_${it.items.size}" }) { shelf ->
                        ShelfBlock(
                            shelf = shelf,
                            controller = controller,
                            lang = lang,
                            activeVideoId = currentItem?.videoId,
                            onOpenBrowse = onOpenBrowse,
                            onAddToPlaylist = onAddToPlaylist,
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun ExploreScreen(
    controller: PlayerController,
    lang: AppLanguage,
    onOpenBrowse: (title: String, browseId: String, isArtist: Boolean) -> Unit,
    onAddToPlaylist: (MusicItem) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val cookie by controller.cookie.collectAsState()
    val country by controller.country.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    val scope = rememberCoroutineScope()

    var exploreShelves by remember { mutableStateOf<List<MusicShelf>>(emptyList()) }
    var moodGroups by remember { mutableStateOf<List<MoodGroup>>(emptyList()) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }

    fun loadExplore() {
        scope.launch {
            loading = true
            error = null
            CoreBridge.explore(cookie, controller.effectiveLangCode, country.code)
                .onSuccess { exploreShelves = it }
                .onFailure { error = it.message }
            CoreBridge.moods(cookie, controller.effectiveLangCode, country.code)
                .onSuccess { moodGroups = it }
            loading = false
        }
    }

    LaunchedEffect(cookie, lang, country) {
        loadExplore()
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    colorStops = arrayOf(
                        0.0f to palette.accent.copy(alpha = 0.14f),
                        0.28f to palette.bg,
                        1.0f to palette.bg,
                    ),
                ),
            ),
    ) {
        Column(modifier = Modifier.fillMaxSize()) {
            Text(
                text = L10n.t("explore", lang),
                color = palette.textPrimary,
                fontSize = 28.sp,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 10.dp),
            )

            if (loading && exploreShelves.isEmpty()) {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator(color = palette.accent, strokeWidth = 2.5.dp)
                }
            } else if (error != null && exploreShelves.isEmpty()) {
                Column(
                    modifier = Modifier.fillMaxSize().padding(28.dp),
                    verticalArrangement = Arrangement.Center,
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(error ?: "", color = palette.textSecondary, fontSize = 14.sp, textAlign = TextAlign.Center)
                    Spacer(Modifier.height(14.dp))
                    Button(
                        onClick = { loadExplore() },
                        colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                        shape = RoundedCornerShape(12.dp),
                    ) {
                        Text(L10n.t("retry", lang), color = Color.White, fontWeight = FontWeight.SemiBold)
                    }
                }
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(bottom = 28.dp),
                ) {
                    items(exploreShelves, key = { "exp_${it.title}_${it.items.size}" }) { shelf ->
                        ShelfBlock(
                            shelf = shelf,
                            controller = controller,
                            lang = lang,
                            activeVideoId = currentItem?.videoId,
                            onOpenBrowse = onOpenBrowse,
                            onAddToPlaylist = onAddToPlaylist,
                        )
                    }
                    if (moodGroups.isNotEmpty()) {
                        item(key = "moods_header") {
                            Text(
                                text = L10n.t("moods_genres", lang),
                                color = palette.textPrimary,
                                fontSize = 19.sp,
                                fontWeight = FontWeight.Bold,
                                modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 8.dp),
                            )
                        }
                        items(moodGroups, key = { "grp_${it.title}" }) { group ->
                            Column(modifier = Modifier.padding(bottom = 14.dp)) {
                                Text(
                                    text = group.title,
                                    color = palette.textSecondary,
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp),
                                )
                                LazyRow(
                                    contentPadding = PaddingValues(horizontal = 16.dp),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    items(group.moods, key = { "${it.title}_${it.params}" }) { tile ->
                                        val stripe = if (tile.color != 0L) Color(tile.color or 0xFF000000L) else palette.accent
                                        Row(
                                            modifier = Modifier
                                                .clip(RoundedCornerShape(10.dp))
                                                .background(palette.surface)
                                                .border(0.5.dp, palette.border, RoundedCornerShape(10.dp))
                                                .clickable {
                                                    scope.launch {
                                                        CoreBridge.moodCategory(
                                                            cookie,
                                                            controller.effectiveLangCode,
                                                            country.code,
                                                            tile.params,
                                                        ).onSuccess { shelves ->
                                                            val playable = shelves.flatMap { it.items }.filter { it.playable }
                                                            if (playable.isNotEmpty()) {
                                                                controller.playList(playable, 0, tile.title)
                                                            } else {
                                                                val firstColl = shelves.flatMap { it.items }.firstOrNull { it.browseId.isNotBlank() }
                                                                if (firstColl != null) {
                                                                    onOpenBrowse(firstColl.title, firstColl.browseId, firstColl.kind.equals("Artist", true))
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                .padding(end = 14.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                        ) {
                                            Box(
                                                modifier = Modifier
                                                    .width(5.dp)
                                                    .height(40.dp)
                                                    .background(stripe),
                                            )
                                            Spacer(Modifier.width(10.dp))
                                            Text(
                                                text = tile.title,
                                                color = palette.textPrimary,
                                                fontSize = 13.sp,
                                                fontWeight = FontWeight.Medium,
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun ShelfBlock(
    shelf: MusicShelf,
    controller: PlayerController,
    lang: AppLanguage,
    activeVideoId: String?,
    onOpenBrowse: (title: String, browseId: String, isArtist: Boolean) -> Unit,
    onAddToPlaylist: (MusicItem) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    if (shelf.items.isEmpty()) return

    val isSongsShelf = shelf.style.equals("Songs", true) ||
        shelf.style.equals("list", true) ||
        (shelf.items.all { it.playable } && shelf.items.size <= 5)

    Column(modifier = Modifier.padding(top = 18.dp)) {
        if (shelf.title.isNotBlank()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    text = shelf.title,
                    color = palette.textPrimary,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                if (isSongsShelf && shelf.items.any { it.playable }) {
                    Spacer(Modifier.width(8.dp))
                    Box(
                        modifier = Modifier
                            .clip(CircleShape)
                            .background(Color.White.copy(alpha = 0.11f))
                            .clickable {
                                controller.playList(shelf.items.filter { it.playable }, 0, shelf.title)
                            }
                            .padding(horizontal = 12.dp, vertical = 5.dp),
                    ) {
                        Text(
                            text = L10n.t("play_all", lang),
                            color = Color.White,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                }
            }
        }

        if (isSongsShelf) {
            // Horizontal 3-row paged columns matching iOS HomeView.swift & YouTube Music
            val playable = shelf.items.filter { it.playable }
            val columns = shelf.items.chunked(3)
            LazyRow(
                contentPadding = PaddingValues(horizontal = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                itemsIndexed(columns, key = { colIdx, _ -> "${shelf.title}_col_$colIdx" }) { colIdx, colItems ->
                    Column(
                        modifier = Modifier.width(304.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        colItems.forEachIndexed { rowIdx, item ->
                            val globalIdx = colIdx * 3 + rowIdx
                            TrackRow(
                                item = item,
                                controller = controller,
                                lang = lang,
                                isActive = item.videoId == activeVideoId,
                                compact = true,
                                onClick = {
                                    val targetIdx = playable.indexOfFirst { it.videoId == item.videoId }
                                        .takeIf { it >= 0 } ?: globalIdx.coerceAtMost(playable.lastIndex.coerceAtLeast(0))
                                    controller.playList(playable, targetIdx, shelf.title)
                                },
                                onAddToPlaylist = onAddToPlaylist,
                            )
                        }
                    }
                }
            }
        } else {
            LazyRow(
                contentPadding = PaddingValues(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(13.dp),
            ) {
                itemsIndexed(shelf.items, key = { i, it -> "${i}_${it.stableId}" }) { _, item ->
                    val isArtist = item.kind.equals("Artist", true)
                    Column(
                        modifier = Modifier
                            .width(142.dp)
                            .clickable {
                                if (item.playable) {
                                    val playable = shelf.items.filter { it.playable }
                                    val idx = playable.indexOfFirst { it.videoId == item.videoId }.coerceAtLeast(0)
                                    controller.playList(playable, idx, shelf.title)
                                } else if (item.browseId.isNotBlank()) {
                                    onOpenBrowse(item.title, item.browseId, isArtist)
                                } else if (item.artistId.isNotBlank()) {
                                    onOpenBrowse(item.title, item.artistId, true)
                                }
                            },
                        horizontalAlignment = if (isArtist) Alignment.CenterHorizontally else Alignment.Start,
                    ) {
                        CoverArtwork(
                            url = item.thumbnail,
                            size = 142.dp,
                            cornerRadius = if (isArtist) 71.dp else 12.dp,
                            imagePx = 360,
                        )
                        Spacer(Modifier.height(7.dp))
                        Text(
                            text = item.title,
                            color = palette.textPrimary,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            textAlign = if (isArtist) TextAlign.Center else TextAlign.Start,
                        )
                        val sub = item.artists.ifBlank { item.subtitle }
                        if (sub.isNotBlank()) {
                            Spacer(Modifier.height(2.dp))
                            Text(
                                text = sub,
                                color = palette.textSecondary,
                                fontSize = 12.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                textAlign = if (isArtist) TextAlign.Center else TextAlign.Start,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun BrowseOverlayScreen(
    title: String,
    browseId: String,
    isArtist: Boolean,
    controller: PlayerController,
    lang: AppLanguage,
    onBack: () -> Unit,
    onOpenBrowse: (title: String, browseId: String, isArtist: Boolean) -> Unit,
    onAddToPlaylist: (MusicItem) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val cookie by controller.cookie.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    var page by remember { mutableStateOf<BrowsePage?>(null) }
    var artistPage by remember { mutableStateOf<ArtistPage?>(null) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(browseId, isArtist, cookie) {
        loading = true
        error = null
        if (isArtist) {
            CoreBridge.artistPage(cookie, controller.effectiveLangCode, browseId)
                .onSuccess { artistPage = it }
                .onFailure { error = it.message }
        } else {
            CoreBridge.browse(cookie, controller.effectiveLangCode, browseId)
                .onSuccess { page = it }
                .onFailure { error = it.message }
        }
        loading = false
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(palette.bg.copy(alpha = 0.94f))
                .padding(horizontal = 6.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onBack) {
                Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = null, tint = palette.textPrimary)
            }
            Text(
                text = artistPage?.name?.ifBlank { title } ?: page?.title?.ifBlank { title } ?: title,
                color = palette.textPrimary,
                fontSize = 17.sp,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
        }

        if (loading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = palette.accent, strokeWidth = 2.5.dp)
            }
        } else if (error != null) {
            Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
                Text(error ?: "", color = palette.textSecondary)
            }
        } else if (isArtist && artistPage != null) {
            val ap = artistPage!!
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 28.dp),
            ) {
                item(key = "artist_hdr") {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        if (ap.banner.isNotBlank()) {
                            CoverArtwork(url = ap.banner, size = 136.dp, cornerRadius = 68.dp, imagePx = 400)
                            Spacer(Modifier.height(12.dp))
                        }
                        Text(ap.name, color = palette.textPrimary, fontSize = 24.sp, fontWeight = FontWeight.Bold)
                        if (ap.monthlyAudience.isNotBlank() || ap.subscribers.isNotBlank()) {
                            Spacer(Modifier.height(4.dp))
                            Text(
                                text = listOf(ap.monthlyAudience, ap.subscribers).filter { it.isNotBlank() }.joinToString(" • "),
                                color = palette.textSecondary,
                                fontSize = 13.sp,
                            )
                        }
                        if (ap.topSongs.isNotEmpty()) {
                            Spacer(Modifier.height(14.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Button(
                                    onClick = { controller.playList(ap.topSongs, 0) },
                                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier.weight(1f),
                                ) {
                                    Icon(Icons.Rounded.PlayArrow, null, modifier = Modifier.size(18.dp))
                                    Spacer(Modifier.width(6.dp))
                                    Text(L10n.t("play_all", lang), color = Color.White, fontWeight = FontWeight.SemiBold)
                                }
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .height(40.dp)
                                        .clip(RoundedCornerShape(12.dp))
                                        .background(Color.White.copy(alpha = 0.11f))
                                        .clickable { controller.playList(ap.topSongs.shuffled(), 0) },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Row(verticalAlignment = Alignment.CenterVertically) {
                                        Icon(Icons.Rounded.Shuffle, null, tint = Color.White, modifier = Modifier.size(18.dp))
                                        Spacer(Modifier.width(6.dp))
                                        Text(L10n.t("shuffle", lang), color = Color.White, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                                    }
                                }
                            }
                        }
                    }
                }
                itemsIndexed(ap.topSongs, key = { i, it -> "ts_${i}_${it.stableId}" }) { idx, item ->
                    TrackRow(
                        item = item,
                        controller = controller,
                        lang = lang,
                        isActive = item.videoId == currentItem?.videoId,
                        onClick = { controller.playList(ap.topSongs, idx) },
                        onAddToPlaylist = onAddToPlaylist,
                    )
                }
                items(ap.shelves, key = { "as_${it.title}" }) { shelf ->
                    ShelfBlock(
                        shelf = shelf,
                        controller = controller,
                        lang = lang,
                        activeVideoId = currentItem?.videoId,
                        onOpenBrowse = onOpenBrowse,
                        onAddToPlaylist = onAddToPlaylist,
                    )
                }
            }
        } else {
            val tracks = page?.items.orEmpty()
            val playable = tracks.filter { it.playable }
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 28.dp),
            ) {
                item(key = "browse_hdr") {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        val thumb = tracks.firstOrNull { it.thumbnail.isNotBlank() }?.thumbnail ?: ""
                        CoverArtwork(url = thumb, size = 180.dp, cornerRadius = 16.dp, imagePx = 544)
                        Spacer(Modifier.height(14.dp))
                        Text(
                            text = page?.title?.ifBlank { title } ?: title,
                            color = palette.textPrimary,
                            fontSize = 21.sp,
                            fontWeight = FontWeight.Bold,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            textAlign = TextAlign.Center,
                        )
                        if (playable.isNotEmpty()) {
                            Spacer(Modifier.height(14.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Button(
                                    onClick = { controller.playList(playable, 0) },
                                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier.weight(1f),
                                ) {
                                    Icon(Icons.Rounded.PlayArrow, null, modifier = Modifier.size(18.dp))
                                    Spacer(Modifier.width(6.dp))
                                    Text(L10n.t("play_all", lang), color = Color.White, fontWeight = FontWeight.SemiBold)
                                }
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .height(40.dp)
                                        .clip(RoundedCornerShape(12.dp))
                                        .background(Color.White.copy(alpha = 0.11f))
                                        .clickable { controller.playList(playable.shuffled(), 0) },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Row(verticalAlignment = Alignment.CenterVertically) {
                                        Icon(Icons.Rounded.Shuffle, null, tint = Color.White, modifier = Modifier.size(18.dp))
                                        Spacer(Modifier.width(6.dp))
                                        Text(L10n.t("shuffle", lang), color = Color.White, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                                    }
                                }
                            }
                        }
                    }
                }
                itemsIndexed(tracks, key = { i, it -> "br_${i}_${it.stableId}" }) { _, item ->
                    TrackRow(
                        item = item,
                        controller = controller,
                        lang = lang,
                        isActive = item.videoId == currentItem?.videoId,
                        onClick = {
                            if (item.playable) {
                                val idx = playable.indexOfFirst { it.videoId == item.videoId }.coerceAtLeast(0)
                                controller.playList(playable, idx)
                            } else if (item.browseId.isNotBlank()) {
                                onOpenBrowse(item.title, item.browseId, item.kind.equals("Artist", true))
                            }
                        },
                        onAddToPlaylist = onAddToPlaylist,
                    )
                }
            }
        }
    }
}
