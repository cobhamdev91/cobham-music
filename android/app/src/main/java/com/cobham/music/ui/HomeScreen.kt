package com.cobham.music.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedButton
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.ArtistPage
import com.cobham.music.core.BrowsePage
import com.cobham.music.core.CoreBridge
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
    val scope = rememberCoroutineScope()

    var section by remember { mutableIntStateOf(0) } // 0 = Home, 1 = Explore
    var selectedMoodParams by remember { mutableStateOf("") }
    var feed by remember { mutableStateOf<MusicFeed?>(null) }
    var exploreShelves by remember { mutableStateOf<List<MusicShelf>>(emptyList()) }
    var moodGroups by remember { mutableStateOf<List<MoodGroup>>(emptyList()) }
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

    LaunchedEffect(section, cookie, lang, country) {
        if (section == 0) loadHome() else loadExplore()
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
    ) {
        // Header with Home / Explore switcher
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(
                    selected = section == 0,
                    onClick = { section = 0 },
                    label = { Text(L10n.t("home", lang)) },
                    colors = FilterChipDefaults.filterChipColors(
                        selectedContainerColor = palette.accent,
                        selectedLabelColor = Color.White,
                    ),
                )
                FilterChip(
                    selected = section == 1,
                    onClick = { section = 1 },
                    label = { Text(L10n.t("explore", lang)) },
                    colors = FilterChipDefaults.filterChipColors(
                        selectedContainerColor = palette.accent,
                        selectedLabelColor = Color.White,
                    ),
                )
            }
            IconButton(onClick = { if (section == 0) loadHome() else loadExplore() }) {
                Icon(Icons.Rounded.Refresh, contentDescription = null, tint = palette.textSecondary)
            }
        }

        if (loading && (section == 0 && feed == null || section == 1 && exploreShelves.isEmpty())) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = palette.accent)
            }
        } else if (error != null && (section == 0 && feed == null || section == 1 && exploreShelves.isEmpty())) {
            Column(
                modifier = Modifier.fillMaxSize().padding(24.dp),
                verticalArrangement = Arrangement.Center,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(error ?: "", color = palette.textSecondary, fontSize = 14.sp)
                Spacer(Modifier.height(12.dp))
                Button(
                    onClick = { if (section == 0) loadHome() else loadExplore() },
                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                ) {
                    Text(L10n.t("retry", lang))
                }
            }
        } else if (section == 0) {
            val data = feed
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 120.dp),
            ) {
                if (data != null && data.chips.isNotEmpty()) {
                    item(key = "mood_chips") {
                        LazyRow(
                            contentPadding = PaddingValues(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            items(data.chips, key = { "${it.title}_${it.params}" }) { chip ->
                                val active = chip.selected || (selectedMoodParams.isNotEmpty() && selectedMoodParams == chip.params)
                                FilterChip(
                                    selected = active,
                                    onClick = {
                                        val next = if (active) "" else chip.params
                                        selectedMoodParams = next
                                        loadHome(next)
                                    },
                                    label = { Text(chip.title) },
                                    colors = FilterChipDefaults.filterChipColors(
                                        selectedContainerColor = palette.accent,
                                        selectedLabelColor = Color.White,
                                    ),
                                )
                            }
                        }
                        Spacer(Modifier.height(8.dp))
                    }
                }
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
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 120.dp),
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
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
                        )
                    }
                    items(moodGroups, key = { "grp_${it.title}" }) { group ->
                        Column(modifier = Modifier.padding(bottom = 12.dp)) {
                            Text(
                                text = group.title,
                                color = palette.textSecondary,
                                fontSize = 14.sp,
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
                                            .background(palette.surfaceElevated)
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
                                                            controller.playList(playable, 0)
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
                                                .height(42.dp)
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

    Column(modifier = Modifier.padding(top = 14.dp)) {
        if (shelf.title.isNotBlank()) {
            Text(
                text = shelf.title,
                color = palette.textPrimary,
                fontSize = 19.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp),
            )
        }

        val allSongs = shelf.items.all { it.playable } && (shelf.style.equals("list", true) || shelf.items.size <= 5)
        if (allSongs) {
            val playable = shelf.items.filter { it.playable }
            shelf.items.forEachIndexed { idx, item ->
                TrackRow(
                    item = item,
                    controller = controller,
                    lang = lang,
                    isActive = item.videoId == activeVideoId,
                    onClick = { controller.playList(playable, idx) },
                    onAddToPlaylist = onAddToPlaylist,
                )
            }
        } else {
            LazyRow(
                contentPadding = PaddingValues(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                itemsIndexed(shelf.items, key = { i, it -> "${i}_${it.stableId}" }) { _, item ->
                    Column(
                        modifier = Modifier
                            .width(142.dp)
                            .clickable {
                                if (item.playable) {
                                    val playable = shelf.items.filter { it.playable }
                                    val idx = playable.indexOfFirst { it.videoId == item.videoId }.coerceAtLeast(0)
                                    controller.playList(playable, idx)
                                } else if (item.browseId.isNotBlank()) {
                                    onOpenBrowse(item.title, item.browseId, item.kind.equals("Artist", true))
                                } else if (item.artistId.isNotBlank()) {
                                    onOpenBrowse(item.title, item.artistId, true)
                                }
                            },
                    ) {
                        CoverArtwork(
                            url = item.thumbnail,
                            size = 142.dp,
                            cornerRadius = if (item.kind.equals("Artist", true)) 71.dp else 12.dp,
                            imagePx = 360,
                        )
                        Spacer(Modifier.height(7.dp))
                        Text(
                            text = item.title,
                            color = palette.textPrimary,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                        val sub = item.displaySubtitle
                        if (sub.isNotBlank()) {
                            Text(
                                text = sub,
                                color = palette.textSecondary,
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
                .background(palette.surface)
                .padding(horizontal = 8.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onBack) {
                Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = null, tint = palette.textPrimary)
            }
            Text(
                text = artistPage?.name?.ifBlank { title } ?: page?.title?.ifBlank { title } ?: title,
                color = palette.textPrimary,
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
        }

        if (loading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = palette.accent)
            }
        } else if (error != null) {
            Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
                Text(error ?: "", color = palette.textSecondary)
            }
        } else if (isArtist && artistPage != null) {
            val ap = artistPage!!
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 120.dp),
            ) {
                item(key = "artist_hdr") {
                    Column(modifier = Modifier.padding(16.dp)) {
                        if (ap.banner.isNotBlank()) {
                            CoverArtwork(url = ap.banner, size = 140.dp, cornerRadius = 70.dp, imagePx = 400)
                            Spacer(Modifier.height(12.dp))
                        }
                        Text(ap.name, color = palette.textPrimary, fontSize = 24.sp, fontWeight = FontWeight.Bold)
                        if (ap.monthlyAudience.isNotBlank() || ap.subscribers.isNotBlank()) {
                            Text(
                                text = listOf(ap.monthlyAudience, ap.subscribers).filter { it.isNotBlank() }.joinToString(" • "),
                                color = palette.textSecondary,
                                fontSize = 13.sp,
                            )
                        }
                        if (ap.topSongs.isNotEmpty()) {
                            Spacer(Modifier.height(12.dp))
                            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                                Button(
                                    onClick = { controller.playList(ap.topSongs, 0) },
                                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                                ) {
                                    Icon(Icons.Rounded.PlayArrow, null, modifier = Modifier.size(18.dp))
                                    Spacer(Modifier.width(6.dp))
                                    Text(L10n.t("play_all", lang))
                                }
                                OutlinedButton(onClick = { controller.playList(ap.topSongs.shuffled(), 0) }) {
                                    Icon(Icons.Rounded.Shuffle, null, modifier = Modifier.size(18.dp))
                                    Spacer(Modifier.width(6.dp))
                                    Text(L10n.t("shuffle", lang))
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
                contentPadding = PaddingValues(bottom = 120.dp),
            ) {
                item(key = "browse_hdr") {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        val thumb = tracks.firstOrNull { it.thumbnail.isNotBlank() }?.thumbnail ?: ""
                        CoverArtwork(url = thumb, size = 92.dp, cornerRadius = 12.dp, imagePx = 300)
                        Spacer(Modifier.width(14.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = page?.title?.ifBlank { title } ?: title,
                                color = palette.textPrimary,
                                fontSize = 19.sp,
                                fontWeight = FontWeight.Bold,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Spacer(Modifier.height(10.dp))
                            if (playable.isNotEmpty()) {
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    Button(
                                        onClick = { controller.playList(playable, 0) },
                                        colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                                    ) {
                                        Icon(Icons.Rounded.PlayArrow, null, modifier = Modifier.size(18.dp))
                                        Spacer(Modifier.width(4.dp))
                                        Text(L10n.t("play_all", lang), fontSize = 13.sp)
                                    }
                                    OutlinedButton(
                                        onClick = { controller.playList(playable.shuffled(), 0) },
                                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
                                    ) {
                                        Icon(Icons.Rounded.Shuffle, null, modifier = Modifier.size(18.dp))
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
