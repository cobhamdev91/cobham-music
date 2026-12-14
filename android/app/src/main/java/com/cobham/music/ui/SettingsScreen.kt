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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AccountCircle
import androidx.compose.material.icons.rounded.Apps
import androidx.compose.material.icons.rounded.BatteryChargingFull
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
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Logout
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.Storage
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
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
import com.cobham.music.core.AudioQualityOption
import com.cobham.music.core.BackgroundStyle
import com.cobham.music.core.ContentCountry
import com.cobham.music.core.CrashLogger
import com.cobham.music.core.IosGroupedCard
import com.cobham.music.core.IosIconBadge
import com.cobham.music.core.IosNavRow
import com.cobham.music.core.IosRowDivider
import com.cobham.music.core.IosSectionHeader
import com.cobham.music.core.IosSelectionSheet
import com.cobham.music.core.IosToggleRow
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.UpdateState
import com.cobham.music.core.formatBytes
import com.cobham.music.player.PlayerController
import kotlin.math.roundToInt

private enum class PickerDialog {
    NONE, QUALITY, BACKGROUND, LANGUAGE, COUNTRY
}

@Composable
fun SettingsScreen(
    controller: PlayerController,
    lang: AppLanguage,
    onRequestSignIn: () -> Unit,
    onOpenEffects: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val context = LocalContext.current
    val cookie by controller.cookie.collectAsState()
    val account by controller.account.collectAsState()
    val country by controller.country.collectAsState()
    val quality by controller.quality.collectAsState()
    val normalize by controller.normalizeVolume.collectAsState()
    val sponsorBlock by controller.sponsorBlockEnabled.collectAsState()
    val bgStyle by controller.backgroundStyle.collectAsState()
    val accent by controller.accentPreset.collectAsState()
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
    var currentIcon by remember { mutableStateOf(AppIconChoice.current(context)) }
    var showIconPicker by remember { mutableStateOf(false) }
    var showSpotifySheet by remember { mutableStateOf(false) }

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

        // Section: Appearance (iOS-style inline color dots + sheet picker for Background)
        item(key = "appearance") {
            Column {
                IosSectionHeader(title = L10n.t("settings_appearance", lang))
                IosGroupedCard {
                    IosNavRow(
                        icon = Icons.Rounded.DarkMode,
                        title = L10n.t("background_style", lang),
                        value = bgStyle.label,
                        onClick = { activePicker = PickerDialog.BACKGROUND },
                    )
                    IosRowDivider()
                    IosNavRow(
                        icon = Icons.Rounded.Apps,
                        title = L10n.t("app_icon", lang),
                        value = currentIcon.label,
                        onClick = { showIconPicker = true },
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
                        Row(horizontalArrangement = Arrangement.spacedBy(9.dp)) {
                            AccentPreset.entries.forEach { preset ->
                                val selected = accent == preset
                                Box(
                                    modifier = Modifier
                                        .size(24.dp)
                                        .clip(CircleShape)
                                        .background(preset.primary)
                                        .border(
                                            width = if (selected) 2.dp else 0.dp,
                                            color = if (selected) Color.White else Color.Transparent,
                                            shape = CircleShape,
                                        )
                                        .clickable { controller.setAccentPreset(preset) },
                                )
                            }
                        }
                    }
                }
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
        PickerDialog.NONE -> {}
    }

    if (showIconPicker) {
        AppIconPickerSheet(
            selected = currentIcon,
            lang = lang,
            onSelect = { choice ->
                currentIcon = choice
                AppIconChoice.apply(context, choice)
                controller.showToast("${L10n.t("app_icon_applied", lang)}: ${choice.label}")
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
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun AppIconPickerSheet(
    selected: AppIconChoice,
    lang: AppLanguage,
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
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    AppIconChoice.entries.chunked(3).forEach { rowItems ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            rowItems.forEach { choice ->
                                val active = choice == selected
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
                                        .padding(vertical = 12.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Box(contentAlignment = Alignment.BottomEnd) {
                                        Image(
                                            painter = painterResource(choice.previewRes),
                                            contentDescription = choice.label,
                                            contentScale = ContentScale.Crop,
                                            modifier = Modifier
                                                .size(58.dp)
                                                .clip(RoundedCornerShape(14.dp)),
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
                                        text = choice.label,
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
        }
    }
}
