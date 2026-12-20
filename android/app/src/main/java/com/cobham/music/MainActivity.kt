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
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Explore
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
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
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.AppUpdater
import com.cobham.music.core.AppearanceMode
import com.cobham.music.core.CobhamMusicTheme
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.MusicItem
import com.cobham.music.core.UpdateState
import com.cobham.music.player.PlayerController
import com.cobham.music.ui.AddToPlaylistDialog
import com.cobham.music.ui.AudioEffectsSheet
import com.cobham.music.ui.BrowseOverlayScreen
import com.cobham.music.ui.ExploreScreen
import com.cobham.music.ui.GoogleSignInDialog
import com.cobham.music.ui.HomeScreen
import com.cobham.music.ui.LibraryScreen
import com.cobham.music.ui.MiniPlayerBar
import com.cobham.music.ui.NowPlayingScreen
import com.cobham.music.ui.SearchScreen
import com.cobham.music.ui.SeasonalAtmosphereOverlay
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
    val themePresetId by controller.themePresetId.collectAsState()
    val appearanceMode by controller.appearanceMode.collectAsState()
    val dynamicCoverAccent by controller.dynamicCoverAccent.collectAsState()
    val dynamicAccentArgb by controller.dynamicAccentArgb.collectAsState()
    val activeOccasionResult by controller.activeOccasionResult.collectAsState()
    val effectIntensity by controller.effectIntensity.collectAsState()
    val lang by controller.language.collectAsState()
    val currentItem by controller.currentItem.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val toastMsg by controller.toastMessage.collectAsState()
    val updateState by AppUpdater.state.collectAsState()

    val systemDark = isSystemInDarkTheme()
    val resolvedIsLight = when (appearanceMode) {
        AppearanceMode.LIGHT -> true
        AppearanceMode.DARK -> false
        AppearanceMode.SYSTEM -> !systemDark
    }
    val activePreset = remember(themePresetId) { controller.activeThemePreset(themePresetId) }
    val resolvedAccentOverride: Color? = when {
        dynamicCoverAccent && dynamicAccentArgb != null -> Color(dynamicAccentArgb!!)
        dynamicCoverAccent -> null
        else -> accent.primary
    }

    LaunchedEffect(resolvedIsLight) {
        val act = context as? ComponentActivity ?: return@LaunchedEffect
        val style = if (resolvedIsLight) {
            SystemBarStyle.light(AndroidColor.TRANSPARENT, AndroidColor.TRANSPARENT)
        } else {
            SystemBarStyle.dark(AndroidColor.TRANSPARENT)
        }
        act.enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
    }

    LaunchedEffect(Unit) {
        AppUpdater.checkForUpdate(silent = true)
    }

    var selectedTab by rememberSaveable { mutableIntStateOf(0) }
    var showNowPlaying by remember { mutableStateOf(false) }
    var showAudioEffects by remember { mutableStateOf(false) }
    var showSignIn by remember { mutableStateOf(false) }
    var signInFreshSession by remember { mutableStateOf(false) }
    var playlistTarget by remember { mutableStateOf<MusicItem?>(null) }
    val browseStack = remember { mutableStateListOf<BrowseRoute>() }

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
            NavTab("explore", Icons.Rounded.Explore),
            NavTab("tab_library", Icons.Rounded.LibraryMusic),
            NavTab("tab_settings", Icons.Rounded.Settings),
        )
    }

    CobhamMusicTheme(
        backgroundStyle = bgStyle,
        accentPreset = accent,
        themePreset = activePreset,
        isLight = resolvedIsLight,
        accentOverride = resolvedAccentOverride,
    ) {
        val palette = LocalCobhamPalette.current

        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(palette.bg),
        ) {
            // Deterministic iOS-style VStack: Viewport -> MiniPlayerBar -> IosTabBar (zero overlap)
            Column(modifier = Modifier.fillMaxSize()) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .statusBarsPadding()
                        .captionBarPadding(),
                ) {
                    val avail = updateState as? UpdateState.Available
                    if (avail != null) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .background(palette.accentSoft)
                                .clickable { AppUpdater.downloadAndInstall(context, avail.info) }
                                .padding(horizontal = 14.dp, vertical = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(Icons.Rounded.SystemUpdate, null, tint = palette.accent, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(8.dp))
                            Text(
                                text = "${L10n.t("update_available", lang)} v${avail.info.versionName} (${avail.info.versionCode}) — ${L10n.t("update_now", lang)}",
                                color = palette.textPrimary,
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f),
                            )
                            IconButton(
                                onClick = { AppUpdater.dismissBanner() },
                                modifier = Modifier.size(26.dp),
                            ) {
                                Icon(Icons.Rounded.Close, null, tint = palette.textSecondary, modifier = Modifier.size(16.dp))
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
                                2 -> ExploreScreen(
                                    controller = controller,
                                    lang = lang,
                                    onOpenBrowse = openBrowse,
                                    onAddToPlaylist = { playlistTarget = it },
                                )
                                3 -> LibraryScreen(
                                    controller = controller,
                                    lang = lang,
                                    onRequestSignIn = {
                                        signInFreshSession = false
                                        showSignIn = true
                                    },
                                    onOpenBrowse = openBrowse,
                                    onAddToPlaylist = { playlistTarget = it },
                                )
                                else -> SettingsScreen(
                                    controller = controller,
                                    lang = lang,
                                    onRequestSignIn = {
                                        signInFreshSession = false
                                        showSignIn = true
                                    },
                                    onRequestAddAccount = {
                                        signInFreshSession = true
                                        showSignIn = true
                                    },
                                    onOpenEffects = { showAudioEffects = true },
                                )
                            }
                        }
                    }
                }

                if (currentItem != null) {
                    MiniPlayerBar(
                        controller = controller,
                        onOpenNowPlaying = { showNowPlaying = true },
                    )
                }

                IosTabBar(
                    tabs = tabs,
                    selectedIndex = selectedTab,
                    downloadsCount = downloads.size,
                    lang = lang,
                    onSelect = { idx ->
                        selectedTab = idx
                        browseStack.clear()
                    },
                )
            }

            // Non-interactive Seasonal, Holiday & Birthday Atmosphere Overlay
            SeasonalAtmosphereOverlay(
                occasion = activeOccasionResult.occasion,
                intensity = effectIntensity,
            )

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
                        color = palette.textPrimary,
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
                    freshSession = signInFreshSession,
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

/**
 * Clean translucent iOS-style bottom tab bar matching iOS MobileTabBar in ContentView.swift.
 * No bulky Material 3 pill indicator and zero label truncation ("Downloads" fits cleanly on all widths).
 */
@Composable
private fun IosTabBar(
    tabs: List<NavTab>,
    selectedIndex: Int,
    downloadsCount: Int,
    lang: AppLanguage,
    onSelect: (Int) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(palette.bg.copy(alpha = 0.96f))
            .navigationBarsPadding(),
    ) {
        HorizontalDivider(thickness = 0.5.dp, color = palette.border)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 5.dp, bottom = 4.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            tabs.forEachIndexed { index, tab ->
                val active = index == selectedIndex
                val tint = if (active) palette.accent else palette.textSecondary
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                            onClick = { onSelect(index) },
                        )
                        .padding(horizontal = 0.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Box(contentAlignment = Alignment.TopEnd) {
                        Icon(
                            imageVector = tab.icon,
                            contentDescription = L10n.t(tab.labelKey, lang),
                            tint = tint,
                            modifier = Modifier.size(20.dp),
                        )
                        if (index == 3 && downloadsCount > 0) {
                            Box(
                                modifier = Modifier
                                    .offset(x = 8.dp, y = (-4).dp)
                                    .clip(CircleShape)
                                    .background(palette.accent)
                                    .padding(horizontal = 4.dp, vertical = 0.5.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = "${minOf(downloadsCount, 99)}",
                                    color = Color.White,
                                    fontSize = 9.sp,
                                    fontWeight = FontWeight.Bold,
                                )
                            }
                        }
                    }
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = L10n.t(tab.labelKey, lang),
                        color = tint,
                        fontSize = 10.sp,
                        letterSpacing = (-0.2).sp,
                        fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                        maxLines = 1,
                        softWrap = false,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}
