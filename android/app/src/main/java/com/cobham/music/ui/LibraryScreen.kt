package com.cobham.music.ui

import androidx.compose.foundation.background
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
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.CoreBridge
import com.cobham.music.core.IosHorizontalPillRow
import com.cobham.music.core.IosPillChip
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.player.PlayerController
import kotlinx.coroutines.launch

/**
 * Unified Library tab integrating Offline Downloads alongside Liked Songs, Playlists, Albums,
 * Artists, and History (matching iOS LibraryView).
 */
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
    val downloads by controller.downloads.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    val scope = rememberCoroutineScope()

    // 0 = Downloads (always available, even signed out), 1..5 = Liked, Playlists, Albums, Artists, History
    var section by rememberSaveable { mutableIntStateOf(if (cookie.isBlank()) 0 else 1) }
    var items by remember { mutableStateOf<List<MusicItem>>(emptyList()) }
    var loading by remember { mutableStateOf(false) }

    fun load() {
        if (section == 0 || cookie.isBlank()) return
        scope.launch {
            loading = true
            val res = when (section) {
                1 -> CoreBridge.likedSongs(cookie, controller.effectiveLangCode)
                2 -> CoreBridge.libraryPlaylists(cookie, controller.effectiveLangCode)
                3 -> CoreBridge.libraryAlbums(cookie, controller.effectiveLangCode)
                4 -> CoreBridge.libraryArtists(cookie, controller.effectiveLangCode)
                else -> CoreBridge.history(cookie, controller.effectiveLangCode)
            }
            res.onSuccess { items = it }
            loading = false
        }
    }

    LaunchedEffect(cookie, section, lang) {
        if (section > 0 && cookie.isNotBlank()) load() else items = emptyList()
    }

    val dlLabel = if (downloads.isNotEmpty()) {
        "${L10n.t("tab_downloads", lang)} (${downloads.size})"
    } else {
        L10n.t("tab_downloads", lang)
    }
    val tabs = listOf(
        dlLabel,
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
                .padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = L10n.t("tab_library", lang),
                color = palette.textPrimary,
                fontSize = 28.sp,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.weight(1f),
            )
            if (section > 0 && cookie.isNotBlank()) {
                IconButton(onClick = { load() }) {
                    Icon(Icons.Rounded.Refresh, null, tint = palette.textSecondary)
                }
            }
            if (!account?.avatar.isNullOrBlank()) {
                CoverArtwork(url = account!!.avatar, size = 32.dp, cornerRadius = 16.dp, imagePx = 96)
            }
        }

        IosHorizontalPillRow {
            tabs.forEachIndexed { idx, label ->
                IosPillChip(
                    label = label,
                    selected = section == idx,
                    onClick = { section = idx },
                )
            }
        }

        if (section == 0) {
            Box(modifier = Modifier.weight(1f)) {
                DownloadsScreen(controller = controller, lang = lang, showHeader = false)
            }
        } else if (cookie.isBlank()) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .padding(32.dp),
                verticalArrangement = Arrangement.Center,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Icon(
                    imageVector = Icons.Rounded.AccountCircle,
                    contentDescription = null,
                    tint = palette.accent,
                    modifier = Modifier.size(58.dp),
                )
                Spacer(Modifier.height(12.dp))
                Text(
                    text = L10n.t("sign_in_prompt", lang),
                    color = palette.textSecondary,
                    fontSize = 14.sp,
                    textAlign = TextAlign.Center,
                )
                Spacer(Modifier.height(18.dp))
                Button(
                    onClick = onRequestSignIn,
                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                    shape = RoundedCornerShape(12.dp),
                ) {
                    Text(L10n.t("sign_in_google", lang), color = Color.White, fontWeight = FontWeight.SemiBold)
                }
            }
        } else {
            val playable = items.filter { it.playable }
            if (playable.isNotEmpty() && (section == 1 || section == 5)) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 10.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Button(
                        onClick = { controller.playList(playable, 0, tabs[section]) },
                        colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.weight(1f),
                    ) {
                        Icon(Icons.Rounded.PlayArrow, null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(4.dp))
                        Text(L10n.t("play_all", lang), color = Color.White, fontWeight = FontWeight.SemiBold)
                    }
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(40.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(Color.White.copy(alpha = 0.11f))
                            .clickable { controller.playList(playable.shuffled(), 0, tabs[section]) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Rounded.Shuffle, null, tint = Color.White, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(6.dp))
                            Text(L10n.t("shuffle", lang), color = Color.White, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                        }
                    }
                }
            } else {
                Spacer(Modifier.height(6.dp))
            }

            if (loading) {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator(color = palette.accent, strokeWidth = 2.5.dp)
                }
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(bottom = 24.dp),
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
                                    controller.playList(playable, idx, tabs[section])
                                } else if (item.browseId.isNotBlank()) {
                                    onOpenBrowse(item.title, item.browseId, item.kind.equals("Artist", true) || section == 4)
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
}
