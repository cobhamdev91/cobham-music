package com.cobham.music

import android.Manifest
import android.content.pm.PackageManager
import android.graphics.Color as AndroidColor
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import com.cobham.music.core.AppUpdater
import com.cobham.music.core.CobhamMusicTheme
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.core.UpdateState
import com.cobham.music.player.PlayerController
import com.cobham.music.ui.AddToPlaylistDialog
import com.cobham.music.ui.AudioEffectsSheet
import com.cobham.music.ui.BrowseOverlayScreen
import com.cobham.music.ui.DownloadsScreen
import com.cobham.music.ui.GoogleSignInDialog
import com.cobham.music.ui.HomeScreen
import com.cobham.music.ui.LibraryScreen
import com.cobham.music.ui.MiniPlayerBar
import com.cobham.music.ui.NowPlayingScreen
import com.cobham.music.ui.SearchScreen
import com.cobham.music.ui.SettingsScreen

private data class BrowseRoute(
    val title: String,
    val browseId: String,
    val isArtist: Boolean,
)

private data class NavTab(
    val labelKey: String,
    val icon: ImageVector,
)

class MainActivity : ComponentActivity() {

    private val notificationPermissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { /* optional media notification permission */ }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(AndroidColor.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(AndroidColor.TRANSPARENT),
        )
        super.onCreate(savedInstanceState)

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val granted = ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                notificationPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
            }
        }

        val controller = PlayerController.getInstance(applicationContext)
        controller.ensureMediaSessionConnected()

        controller.ensureMediaSessionConnected()
        setContent {
            CobhamRoot(controller = controller)
        }
    }

    override fun onStart() {
        super.onStart()
        PlayerController.getInstance(applicationContext).ensureMediaSessionConnected()
    }
}

@Composable
private fun CobhamRoot(controller: PlayerController) {
    val context = LocalContext.current
    val bgStyle by controller.backgroundStyle.collectAsState()
    val accent by controller.accentPreset.collectAsState()
    val lang by controller.language.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    val toastMsg by controller.toastMessage.collectAsState()
    val updateState by AppUpdater.state.collectAsState()

    LaunchedEffect(Unit) {
        AppUpdater.checkForUpdate(silent = true)
    }

    var selectedTab by remember { mutableIntStateOf(0) }
    var dismissedUpdateBanner by remember { mutableStateOf(false) }
    var showNowPlaying by remember { mutableStateOf(false) }
    var showAudioEffects by remember { mutableStateOf(false) }
    var showSignIn by remember { mutableStateOf(false) }
    var playlistTarget by remember { mutableStateOf<MusicItem?>(null) }
    val browseStack = remember { mutableStateListOf<BrowseRoute>() }

    LaunchedEffect(Unit) {
        AppUpdater.checkForUpdate(silent = true)
    }

    val openBrowse: (String, String, Boolean) -> Unit = { title, id, isArtist ->
        browseStack.add(BrowseRoute(title, id, isArtist))
    }

    BackHandler(enabled = showAudioEffects || showNowPlaying || browseStack.isNotEmpty()) {
        when {
            showAudioEffects -> showAudioEffects = false
            showNowPlaying -> showNowPlaying = false
            browseStack.isNotEmpty() -> browseStack.removeAt(browseStack.lastIndex)
        }
    }

    val tabs = remember {
        listOf(
            NavTab("tab_home", Icons.Rounded.Home),
            NavTab("tab_search", Icons.Rounded.Search),
            NavTab("tab_library", Icons.Rounded.LibraryMusic),
            NavTab("tab_downloads", Icons.Rounded.Download),
            NavTab("tab_settings", Icons.Rounded.Settings),
        )
    }

    CobhamMusicTheme(backgroundStyle = bgStyle, accentPreset = accent) {
        val palette = LocalCobhamPalette.current

        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(palette.bg),
        ) {
            Scaffold(
                containerColor = palette.bg,
                bottomBar = {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(palette.surface)
                            .navigationBarsPadding(),
                    ) {
                        if (currentItem != null) {
                            MiniPlayerBar(
                                controller = controller,
                                onOpenNowPlaying = { showNowPlaying = true },
                            )
                        }
                        NavigationBar(
                            containerColor = palette.surface,
                            contentColor = palette.textPrimary,
                            tonalElevation = 0.dp,
                        ) {
                            tabs.forEachIndexed { index, tab ->
                                NavigationBarItem(
                                    selected = selectedTab == index,
                                    onClick = {
                                        selectedTab = index
                                        browseStack.clear()
                                    },
                                    icon = { Icon(tab.icon, contentDescription = L10n.t(tab.labelKey, lang)) },
                                    label = { Text(L10n.t(tab.labelKey, lang), fontSize = 11.sp, maxLines = 1) },
                                    colors = NavigationBarItemDefaults.colors(
                                        selectedIconColor = palette.accent,
                                        selectedTextColor = palette.accent,
                                        indicatorColor = palette.accentSoft,
                                        unselectedIconColor = palette.textMuted,
                                        unselectedTextColor = palette.textMuted,
                                    ),
                                )
                            }
                        }
                    }
                },
            ) { innerPadding ->
                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .statusBarsPadding()
                        .padding(bottom = innerPadding.calculateBottomPadding()),
                ) {
                    // Subtle in-app Update Available banner
                    val avail = updateState as? UpdateState.Available
                    if (avail != null) {
                        Surface(
                            color = palette.accentSoft,
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { AppUpdater.downloadAndInstall(context, avail.info) },
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Icon(Icons.Rounded.SystemUpdate, null, tint = palette.accent, modifier = Modifier.size(18.dp))
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    text = "${L10n.t("update_available", lang)} v${avail.info.versionName} (${avail.info.versionCode}) — ${L10n.t("update_now", lang)}",
                                    color = palette.textPrimary,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    modifier = Modifier.weight(1f),
                                )
                                IconButton(
                                    onClick = { AppUpdater.dismissBanner() },
                                    modifier = Modifier.size(28.dp),
                                ) {
                                    Icon(Icons.Rounded.Close, null, tint = palette.textSecondary, modifier = Modifier.size(16.dp))
                                }
                            }
                        }
                    }

                    Box(modifier = Modifier.weight(1f)) {
                        val topBrowse = browseStack.lastOrNull()
                        if (topBrowse != null) {
                            BrowseOverlayScreen(
                                title = topBrowse.title,
                                browseId = topBrowse.browseId,
                                isArtist = topBrowse.isArtist,
                                controller = controller,
                                lang = lang,
                                onBack = { browseStack.removeAt(browseStack.lastIndex) },
                                onOpenBrowse = openBrowse,
                                onAddToPlaylist = { playlistTarget = it },
                            )
                        } else {
                            when (selectedTab) {
                                0 -> HomeScreen(
                                    controller = controller,
                                    lang = lang,
                                    onOpenBrowse = openBrowse,
                                    onAddToPlaylist = { playlistTarget = it },
                                )
                                1 -> SearchScreen(
                                    controller = controller,
                                    lang = lang,
                                    onOpenBrowse = openBrowse,
                                    onAddToPlaylist = { playlistTarget = it },
                                )
                                2 -> LibraryScreen(
                                    controller = controller,
                                    lang = lang,
                                    onRequestSignIn = { showSignIn = true },
                                    onOpenBrowse = openBrowse,
                                    onAddToPlaylist = { playlistTarget = it },
                                )
                                3 -> DownloadsScreen(
                                    controller = controller,
                                    lang = lang,
                                )
                                else -> SettingsScreen(
                                    controller = controller,
                                    lang = lang,
                                    onRequestSignIn = { showSignIn = true },
                                    onOpenEffects = { showAudioEffects = true },
                                )
                            }
                        }
                    }
                }
            }

            // Fullscreen Now Playing overlay
            AnimatedVisibility(
                visible = showNowPlaying && currentItem != null,
                enter = slideInVertically(initialOffsetY = { it }),
                exit = slideOutVertically(targetOffsetY = { it }),
            ) {
                NowPlayingScreen(
                    controller = controller,
                    lang = lang,
                    onDismiss = { showNowPlaying = false },
                    onOpenEffects = { showAudioEffects = true },
                    onAddToPlaylist = { playlistTarget = it },
                )
            }

            // Floating Toast pill
            AnimatedVisibility(
                visible = toastMsg != null,
                enter = fadeIn(),
                exit = fadeOut(),
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .statusBarsPadding()
                    .padding(top = 12.dp, start = 20.dp, end = 20.dp),
            ) {
                Surface(
                    color = palette.surfaceElevated,
                    shape = RoundedCornerShape(24.dp),
                    shadowElevation = 6.dp,
                ) {
                    Text(
                        text = toastMsg ?: "",
                        color = Color.White,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Medium,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 9.dp),
                    )
                }
            }

            if (showAudioEffects) {
                AudioEffectsSheet(
                    controller = controller,
                    lang = lang,
                    onDismiss = { showAudioEffects = false },
                )
            }

            if (showSignIn) {
                GoogleSignInDialog(
                    lang = lang,
                    onCookieCaptured = { capturedCookie ->
                        showSignIn = false
                        controller.setCookie(capturedCookie)
                        controller.showToast(L10n.t("signed_in_as", lang))
                    },
                    onDismiss = { showSignIn = false },
                )
            }

            playlistTarget?.let { target ->
                AddToPlaylistDialog(
                    item = target,
                    controller = controller,
                    lang = lang,
                    onDismiss = { playlistTarget = null },
                )
            }
        }
    }
}
