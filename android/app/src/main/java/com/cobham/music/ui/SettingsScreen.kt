package com.cobham.music.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.PowerManager
import android.provider.Settings
import androidx.compose.foundation.Image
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AccountCircle
import androidx.compose.material.icons.rounded.Album
import androidx.compose.material.icons.rounded.Apps
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.BatteryChargingFull
import androidx.compose.material.icons.rounded.Cake
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.ColorLens
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.FastForward
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.HighQuality
import androidx.compose.material.icons.rounded.Key
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Logout
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.PersonAdd
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.Storage
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material.icons.rounded.WbSunny
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.BuildConfig
import com.cobham.music.core.AccentPreset
import com.cobham.music.core.AppIconChoice
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.AppUpdater
import com.cobham.music.core.AppearanceMode
import com.cobham.music.core.AudioQualityOption
import com.cobham.music.core.BackgroundStyle
import com.cobham.music.core.ContentCountry
import com.cobham.music.core.CrashLogger
import com.cobham.music.core.EffectIntensityOption
import com.cobham.music.core.IosGroupedCard
import com.cobham.music.core.IosHorizontalPillRow
import com.cobham.music.core.IosIconBadge
import com.cobham.music.core.IosNavRow
import com.cobham.music.core.IosRowDivider
import com.cobham.music.core.IosSectionHeader
import com.cobham.music.core.IosSegmentedControl
import com.cobham.music.core.IosSelectionSheet
import com.cobham.music.core.IosToggleRow
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.NowPlayingStyleOption
import com.cobham.music.core.OccasionSpec
import com.cobham.music.core.SeasonalHomeIcon
import com.cobham.music.core.SeasonalModeOption
import com.cobham.music.core.ThemePresetSpec
import com.cobham.music.core.UpdateState
import com.cobham.music.core.formatBytes
import com.cobham.music.core.parseHexColor
import com.cobham.music.player.PlayerController
import kotlin.math.roundToInt

private enum class PickerDialog {
    NONE, QUALITY, BACKGROUND, LANGUAGE, COUNTRY, NOW_PLAYING_STYLE, BIRTHDAY_DAY, BIRTHDAY_MONTH
}

@Composable
fun SettingsScreen(
    controller: PlayerController,
    lang: AppLanguage,
    onRequestSignIn: () -> Unit,
    onRequestAddAccount: () -> Unit,
    onOpenEffects: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val context = LocalContext.current
    val cookie by controller.cookie.collectAsState()
    val account by controller.account.collectAsState()
    val savedAccounts by controller.savedAccounts.collectAsState()
    val activeAccountId by controller.activeAccountId.collectAsState()
    val country by controller.country.collectAsState()
    val quality by controller.quality.collectAsState()
    val normalize by controller.normalizeVolume.collectAsState()
    val sponsorBlock by controller.sponsorBlockEnabled.collectAsState()
    val bgStyle by controller.backgroundStyle.collectAsState()
    val accent by controller.accentPreset.collectAsState()
    val themePresetId by controller.themePresetId.collectAsState()
    val appearanceMode by controller.appearanceMode.collectAsState()
    val dynamicCoverAccent by controller.dynamicCoverAccent.collectAsState()
    val nowPlayingStyle by controller.nowPlayingStyle.collectAsState()
    val seasonalMode by controller.seasonalMode.collectAsState()
    val effectIntensity by controller.effectIntensity.collectAsState()
    val birthdayMonth by controller.birthdayMonth.collectAsState()
    val birthdayDay by controller.birthdayDay.collectAsState()
    val activeOccasionResult by controller.activeOccasionResult.collectAsState()
    val downloads by controller.downloads.collectAsState()
    val eq by controller.eqConfig.collectAsState()
    val space by controller.spaceConfig.collectAsState()
    val spotifyCred by controller.spotifyCred.collectAsState()
    val updateState by AppUpdater.state.collectAsState()

    val pm = remember { context.getSystemService(Context.POWER_SERVICE) as? PowerManager }
    var ignoringBattery by remember {
        mutableStateOf(pm?.isIgnoringBatteryOptimizations(context.packageName) == true)
    }
    var crashLog by remember { mutableStateOf(CrashLogger.readLastCrash(context)) }
    var activePicker by remember { mutableStateOf(PickerDialog.NONE) }
    val currentIcon by controller.appIconChoice.collectAsState()
    val seasonalHomeIconAuto by controller.seasonalHomeIconAuto.collectAsState()
    val activeSeasonalHomeIcon by controller.activeSeasonalHomeIcon.collectAsState()
    val logoOccasionId = if (seasonalMode == SeasonalModeOption.OFF) null else activeOccasionResult.occasion?.id
    var showIconPicker by remember { mutableStateOf(false) }
    var showSpotifySheet by remember { mutableStateOf(false) }
    var showPasteCookieDialog by remember { mutableStateOf(false) }
    var cookieDraft by remember { mutableStateOf("") }

    val eqBadge = remember(eq, space, lang) {
        when {
            space.isActive -> L10n.spaceName(space.spaceId, lang)
            eq.enabled -> L10n.eqPresetName(eq.presetId, lang)
            else -> L10n.t("sleep_off", lang)
        }
    }

    val qualityLabel = when (quality) {
        AudioQualityOption.HIGH -> L10n.t("quality_high", lang)
        AudioQualityOption.MEDIUM -> L10n.t("quality_medium", lang)
        AudioQualityOption.LOW -> L10n.t("quality_low", lang)
    }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 28.dp),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        // Large iOS Navigation Title
        item(key = "title") {
            Text(
                text = L10n.t("tab_settings", lang),
                color = palette.textPrimary,
                fontSize = 28.sp,
                fontWeight = FontWeight.Bold,
            )
        }

        // Account Hero Card matching iOS SettingsView.swift
        item(key = "account") {
            IosGroupedCard {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { if (cookie.isBlank()) onRequestSignIn() }
                        .padding(horizontal = 14.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (!account?.avatar.isNullOrBlank()) {
                        CoverArtwork(url = account!!.avatar, size = 46.dp, cornerRadius = 23.dp, imagePx = 128)
                    } else {
                        Icon(
                            imageVector = Icons.Rounded.AccountCircle,
                            contentDescription = null,
                            tint = palette.accent,
                            modifier = Modifier.size(44.dp),
                        )
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = if (cookie.isNotBlank()) {
                                account?.name?.ifBlank { L10n.t("signed_in_as", lang) } ?: L10n.t("signed_in_as", lang)
                            } else {
                                L10n.t("sign_in_google", lang)
                            },
                            color = palette.textPrimary,
                            fontSize = 16.sp,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Spacer(Modifier.height(2.dp))
                        Text(
                            text = if (cookie.isNotBlank()) {
                                account?.handle?.ifBlank { L10n.t("signed_in_as", lang) } ?: L10n.t("signed_in_as", lang)
                            } else {
                                L10n.t("sign_in_prompt", lang)
                            },
                            color = palette.textSecondary,
                            fontSize = 12.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    if (cookie.isBlank()) {
                        Icon(
                            imageVector = Icons.Rounded.ChevronRight,
                            contentDescription = null,
                            tint = palette.textMuted,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
                if (savedAccounts.isNotEmpty()) {
                    IosRowDivider()
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        Text(
                            text = L10n.t("switch_account", lang),
                            color = palette.textPrimary,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Text(
                            text = L10n.t("switch_account_desc", lang),
                            color = palette.textSecondary,
                            fontSize = 11.sp,
                        )
                    }
                    savedAccounts.forEach { saved ->
                        val isActive = saved.id == activeAccountId && cookie.isNotBlank()
                        val displayName = saved.name.ifBlank {
                            saved.handle.ifBlank { L10n.t("signed_in_as", lang) }
                        }
                        val initial = displayName.firstOrNull()?.uppercaseChar()?.toString() ?: "G"
                        IosRowDivider()
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable(enabled = !isActive) {
                                    controller.switchAccount(saved.id)
                                    controller.showToast(L10n.t("account_switched", lang))
                                }
                                .padding(start = 14.dp, end = 6.dp, top = 8.dp, bottom = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            if (saved.avatar.isNotBlank()) {
                                CoverArtwork(url = saved.avatar, size = 34.dp, cornerRadius = 17.dp, imagePx = 96)
                            } else {
                                Box(
                                    modifier = Modifier
                                        .size(34.dp)
                                        .clip(CircleShape)
                                        .background(palette.accentSoft),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = initial,
                                        color = palette.accent,
                                        fontSize = 14.sp,
                                        fontWeight = FontWeight.Bold,
                                    )
                                }
                            }
                            Spacer(Modifier.width(10.dp))
                            Column(modifier = Modifier.weight(1f)) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    Text(
                                        text = displayName,
                                        color = palette.textPrimary,
                                        fontSize = 14.sp,
                                        fontWeight = FontWeight.Medium,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier.weight(1f, fill = false),
                                    )
                                    if (isActive) {
                                        Text(
                                            text = L10n.t("active_account", lang),
                                            color = palette.accent,
                                            fontSize = 10.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            modifier = Modifier
                                                .clip(RoundedCornerShape(6.dp))
                                                .background(palette.accentSoft)
                                                .padding(horizontal = 6.dp, vertical = 2.dp),
                                        )
                                    }
                                }
                                if (saved.handle.isNotBlank()) {
                                    Text(
                                        text = saved.handle,
                                        color = palette.textSecondary,
                                        fontSize = 11.sp,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                            Spacer(Modifier.width(6.dp))
                            if (isActive) {
                                Icon(
                                    imageVector = Icons.Rounded.CheckCircle,
                                    contentDescription = L10n.t("active_account", lang),
                                    tint = palette.accent,
                                    modifier = Modifier
                                        .padding(horizontal = 6.dp)
                                        .size(18.dp),
                                )
                            } else {
                                Text(
                                    text = L10n.t("switch_btn", lang),
                                    color = palette.accent,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(8.dp))
                                        .background(palette.accentSoft)
                                        .clickable {
                                            controller.switchAccount(saved.id)
                                            controller.showToast(L10n.t("account_switched", lang))
                                        }
                                        .padding(horizontal = 10.dp, vertical = 5.dp),
                                )
                            }
                            IconButton(
                                onClick = { controller.removeAccount(saved.id) },
                                modifier = Modifier.size(34.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.DeleteOutline,
                                    contentDescription = L10n.t("remove_account", lang),
                                    tint = palette.textMuted,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }
                }
                IosRowDivider()
                IosNavRow(
                    icon = Icons.Rounded.PersonAdd,
                    title = L10n.t("add_account", lang),
                    iconTint = palette.accent,
                    onClick = onRequestAddAccount,
                )
                IosRowDivider()
                IosNavRow(
                    icon = Icons.Rounded.Key,
                    title = L10n.t("paste_cookies", lang),
                    iconTint = palette.textSecondary,
                    onClick = {
                        cookieDraft = ""
                        showPasteCookieDialog = true
                    },
                )
                if (cookie.isNotBlank()) {
                    IosRowDivider()
                    IosNavRow(
                        icon = Icons.Rounded.Logout,
                        title = L10n.t("sign_out", lang),
                        iconTint = Color(0xFFFF5A5F),
                        showChevron = false,
                        onClick = { controller.signOut() },
                    )
                }
                IosRowDivider()
                IosNavRow(
                    icon = Icons.Rounded.Sync,
                    title = L10n.t("spotify_sync", lang),
                    value = if (spotifyCred.isNotBlank()) L10n.t("spotify_connected", lang) else null,
                    valueColor = Color(0xFF1DB954),
                    iconTint = Color(0xFF1DB954),
                    onClick = { showSpotifySheet = true },
                )
            }
        }

        // Section: Listening (Playback, EQ, Quality, Battery)
        item(key = "listening") {
            Column {
                IosSectionHeader(title = L10n.t("settings_playback", lang))
                IosGroupedCard {
                    IosNavRow(
                        icon = Icons.Rounded.Equalizer,
                        title = L10n.t("audio_effects", lang),
                        value = eqBadge,
                        valueColor = if (eq.enabled || space.isActive) palette.accent else palette.textSecondary,
                        onClick = onOpenEffects,
                    )
                    IosRowDivider()
                    IosNavRow(
                        icon = Icons.Rounded.HighQuality,
                        title = L10n.t("audio_quality", lang),
                        value = qualityLabel,
                        onClick = { activePicker = PickerDialog.QUALITY },
                    )
                    IosRowDivider()
                    IosToggleRow(
                        icon = Icons.Rounded.GraphicEq,
                        title = L10n.t("normalize_volume", lang),
                        checked = normalize,
                        onCheckedChange = { controller.setNormalizeVolume(it) },
                    )
                    IosRowDivider()
                    IosToggleRow(
                        icon = Icons.Rounded.FastForward,
                        title = L10n.t("sponsorblock", lang),
                        checked = sponsorBlock,
                        onCheckedChange = { controller.setSponsorBlockEnabled(it) },
                    )
                    IosRowDivider()
                    IosNavRow(
                        icon = Icons.Rounded.BatteryChargingFull,
                        title = L10n.t("battery_opt_title", lang),
                        value = if (ignoringBattery) "OK ✓" else L10n.t("battery_opt_allow", lang),
                        valueColor = if (ignoringBattery) Color(0xFF29CC85) else palette.accent,
                        iconTint = if (ignoringBattery) Color(0xFF29CC85) else palette.accent,
                        showChevron = !ignoringBattery,
                        onClick = {
                            if (!ignoringBattery) {
                                val intent = Intent(
                                    Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
                                    Uri.parse("package:${context.packageName}"),
                                )
                                val fallback = Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)
                                runCatching { context.startActivity(intent) }
                                    .onFailure { runCatching { context.startActivity(fallback) } }
                                ignoringBattery = pm?.isIgnoringBatteryOptimizations(context.packageName) == true
                            }
                        },
                    )
                }
            }
        }

        // Section: Appearance (14 Theme Presets, Light/Dark/System, Dynamic Cover Accent, Vinyl/Fullbleed/LyricGlow)
        item(key = "appearance") {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                IosSectionHeader(title = L10n.t("settings_appearance", lang))

                // Visual horizontal gallery of all 14 cross-platform theme presets
                Text(
                    text = L10n.t("theme_presets", lang),
                    color = palette.textSecondary,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.padding(horizontal = 4.dp),
                )
                LazyRow(
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    contentPadding = PaddingValues(horizontal = 2.dp),
                ) {
                    items(controller.themeCatalog.presets, key = { it.id }) { preset ->
                        ThemePresetCard(
                            preset = preset,
                            selected = themePresetId == preset.id,
                            lang = lang,
                            onClick = { controller.applyThemePreset(preset) },
                        )
                    }
                }

                IosGroupedCard {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        IosIconBadge(icon = Icons.Rounded.DarkMode, tint = palette.accent)
                        Spacer(Modifier.width(12.dp))
                        Text(
                            text = L10n.t("appearance_mode", lang),
                            color = palette.textPrimary,
                            fontSize = 15.sp,
                            fontWeight = FontWeight.Medium,
                            modifier = Modifier.weight(1f),
                        )
                        IosSegmentedControl(
                            options = listOf(
                                L10n.t("appearance_system", lang),
                                L10n.t("appearance_dark", lang),
                                L10n.t("appearance_light", lang),
                            ),
                            selectedIndex = AppearanceMode.entries.indexOf(appearanceMode).coerceAtLeast(0),
                            onSelect = { idx -> controller.setAppearanceMode(AppearanceMode.entries[idx]) },
                        )
                    }
                    IosRowDivider()
                    IosToggleRow(
                        icon = Icons.Rounded.AutoAwesome,
                        title = L10n.t("dynamic_cover_accent", lang),
                        checked = dynamicCoverAccent,
                        onCheckedChange = { controller.setDynamicCoverAccent(it) },
                    )
                    IosRowDivider()
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        IosIconBadge(icon = Icons.Rounded.ColorLens, tint = palette.accent)
                        Spacer(Modifier.width(12.dp))
                        Text(
                            text = L10n.t("accent_color", lang),
                            color = palette.textPrimary,
                            fontSize = 15.sp,
                            fontWeight = FontWeight.Medium,
                            modifier = Modifier.weight(1f),
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            AccentPreset.entries.forEach { preset ->
                                val selected = !dynamicCoverAccent && accent == preset
                                Box(
                                    modifier = Modifier
                                        .size(22.dp)
                                        .clip(CircleShape)
                                        .background(preset.primary)
                                        .border(
                                            width = if (selected) 2.dp else 0.dp,
                                            color = if (selected) palette.textPrimary else Color.Transparent,
                                            shape = CircleShape,
                                        )
                                        .clickable { controller.setAccentPreset(preset) },
                                )
                            }
                        }
                    }
                    IosRowDivider()
                    val npStyleLabel = when (nowPlayingStyle) {
                        NowPlayingStyleOption.CAROUSEL -> L10n.t("np_carousel", lang)
                        NowPlayingStyleOption.VINYL -> L10n.t("np_vinyl", lang)
                        NowPlayingStyleOption.FULLBLEED -> L10n.t("np_fullbleed", lang)
                        NowPlayingStyleOption.LYRICS_FOCUS -> L10n.t("np_lyrics_focus", lang)
                    }
                    IosNavRow(
                        icon = Icons.Rounded.Album,
                        title = L10n.t("now_playing_style", lang),
                        value = npStyleLabel,
                        onClick = { activePicker = PickerDialog.NOW_PLAYING_STYLE },
                    )
                    IosRowDivider()
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { showIconPicker = true }
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CobhamBrandLogo(
                            choice = currentIcon,
                            occasionId = logoOccasionId,
                            size = 30.dp,
                            cornerRadius = 8.dp,
                        )
                        Spacer(Modifier.width(12.dp))
                        Text(
                            text = L10n.t("app_icon", lang),
                            color = palette.textPrimary,
                            fontSize = 15.sp,
                            fontWeight = FontWeight.Medium,
                            modifier = Modifier.weight(1f),
                        )
                        Text(
                            text = L10n.appIconName(currentIcon, lang),
                            color = palette.textSecondary,
                            fontSize = 13.sp,
                            maxLines = 1,
                        )
                        Spacer(Modifier.width(4.dp))
                        Icon(
                            imageVector = Icons.Rounded.ChevronRight,
                            contentDescription = null,
                            tint = palette.textMuted,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        }

        // Section: Seasonal, Holiday & Birthday Atmosphere Engine
        item(key = "seasonal") {
            val birthdayEnabled = birthdayMonth in 1..12 && birthdayDay in 1..31
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                IosSectionHeader(title = L10n.t("seasonal_title", lang))
                IosGroupedCard {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        IosIconBadge(icon = Icons.Rounded.AutoAwesome, tint = Color(0xFFF59E0B))
                        Spacer(Modifier.width(12.dp))
                        Text(
                            text = L10n.t("seasonal_mode", lang),
                            color = palette.textPrimary,
                            fontSize = 15.sp,
                            fontWeight = FontWeight.Medium,
                            modifier = Modifier.weight(1f),
                        )
                        IosSegmentedControl(
                            options = listOf(
                                L10n.t("seasonal_auto", lang),
                                L10n.t("seasonal_manual", lang),
                                L10n.t("seasonal_off", lang),
                            ),
                            selectedIndex = SeasonalModeOption.entries.indexOf(seasonalMode).coerceAtLeast(0),
                            onSelect = { idx -> controller.setSeasonalMode(SeasonalModeOption.entries[idx]) },
                        )
                    }
                    IosRowDivider()
                    val lunar = activeOccasionResult.lunar
                    IosNavRow(
                        icon = Icons.Rounded.NightsStay,
                        title = L10n.t("lunar_today", lang),
                        value = "${lunar.day}/${lunar.month}${if (lunar.isLeap) "*" else ""} ÂL",
                        valueColor = palette.accent,
                        showChevron = false,
                        onClick = {},
                    )

                    if (seasonalMode != SeasonalModeOption.OFF && controller.occasionCatalog.isNotEmpty()) {
                        IosRowDivider()
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Text(
                                text = L10n.t("seasonal_preview", lang),
                                color = palette.textSecondary,
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                                modifier = Modifier.padding(horizontal = 14.dp),
                            )
                            IosHorizontalPillRow(horizontalPaddingDp = 14) {
                                controller.occasionCatalog.forEach { occ ->
                                    val active = activeOccasionResult.occasion?.id == occ.id
                                    val tint = parseHexColor(occ.accentTintHex, palette.accent)
                                    Box(
                                        modifier = Modifier
                                            .clip(RoundedCornerShape(99.dp))
                                            .background(if (active) tint else palette.card)
                                            .border(
                                                width = 1.dp,
                                                color = if (active) tint else palette.border,
                                                shape = RoundedCornerShape(99.dp),
                                            )
                                            .clickable { controller.setSeasonalManualId(occ.id) }
                                            .padding(horizontal = 11.dp, vertical = 6.dp),
                                    ) {
                                        Text(
                                            text = "${occ.emoji} ${occ.name.localized(lang)}",
                                            color = if (active) Color.White else palette.textPrimary,
                                            fontSize = 12.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            maxLines = 1,
                                        )
                                    }
                                }
                            }
                        }
                        IosRowDivider()
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 14.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            IosIconBadge(icon = Icons.Rounded.WbSunny, tint = Color(0xFF38BDF8))
                            Spacer(Modifier.width(12.dp))
                            Text(
                                text = L10n.t("seasonal_intensity", lang),
                                color = palette.textPrimary,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.Medium,
                                modifier = Modifier.weight(1f),
                            )
                            IosSegmentedControl(
                                options = listOf(
                                    L10n.t("intensity_subtle", lang),
                                    L10n.t("intensity_medium", lang),
                                    L10n.t("intensity_vivid", lang),
                                ),
                                selectedIndex = EffectIntensityOption.entries.indexOf(effectIntensity).coerceAtLeast(0),
                                onSelect = { idx -> controller.setEffectIntensity(EffectIntensityOption.entries[idx]) },
                            )
                        }
                    }

                    IosRowDivider()
                    IosToggleRow(
                        icon = Icons.Rounded.Cake,
                        title = L10n.t("birthday_toggle", lang),
                        checked = birthdayEnabled,
                        iconTint = Color(0xFFEC4899),
                        onCheckedChange = { enabled ->
                            if (enabled) {
                                controller.setBirthday(
                                    if (birthdayMonth in 1..12) birthdayMonth else 1,
                                    if (birthdayDay in 1..31) birthdayDay else 1,
                                )
                            } else {
                                controller.setBirthday(0, 0)
                            }
                        },
                    )
                    if (birthdayEnabled) {
                        IosRowDivider()
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 14.dp, vertical = 10.dp),
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            OutlinedButton(
                                onClick = { activePicker = PickerDialog.BIRTHDAY_DAY },
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(10.dp),
                            ) {
                                Text(
                                    "${L10n.t("birthday_day", lang)}: $birthdayDay",
                                    color = palette.textPrimary,
                                    fontSize = 13.sp,
                                )
                            }
                            OutlinedButton(
                                onClick = { activePicker = PickerDialog.BIRTHDAY_MONTH },
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(10.dp),
                            ) {
                                Text(
                                    "${L10n.t("birthday_month", lang)}: $birthdayMonth",
                                    color = palette.textPrimary,
                                    fontSize = 13.sp,
                                )
                            }
                        }
                    }
                }
                Text(
                    text = L10n.t("birthday_hint", lang),
                    color = palette.textMuted,
                    fontSize = 12.sp,
                    lineHeight = 16.sp,
                    modifier = Modifier.padding(horizontal = 6.dp),
                )
            }
        }

        // Section: General & App (Language, Region, Storage, Updates)
        item(key = "app") {
            Column {
                IosSectionHeader(title = L10n.t("settings_general", lang))
                IosGroupedCard {
                    IosNavRow(
                        icon = Icons.Rounded.Language,
                        title = L10n.t("language", lang),
                        value = lang.nativeLabel,
                        onClick = { activePicker = PickerDialog.LANGUAGE },
                    )
                    IosRowDivider()
                    IosNavRow(
                        icon = Icons.Rounded.Public,
                        title = L10n.t("country", lang),
                        value = if (country == ContentCountry.AUTO) "Auto" else country.code,
                        onClick = { activePicker = PickerDialog.COUNTRY },
                    )
                    IosRowDivider()
                    IosNavRow(
                        icon = Icons.Rounded.Storage,
                        title = L10n.t("offline_storage", lang),
                        value = "${downloads.size} • ${formatBytes(controller.totalDownloadsBytes())}",
                        showChevron = false,
                        onClick = {},
                    )
                    if (downloads.isNotEmpty()) {
                        IosRowDivider()
                        IosNavRow(
                            icon = Icons.Rounded.DeleteOutline,
                            title = L10n.t("clear_downloads", lang),
                            iconTint = Color(0xFFFF5A5F),
                            showChevron = false,
                            onClick = { controller.clearAllDownloads() },
                        )
                    }
                }
            }
        }

        // Section: Updates & About
        item(key = "updates") {
            Column {
                IosSectionHeader(title = L10n.t("settings_storage", lang))
                IosGroupedCard {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CobhamBrandLogo(
                            choice = currentIcon,
                            occasionId = logoOccasionId,
                            size = 48.dp,
                            cornerRadius = 12.dp,
                        )
                        Spacer(Modifier.width(14.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = "Cobham Music",
                                color = palette.textPrimary,
                                fontSize = 16.sp,
                                fontWeight = FontWeight.Bold,
                            )
                            Spacer(Modifier.height(2.dp))
                            Text(
                                text = "v${BuildConfig.VERSION_NAME} (build ${BuildConfig.VERSION_CODE}) • Rust JNI",
                                color = palette.textSecondary,
                                fontSize = 12.sp,
                            )
                        }
                    }
                    IosRowDivider()
                    val updateValue = when (val st = updateState) {
                        is UpdateState.Checking -> L10n.t("checking_update", lang)
                        is UpdateState.UpToDate -> "v${BuildConfig.VERSION_NAME} ✓"
                        is UpdateState.Available -> "v${st.info.versionName} (#${st.info.versionCode})"
                        is UpdateState.Downloading -> "${(st.progress * 100f).roundToInt()}%"
                        is UpdateState.ReadyToInstall -> L10n.t("install_update", lang)
                        else -> "v${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE})"
                    }
                    val updateColor = when (updateState) {
                        is UpdateState.Available, is UpdateState.Downloading -> palette.accent
                        is UpdateState.UpToDate, is UpdateState.ReadyToInstall -> Color(0xFF29CC85)
                        else -> palette.textSecondary
                    }
                    IosNavRow(
                        icon = Icons.Rounded.SystemUpdate,
                        title = when (updateState) {
                            is UpdateState.Available -> L10n.t("update_now", lang)
                            is UpdateState.ReadyToInstall -> L10n.t("install_update", lang)
                            else -> L10n.t("check_update", lang)
                        },
                        value = updateValue,
                        valueColor = updateColor,
                        onClick = {
                            when (val st = updateState) {
                                is UpdateState.Available -> AppUpdater.downloadAndInstall(context, st.info)
                                is UpdateState.ReadyToInstall -> AppUpdater.launchInstaller(context, st.apkFile)
                                else -> AppUpdater.checkForUpdate(silent = false)
                            }
                        },
                    )
                    if (updateState is UpdateState.Downloading) {
                        val prog = (updateState as UpdateState.Downloading).progress
                        LinearProgressIndicator(
                            progress = { prog.coerceIn(0.02f, 1f) },
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 14.dp, vertical = 8.dp)
                                .clip(RoundedCornerShape(4.dp)),
                            color = palette.accent,
                            trackColor = palette.border,
                        )
                    } else if (updateState is UpdateState.Error) {
                        Text(
                            text = (updateState as UpdateState.Error).message,
                            color = Color(0xFFFF6B6B),
                            fontSize = 12.sp,
                            modifier = Modifier.padding(start = 54.dp, end = 14.dp, bottom = 10.dp),
                        )
                    }
                    IosRowDivider()
                    IosNavRow(
                        icon = Icons.Rounded.OpenInNew,
                        title = L10n.t("check_releases", lang),
                        onClick = {
                            val uri = Uri.parse("https://github.com/cobhamdev91/cobham-music/releases")
                            runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, uri)) }
                        },
                    )
                }
            }
        }

        // Diagnostic Crash Log (only if a crash was previously recorded)
        if (!crashLog.isNullOrBlank()) {
            item(key = "crash_log") {
                Column {
                    IosSectionHeader(title = L10n.t("crash_log_title", lang))
                    IosGroupedCard {
                        Column(modifier = Modifier.padding(14.dp)) {
                            Text(
                                text = crashLog!!.take(1200),
                                color = palette.textSecondary,
                                fontSize = 11.sp,
                                fontFamily = FontFamily.Monospace,
                                maxLines = 10,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Spacer(Modifier.height(10.dp))
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(
                                    onClick = {
                                        val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                                        cm?.setPrimaryClip(ClipData.newPlainText("CobhamCrashLog", crashLog))
                                        controller.showToast(L10n.t("copied", lang))
                                    },
                                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                                    shape = RoundedCornerShape(10.dp),
                                ) {
                                    Icon(Icons.Rounded.ContentCopy, null, modifier = Modifier.size(16.dp))
                                    Spacer(Modifier.width(6.dp))
                                    Text(L10n.t("copy_log", lang), color = Color.White, fontSize = 13.sp)
                                }
                                TextButton(onClick = {
                                    CrashLogger.clearLastCrash(context)
                                    crashLog = null
                                }) {
                                    Text(L10n.t("clear_log", lang), color = palette.textMuted)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // iOS-style selection sheets (clean, never wrap awkwardly)
    when (activePicker) {
        PickerDialog.QUALITY -> IosSelectionSheet(
            title = L10n.t("audio_quality", lang),
            options = listOf(
                AudioQualityOption.HIGH to L10n.t("quality_high", lang),
                AudioQualityOption.MEDIUM to L10n.t("quality_medium", lang),
                AudioQualityOption.LOW to L10n.t("quality_low", lang),
            ),
            selected = quality,
            onSelect = { controller.setQuality(it) },
            onDismiss = { activePicker = PickerDialog.NONE },
        )
        PickerDialog.BACKGROUND -> IosSelectionSheet(
            title = L10n.t("background_style", lang),
            options = BackgroundStyle.entries.map { it to it.label },
            selected = bgStyle,
            onSelect = { controller.setBackgroundStyle(it) },
            onDismiss = { activePicker = PickerDialog.NONE },
        )
        PickerDialog.LANGUAGE -> IosSelectionSheet(
            title = L10n.t("language", lang),
            options = AppLanguage.entries.map { it to it.nativeLabel },
            selected = lang,
            onSelect = { controller.setLanguage(it) },
            onDismiss = { activePicker = PickerDialog.NONE },
        )
        PickerDialog.COUNTRY -> IosSelectionSheet(
            title = L10n.t("country", lang),
            options = ContentCountry.entries.map { it to it.displayName },
            selected = country,
            onSelect = { controller.setCountry(it) },
            onDismiss = { activePicker = PickerDialog.NONE },
        )
        PickerDialog.NOW_PLAYING_STYLE -> IosSelectionSheet(
            title = L10n.t("now_playing_style", lang),
            options = listOf(
                NowPlayingStyleOption.CAROUSEL to L10n.t("np_carousel", lang),
                NowPlayingStyleOption.VINYL to L10n.t("np_vinyl", lang),
                NowPlayingStyleOption.FULLBLEED to L10n.t("np_fullbleed", lang),
                NowPlayingStyleOption.LYRICS_FOCUS to L10n.t("np_lyrics_focus", lang),
            ),
            selected = nowPlayingStyle,
            onSelect = { controller.setNowPlayingStyle(it) },
            onDismiss = { activePicker = PickerDialog.NONE },
        )
        PickerDialog.BIRTHDAY_DAY -> IosSelectionSheet(
            title = L10n.t("birthday_pick", lang),
            options = (1..31).map { d -> d to "$d" },
            selected = birthdayDay.coerceIn(1, 31),
            onSelect = { d -> controller.setBirthday(birthdayMonth.coerceIn(1, 12), d) },
            onDismiss = { activePicker = PickerDialog.NONE },
        )
        PickerDialog.BIRTHDAY_MONTH -> IosSelectionSheet(
            title = L10n.t("birthday_pick", lang),
            options = (1..12).map { m -> m to "$m" },
            selected = birthdayMonth.coerceIn(1, 12),
            onSelect = { m -> controller.setBirthday(m, birthdayDay.coerceIn(1, 31)) },
            onDismiss = { activePicker = PickerDialog.NONE },
        )
        PickerDialog.NONE -> {}
    }

    if (showIconPicker) {
        AppIconPickerSheet(
            selected = currentIcon,
            activeSeasonalHomeIcon = activeSeasonalHomeIcon,
            seasonalHomeIconAuto = seasonalHomeIconAuto,
            occasionId = logoOccasionId,
            occasions = controller.occasionCatalog,
            lang = lang,
            onToggleSeasonalAuto = { enabled ->
                controller.setSeasonalHomeIconAuto(enabled)
                controller.showToast(L10n.t("app_icon_applied", lang))
            },
            onSelectSeasonal = { icon ->
                controller.setSeasonalHomeIcon(icon)
                val occName = controller.occasionCatalog.firstOrNull { it.id == icon.occasionId }?.name?.localized(lang) ?: icon.occasionId
                controller.showToast("${L10n.t("app_icon_applied", lang)}: $occName")
                showIconPicker = false
            },
            onSelect = { choice ->
                controller.setAppIcon(choice)
                controller.showToast("${L10n.t("app_icon_applied", lang)}: ${L10n.appIconName(choice, lang)}")
                showIconPicker = false
            },
            onDismiss = { showIconPicker = false },
        )
    }

    if (showSpotifySheet) {
        SpotifySyncSheet(
            controller = controller,
            lang = lang,
            onDismiss = { showSpotifySheet = false },
        )
    }

    if (showPasteCookieDialog) {
        AlertDialog(
            onDismissRequest = { showPasteCookieDialog = false },
            title = { Text(L10n.t("paste_cookies", lang)) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = L10n.t("paste_cookies_hint", lang),
                        color = palette.textSecondary,
                        fontSize = 12.sp,
                    )
                    OutlinedTextField(
                        value = cookieDraft,
                        onValueChange = { cookieDraft = it },
                        placeholder = { Text("SAPISID=...; __Secure-3PAPISID=...") },
                        minLines = 3,
                        maxLines = 5,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                TextButton(
                    enabled = cookieDraft.isNotBlank(),
                    onClick = {
                        val trimmed = cookieDraft.trim()
                        if (trimmed.isNotBlank()) {
                            controller.setCookie(trimmed)
                            controller.showToast(L10n.t("signed_in_as", lang))
                        }
                        showPasteCookieDialog = false
                    },
                ) {
                    Text(L10n.t("apply_cookie", lang))
                }
            },
            dismissButton = {
                TextButton(onClick = { showPasteCookieDialog = false }) {
                    Text(L10n.t("cancel", lang))
                }
            },
        )
    }
}

@Composable
private fun ThemePresetCard(
    preset: ThemePresetSpec,
    selected: Boolean,
    lang: AppLanguage,
    onClick: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val bg = parseHexColor(preset.bgHex)
    val surface = parseHexColor(preset.surfaceHex, Color(0xFF1C1C21))
    val accent = parseHexColor(preset.accentHex, palette.accent)
    val gradStart = parseHexColor(preset.gradientStartHex, bg)
    val gradEnd = parseHexColor(preset.gradientEndHex, bg)
    val previewInk = if (preset.isLight) Color(0xFF1A1A22) else Color.White

    Column(
        modifier = Modifier
            .width(146.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(palette.surface)
            .border(
                width = if (selected) 2.dp else 1.dp,
                color = if (selected) accent else palette.border,
                shape = RoundedCornerShape(14.dp),
            )
            .clickable(onClick = onClick)
            .padding(8.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(66.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(Brush.linearGradient(listOf(gradStart, gradEnd)))
                .padding(8.dp),
        ) {
            Column(
                modifier = Modifier.fillMaxSize(),
                verticalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(13.dp)
                            .clip(CircleShape)
                            .background(accent),
                    )
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(9.dp)
                            .clip(RoundedCornerShape(4.dp))
                            .background(surface),
                    )
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(22.dp)
                        .clip(RoundedCornerShape(6.dp))
                        .background(surface.copy(alpha = 0.92f))
                        .padding(horizontal = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp),
                ) {
                    val icon = when {
                        preset.nowPlayingStyle == "vinyl" -> Icons.Rounded.Album
                        preset.lyricGlow -> Icons.Rounded.AutoAwesome
                        preset.isLight -> Icons.Rounded.WbSunny
                        else -> Icons.Rounded.MusicNote
                    }
                    Icon(
                        imageVector = icon,
                        contentDescription = null,
                        tint = accent,
                        modifier = Modifier.size(12.dp),
                    )
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(4.dp)
                            .clip(RoundedCornerShape(2.dp))
                            .background(previewInk.copy(alpha = 0.35f)),
                    )
                }
            }
            if (selected) {
                Icon(
                    imageVector = Icons.Rounded.CheckCircle,
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier
                        .align(Alignment.TopEnd)
                        .size(17.dp)
                        .clip(CircleShape)
                        .background(bg),
                )
            }
        }
        Text(
            text = preset.name.localized(lang),
            color = palette.textPrimary,
            fontSize = 12.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Text(
            text = preset.blurb.localized(lang),
            color = palette.textSecondary,
            fontSize = 10.sp,
            lineHeight = 13.sp,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.height(26.dp),
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun AppIconPickerSheet(
    selected: AppIconChoice,
    activeSeasonalHomeIcon: SeasonalHomeIcon?,
    seasonalHomeIconAuto: Boolean,
    occasionId: String?,
    occasions: List<OccasionSpec>,
    lang: AppLanguage,
    onToggleSeasonalAuto: (Boolean) -> Unit,
    onSelectSeasonal: (SeasonalHomeIcon) -> Unit,
    onSelect: (AppIconChoice) -> Unit,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = palette.bg,
        contentColor = palette.textPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 18.dp)
                .padding(bottom = 30.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Text(
                text = L10n.t("app_icon", lang),
                color = palette.textPrimary,
                fontSize = 19.sp,
                fontWeight = FontWeight.Bold,
            )
            IosGroupedCard {
                Column {
                    IosToggleRow(
                        icon = Icons.Rounded.AutoAwesome,
                        title = L10n.t("seasonal_home_icon_auto", lang),
                        checked = seasonalHomeIconAuto,
                        onCheckedChange = onToggleSeasonalAuto,
                    )
                    Text(
                        text = L10n.t("seasonal_home_icon_hint", lang),
                        color = palette.textSecondary,
                        fontSize = 11.sp,
                        lineHeight = 15.sp,
                        modifier = Modifier.padding(start = 14.dp, end = 14.dp, bottom = 12.dp),
                    )
                }
            }
            IosGroupedCard {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    AppIconChoice.entries.chunked(3).forEach { rowItems ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            rowItems.forEach { choice ->
                                val active = activeSeasonalHomeIcon == null && choice == selected
                                val localizedName = L10n.appIconName(choice, lang)
                                Column(
                                    modifier = Modifier
                                        .weight(1f)
                                        .clip(RoundedCornerShape(14.dp))
                                        .background(if (active) palette.accentSoft else Color.White.copy(alpha = 0.04f))
                                        .border(
                                            width = if (active) 1.5.dp else 0.5.dp,
                                            color = if (active) palette.accent else palette.border,
                                            shape = RoundedCornerShape(14.dp),
                                        )
                                        .clickable { onSelect(choice) }
                                        .padding(top = 18.dp, bottom = 12.dp, start = 4.dp, end = 4.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Box(contentAlignment = Alignment.BottomEnd) {
                                        CobhamBrandLogo(
                                            choice = choice,
                                            occasionId = occasionId,
                                            size = 58.dp,
                                            cornerRadius = 14.dp,
                                        )
                                        if (active) {
                                            Icon(
                                                imageVector = Icons.Rounded.CheckCircle,
                                                contentDescription = null,
                                                tint = palette.accent,
                                                modifier = Modifier
                                                    .size(20.dp)
                                                    .clip(CircleShape)
                                                    .background(Color.Black),
                                            )
                                        }
                                    }
                                    Spacer(Modifier.height(7.dp))
                                    Text(
                                        text = localizedName,
                                        color = if (active) palette.accent else palette.textPrimary,
                                        fontSize = 12.sp,
                                        fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                                        maxLines = 1,
                                    )
                                }
                            }
                            repeat(3 - rowItems.size) {
                                Spacer(Modifier.weight(1f))
                            }
                        }
                    }
                }
            }
            Text(
                text = L10n.t("seasonal_icons_section", lang),
                color = palette.textSecondary,
                fontSize = 13.sp,
                fontWeight = FontWeight.SemiBold,
            )
            IosGroupedCard {
                Column(modifier = Modifier.padding(vertical = 12.dp)) {
                    IosHorizontalPillRow(horizontalPaddingDp = 12) {
                        SeasonalHomeIcon.entries.forEach { sIcon ->
                            val active = activeSeasonalHomeIcon == sIcon
                            val spec = occasions.firstOrNull { it.id == sIcon.occasionId }
                            val title = if (spec != null) "${spec.emoji} ${spec.name.localized(lang)}" else sIcon.occasionId
                            Column(
                                modifier = Modifier
                                    .width(86.dp)
                                    .clip(RoundedCornerShape(14.dp))
                                    .background(if (active) palette.accentSoft else Color.White.copy(alpha = 0.04f))
                                    .border(
                                        width = if (active) 1.5.dp else 0.5.dp,
                                        color = if (active) palette.accent else palette.border,
                                        shape = RoundedCornerShape(14.dp),
                                    )
                                    .clickable { onSelectSeasonal(sIcon) }
                                    .padding(vertical = 10.dp, horizontal = 6.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                            ) {
                                Box(contentAlignment = Alignment.BottomEnd) {
                                    Image(
                                        painter = painterResource(sIcon.previewRes),
                                        contentDescription = title,
                                        contentScale = ContentScale.Crop,
                                        modifier = Modifier
                                            .size(54.dp)
                                            .clip(RoundedCornerShape(13.dp)),
                                    )
                                    if (active) {
                                        Icon(
                                            imageVector = Icons.Rounded.CheckCircle,
                                            contentDescription = null,
                                            tint = palette.accent,
                                            modifier = Modifier
                                                .size(18.dp)
                                                .clip(CircleShape)
                                                .background(Color.Black),
                                        )
                                    }
                                }
                                Spacer(Modifier.height(6.dp))
                                Text(
                                    text = title,
                                    color = if (active) palette.accent else palette.textPrimary,
                                    fontSize = 11.sp,
                                    fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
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
}
