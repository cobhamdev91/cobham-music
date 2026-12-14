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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.NorthWest
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.CoreBridge
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.core.SearchFilterOption
import com.cobham.music.player.PlayerController
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

@Composable
fun SearchScreen(
    controller: PlayerController,
    lang: AppLanguage,
    onOpenBrowse: (title: String, browseId: String, isArtist: Boolean) -> Unit,
    onAddToPlaylist: (MusicItem) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val cookie by controller.cookie.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    val keyboard = LocalSoftwareKeyboardController.current
    val scope = rememberCoroutineScope()

    var query by remember { mutableStateOf("") }
    var filter by remember { mutableStateOf(SearchFilterOption.SONGS) }
    var suggestions by remember { mutableStateOf<List<String>>(emptyList()) }
    var results by remember { mutableStateOf<List<MusicItem>>(emptyList()) }
    var hasSearched by remember { mutableStateOf(false) }
    var loading by remember { mutableStateOf(false) }

    fun executeSearch(q: String = query, f: SearchFilterOption = filter) {
        val trimmed = q.trim()
        if (trimmed.isEmpty()) return
        keyboard?.hide()
        suggestions = emptyList()
        hasSearched = true
        scope.launch {
            loading = true
            CoreBridge.search(cookie, controller.effectiveLangCode, trimmed, f)
                .onSuccess { results = it }
                .onFailure { controller.showToast(it.message ?: "Search error") }
            loading = false
        }
    }

    LaunchedEffect(query) {
        val trimmed = query.trim()
        if (trimmed.length < 2) {
            suggestions = emptyList()
            return@LaunchedEffect
        }
        delay(240L)
        if (!hasSearched || results.isEmpty()) {
            CoreBridge.searchSuggestions(cookie, controller.effectiveLangCode, trimmed)
                .onSuccess { suggestions = it }
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
    ) {
        OutlinedTextField(
            value = query,
            onValueChange = {
                query = it
                hasSearched = false
            },
            placeholder = { Text(L10n.t("search_placeholder", lang), color = palette.textMuted) },
            leadingIcon = { Icon(Icons.Rounded.Search, null, tint = palette.textSecondary) },
            trailingIcon = {
                if (query.isNotEmpty()) {
                    IconButton(onClick = {
                        query = ""
                        results = emptyList()
                        suggestions = emptyList()
                        hasSearched = false
                    }) {
                        Icon(Icons.Rounded.Close, null, tint = palette.textSecondary)
                    }
                }
            },
            singleLine = true,
            shape = RoundedCornerShape(14.dp),
            colors = OutlinedTextFieldDefaults.colors(
                focusedBorderColor = palette.accent,
                unfocusedBorderColor = palette.border,
                focusedContainerColor = palette.surface,
                unfocusedContainerColor = palette.surface,
                focusedTextColor = palette.textPrimary,
                unfocusedTextColor = palette.textPrimary,
            ),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = { executeSearch() }),
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 12.dp),
        )

        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(SearchFilterOption.entries) { opt ->
                val labelKey = "filter_${opt.raw}"
                FilterChip(
                    selected = filter == opt,
                    onClick = {
                        filter = opt
                        if (query.isNotBlank()) executeSearch(query, opt)
                    },
                    label = { Text(L10n.t(labelKey, lang)) },
                    colors = FilterChipDefaults.filterChipColors(
                        selectedContainerColor = palette.accent,
                        selectedLabelColor = Color.White,
                    ),
                )
            }
        }

        Spacer(Modifier.height(6.dp))

        if (loading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = palette.accent)
            }
        } else if (!hasSearched && suggestions.isNotEmpty()) {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 120.dp),
            ) {
                items(suggestions) { sug ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable {
                                query = sug
                                executeSearch(sug, filter)
                            }
                            .padding(horizontal = 18.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Rounded.Search, null, tint = palette.textMuted)
                        Spacer(Modifier.width(12.dp))
                        Text(sug, color = palette.textPrimary, fontSize = 15.sp, modifier = Modifier.weight(1f))
                        Icon(Icons.Rounded.NorthWest, null, tint = palette.textMuted)
                    }
                }
            }
        } else if (hasSearched && results.isEmpty()) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text(L10n.t("no_results", lang), color = palette.textSecondary)
            }
        } else {
            val playable = results.filter { it.playable }
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(bottom = 120.dp),
            ) {
                itemsIndexed(results, key = { i, it -> "sr_${i}_${it.stableId}" }) { _, item ->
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
