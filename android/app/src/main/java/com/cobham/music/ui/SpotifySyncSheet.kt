package com.cobham.music.ui

import android.annotation.SuppressLint
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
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
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.LibraryAdd
import androidx.compose.material.icons.rounded.Link
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.CoreBridge
import com.cobham.music.core.IosGroupedCard
import com.cobham.music.core.IosRowDivider
import com.cobham.music.core.IosSectionHeader
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.SpotifyCollection
import com.cobham.music.core.SpotifyProfile
import com.cobham.music.player.PlayerController
import kotlinx.coroutines.launch

private val SpotifyGreen = Color(0xFF1DB954)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SpotifySyncSheet(
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val spotifyCred by controller.spotifyCred.collectAsState()
    val ytmCookie by controller.cookie.collectAsState()
    val scope = rememberCoroutineScope()

    var showWebLogin by remember { mutableStateOf(false) }
    var profile by remember { mutableStateOf<SpotifyProfile?>(null) }
    var playlists by remember { mutableStateOf<List<SpotifyCollection>>(emptyList()) }
    var loadingAccount by remember { mutableStateOf(false) }
    var linkInput by remember { mutableStateOf("") }
    var syncing by remember { mutableStateOf(false) }
    var statusMessage by remember { mutableStateOf<String?>(null) }

    fun loadSpotifyAccount(cred: String) {
        if (cred.isBlank()) {
            profile = null
            playlists = emptyList()
            return
        }
        scope.launch {
            loadingAccount = true
            statusMessage = null
            CoreBridge.spotifyProfile(cred)
                .onSuccess { p ->
                    profile = p
                    CoreBridge.spotifyPlaylists(cred).onSuccess { pls ->
                        playlists = pls
                    }
                }
                .onFailure { err ->
                    profile = null
                    playlists = emptyList()
                    statusMessage = err.message
                }
            loadingAccount = false
        }
    }

    fun runImportAndSync(targetUrlOrId: String, saveToYtm: Boolean) {
        if (targetUrlOrId.isBlank() || syncing) return
        if (saveToYtm && ytmCookie.isBlank()) {
            statusMessage = L10n.t("not_signed_in", lang)
            return
        }
        scope.launch {
            syncing = true
            statusMessage = L10n.t("spotify_syncing", lang)
            CoreBridge.spotifyImport(targetUrlOrId, spotifyCred)
                .onSuccess { imported ->
                    CoreBridge.spotifySync(
                        ytmCookie = ytmCookie,
                        lang = controller.effectiveLangCode,
                        playlistTitle = imported.title,
                        tracks = imported.tracks,
                        saveToPlaylist = saveToYtm,
                    ).onSuccess { res ->
                        if (res.items.isNotEmpty()) {
                            controller.playList(res.items, 0, imported.title)
                        }
                        val msg = if (saveToYtm && res.playlistId.isNotBlank()) {
                            "✓ ${imported.title}: ${res.matchedCount}/${res.totalCount} → YouTube Music"
                        } else {
                            "✓ ${imported.title}: ${res.matchedCount}/${res.totalCount}"
                        }
                        statusMessage = msg
                        controller.showToast(msg)
                    }.onFailure { err ->
                        statusMessage = err.message ?: "Sync failed"
                    }
                }
                .onFailure { err ->
                    statusMessage = err.message ?: "Import failed"
                }
            syncing = false
        }
    }

    LaunchedEffect(spotifyCred) {
        if (spotifyCred.isNotBlank()) {
            loadSpotifyAccount(spotifyCred)
        }
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.bg,
        contentColor = palette.textPrimary,
    ) {
        Column(modifier = Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp, vertical = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Rounded.Sync, null, tint = SpotifyGreen)
                Spacer(Modifier.width(10.dp))
                Text(
                    text = L10n.t("spotify_sync", lang),
                    color = palette.textPrimary,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Bold,
                    modifier = Modifier.weight(1f),
                )
                IconButton(onClick = onDismiss) {
                    Icon(Icons.Rounded.Close, null, tint = palette.textSecondary)
                }
            }

            if (syncing) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 18.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(18.dp), strokeWidth = 2.dp, color = SpotifyGreen)
                    Spacer(Modifier.width(10.dp))
                    Text(statusMessage ?: L10n.t("spotify_syncing", lang), color = SpotifyGreen, fontSize = 13.sp)
                }
            } else if (!statusMessage.isNullOrBlank()) {
                Text(
                    text = statusMessage!!,
                    color = if (statusMessage!!.startsWith("✓")) SpotifyGreen else Color(0xFFFF6B6B),
                    fontSize = 13.sp,
                    modifier = Modifier.padding(horizontal = 18.dp, vertical = 6.dp),
                )
            }

            LazyColumn(
                modifier = Modifier.fillMaxWidth(),
                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                // 1. Spotify Account Connection
                item(key = "sp_account") {
                    IosGroupedCard {
                        Column(modifier = Modifier.padding(14.dp)) {
                            if (loadingAccount) {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    CircularProgressIndicator(modifier = Modifier.size(18.dp), strokeWidth = 2.dp, color = SpotifyGreen)
                                    Spacer(Modifier.width(10.dp))
                                    Text(L10n.t("loading", lang), color = palette.textSecondary, fontSize = 14.sp)
                                }
                            } else if (profile != null) {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    if (profile!!.avatar.isNotBlank()) {
                                        CoverArtwork(url = profile!!.avatar, size = 42.dp, cornerRadius = 21.dp, imagePx = 128)
                                        Spacer(Modifier.width(12.dp))
                                    }
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(profile!!.name, color = palette.textPrimary, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                                        Text(
                                            text = profile!!.email.ifBlank { L10n.t("spotify_connected", lang) },
                                            color = SpotifyGreen,
                                            fontSize = 12.sp,
                                        )
                                    }
                                    OutlinedButton(onClick = {
                                        controller.setSpotifyCred("")
                                        profile = null
                                        playlists = emptyList()
                                    }) {
                                        Text(L10n.t("sign_out", lang), fontSize = 12.sp)
                                    }
                                }
                            } else {
                                Button(
                                    onClick = { showWebLogin = true },
                                    colors = ButtonDefaults.buttonColors(containerColor = SpotifyGreen),
                                    shape = RoundedCornerShape(12.dp),
                                    modifier = Modifier.fillMaxWidth(),
                                ) {
                                    Text(
                                        L10n.t("spotify_connect", lang),
                                        color = Color.Black,
                                        fontWeight = FontWeight.Bold,
                                    )
                                }
                            }
                        }
                    }
                }

                // 2. Quick Public Link Import (Zero Login)
                item(key = "sp_link_import") {
                    Column {
                        IosSectionHeader(title = L10n.t("spotify_paste_link", lang))
                        IosGroupedCard {
                            Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                OutlinedTextField(
                                    value = linkInput,
                                    onValueChange = { linkInput = it },
                                    placeholder = { Text(L10n.t("spotify_link_placeholder", lang), fontSize = 13.sp) },
                                    leadingIcon = { Icon(Icons.Rounded.Link, null, tint = SpotifyGreen) },
                                    singleLine = true,
                                    shape = RoundedCornerShape(12.dp),
                                    colors = OutlinedTextFieldDefaults.colors(
                                        focusedBorderColor = SpotifyGreen,
                                        unfocusedBorderColor = palette.border,
                                        focusedTextColor = palette.textPrimary,
                                        unfocusedTextColor = palette.textPrimary,
                                    ),
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Button(
                                        enabled = linkInput.isNotBlank() && !syncing,
                                        onClick = { runImportAndSync(linkInput.trim(), saveToYtm = false) },
                                        colors = ButtonDefaults.buttonColors(containerColor = SpotifyGreen),
                                        shape = RoundedCornerShape(10.dp),
                                        modifier = Modifier.weight(1f),
                                    ) {
                                        Icon(Icons.Rounded.PlayArrow, null, tint = Color.Black, modifier = Modifier.size(18.dp))
                                        Spacer(Modifier.width(4.dp))
                                        Text(L10n.t("spotify_import_play", lang), color = Color.Black, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                                    }
                                    OutlinedButton(
                                        enabled = linkInput.isNotBlank() && !syncing && controller.isSignedIn,
                                        onClick = { runImportAndSync(linkInput.trim(), saveToYtm = true) },
                                        shape = RoundedCornerShape(10.dp),
                                        modifier = Modifier.weight(1f),
                                    ) {
                                        Icon(Icons.Rounded.LibraryAdd, null, modifier = Modifier.size(16.dp))
                                        Spacer(Modifier.width(4.dp))
                                        Text(L10n.t("spotify_import_save", lang), fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    }
                                }
                            }
                        }
                    }
                }

                // 3. Connected Spotify User Playlists
                if (playlists.isNotEmpty()) {
                    item(key = "sp_pls_hdr") {
                        IosSectionHeader(title = L10n.t("spotify_your_playlists", lang))
                    }
                    item(key = "sp_pls_card") {
                        IosGroupedCard {
                            playlists.forEachIndexed { idx, pl ->
                                val target = if (pl.kind == "liked") "liked" else "spotify:playlist:${pl.id}"
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clickable(enabled = !syncing) { runImportAndSync(target, saveToYtm = false) }
                                        .padding(horizontal = 12.dp, vertical = 10.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    CoverArtwork(url = pl.cover, size = 44.dp, cornerRadius = 8.dp, imagePx = 160)
                                    Spacer(Modifier.width(12.dp))
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = pl.title,
                                            color = palette.textPrimary,
                                            fontSize = 14.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                        Text(
                                            text = "${pl.trackCount} tracks${if (pl.owner.isNotBlank()) " • ${pl.owner}" else ""}",
                                            color = palette.textSecondary,
                                            fontSize = 12.sp,
                                            maxLines = 1,
                                        )
                                    }
                                    IconButton(
                                        enabled = !syncing,
                                        onClick = { runImportAndSync(target, saveToYtm = false) },
                                    ) {
                                        Icon(Icons.Rounded.PlayArrow, null, tint = SpotifyGreen)
                                    }
                                    if (controller.isSignedIn) {
                                        IconButton(
                                            enabled = !syncing,
                                            onClick = { runImportAndSync(target, saveToYtm = true) },
                                        ) {
                                            Icon(Icons.Rounded.LibraryAdd, null, tint = palette.accent, modifier = Modifier.size(20.dp))
                                        }
                                    }
                                }
                                if (idx < playlists.lastIndex) {
                                    IosRowDivider()
                                }
                            }
                        }
                    }
                }

                item(key = "sp_bottom") { Spacer(Modifier.height(24.dp)) }
            }
        }
    }

    if (showWebLogin) {
        SpotifySignInDialog(
            lang = lang,
            onCaptured = { spDc ->
                showWebLogin = false
                controller.setSpotifyCred(spDc)
                loadSpotifyAccount(spDc)
            },
            onDismiss = { showWebLogin = false },
        )
    }
}

@SuppressLint("SetJavaScriptEnabled")
@Composable
private fun SpotifySignInDialog(
    lang: AppLanguage,
    onCaptured: (String) -> Unit,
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
                        text = L10n.t("spotify_sign_in_title", lang),
                        color = palette.textPrimary,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 16.sp,
                    )
                    Text(
                        text = L10n.t("spotify_sign_in_hint", lang),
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
                    CookieManager.getInstance().setAcceptCookie(true)
                    WebView(ctx).apply {
                        settings.javaScriptEnabled = true
                        settings.domStorageEnabled = true
                        settings.userAgentString =
                            "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Mobile Safari/537.36"
                        CookieManager.getInstance().setAcceptThirdPartyCookies(this, true)
                        webChromeClient = WebChromeClient()
                        webViewClient = object : WebViewClient() {
                            override fun onPageFinished(view: WebView?, url: String?) {
                                super.onPageFinished(view, url)
                                if (captured) return
                                val cm = CookieManager.getInstance()
                                cm.flush()
                                val spCookie = cm.getCookie("https://open.spotify.com") ?: ""
                                if (spCookie.contains("sp_dc=")) {
                                    captured = true
                                    onCaptured(spCookie)
                                }
                            }
                        }
                        loadUrl("https://accounts.spotify.com/login?continue=https%3A%2F%2Fopen.spotify.com%2F")
                    }
                },
            )
        }
    }
}
