package com.cobham.music.ui

import androidx.compose.foundation.background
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
import androidx.compose.material.icons.rounded.AccountCircle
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
import androidx.compose.material3.Surface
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.CoreBridge
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.player.PlayerController
import kotlinx.coroutines.launch

@Composable
fun LibraryScreen(
    controller: PlayerController,
    lang: AppLanguage,
    onRequestSignIn: () -> Unit,
    onOpenBrowse: (title: String, browseId: String, isArtist: Boolean) -> Unit,
    onAddToPlaylist: (MusicItem) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val cookie by controller.cookie.collectAsState()
    val account by controller.account.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    val scope = rememberCoroutineScope()

    var section by remember { mutableIntStateOf(0) } // 0=Liked, 1=Playlists, 2=Albums, 3=Artists, 4=History
    var items by remember { mutableStateOf<List<MusicItem>>(emptyList()) }
    var loading by remember { mutableStateOf(false) }

    fun load() {
        if (cookie.isBlank()) return
        scope.launch {
            loading = true
            val res = when (section) {
                0 -> CoreBridge.likedSongs(cookie, controller.effectiveLangCode)
                1 -> CoreBridge.libraryPlaylists(cookie, controller.effectiveLangCode)
                2 -> CoreBridge.libraryAlbums(cookie, controller.effectiveLangCode)
                3 -> CoreBridge.libraryArtists(cookie, controller.effectiveLangCode)
                else -> CoreBridge.history(cookie, controller.effectiveLangCode)
            }
            res.onSuccess { items = it }
            loading = false
        }
    }

    LaunchedEffect(cookie, section, lang) {
        if (cookie.isNotBlank()) load() else items = emptyList()
    }

    if (cookie.isBlank()) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .background(palette.bg)
                .padding(32.dp),
            verticalArrangement = Arrangement.Center,
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Icon(
                imageVector = Icons.Rounded.AccountCircle,
                contentDescription = null,
                tint = palette.accent,
                modifier = Modifier.size(64.dp),
            )
            Spacer(Modifier.height(14.dp))
            Text(
                text = L10n.t("tab_library", lang),
                color = palette.textPrimary,
                fontSize = 22.sp,
                fontWeight = FontWeight.Bold,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = L10n.t("sign_in_prompt", lang),
                color = palette.textSecondary,
                fontSize = 14.sp,
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.height(20.dp))
            Button(
                onClick = onRequestSignIn,
                colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                shape = RoundedCornerShape(12.dp),
            ) {
                Text(L10n.t("sign_in_google", lang), color = Color.White, fontWeight = FontWeight.SemiBold)
            }
        }
        return
    }

    val tabs = listOf(
        L10n.t("liked_songs", lang),
        L10n.t("playlists", lang),
        L10n.t("albums", lang),
        L10n.t("artists", lang),
        L10n.t("history", lang),
    )

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (!account?.avatar.isNullOrBlank()) {
                CoverArtwork(url = account!!.avatar, size = 34.dp, cornerRadius = 17.dp, imagePx = 96)
                Spacer(Modifier.width(10.dp))
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = L10n.t("tab_library", lang),
                    color = palette.textPrimary,
                    fontSize = 20.sp,
                    fontWeight = FontWeight.Bold,
                )
                account?.name?.takeIf { it.isNotBlank() }?.let {
                    Text(it, color = palette.textSecondary, fontSize = 12.sp)
                }
            }
            IconButton(onClick = { load() }) {
                Icon(Icons.Rounded.Refresh, null, tint = palette.textSecondary)
            }
        }

        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            itemsIndexed(tabs) { idx, label ->
                FilterChip(
                    selected = section == idx,
                    onClick = { section = idx },
                    label = { Text(label) },
                    colors = FilterChipDefaults.filterChipColors(
                        selectedContainerColor = palette.accent,
                        selectedLabelColor = Color.White,
                    ),
                )
            }
        }

        val playable = items.filter { it.playable }
        if (playable.isNotEmpty() && (section == 0 || section == 4)) {
            Row(
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Button(
                    onClick = { controller.playList(playable, 0) },
                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                ) {
                    Icon(Icons.Rounded.PlayArrow, null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(L10n.t("play_all", lang))
                }
                OutlinedButton(onClick = { controller.playList(playable.shuffled(), 0) }) {
                    Icon(Icons.Rounded.Shuffle, null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(L10n.t("shuffle", lang))
                }
            }
        }

        if (loading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = palette.accent)
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 120.dp),
            ) {
                itemsIndexed(items, key = { i, it -> "lib_${section}_${i}_${it.stableId}" }) { _, item ->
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
                                onOpenBrowse(item.title, item.browseId, item.kind.equals("Artist", true) || section == 3)
                            } else if (item.artistId.isNotBlank()) {
                                onOpenBrowse(item.title, item.artistId, true)
                            }
                        },
                        onAddToPlaylist = onAddToPlaylist,
                    )
                }
            }
        }
    }
}
