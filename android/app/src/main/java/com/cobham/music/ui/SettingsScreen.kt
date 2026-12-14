package com.cobham.music.ui

import android.annotation.SuppressLint
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.PowerManager
import android.provider.Settings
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.BatteryChargingFull
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.BuildConfig
import com.cobham.music.core.AccentPreset
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.AppUpdater
import com.cobham.music.core.AudioQualityOption
import com.cobham.music.core.BackgroundStyle
import com.cobham.music.core.ContentCountry
import com.cobham.music.core.CrashLogger
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.core.UpdateState
import com.cobham.music.core.formatBytes
import com.cobham.music.player.PlayerController
import kotlin.math.roundToInt

@SuppressLint("BatteryLife")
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
    val updateState by AppUpdater.state.collectAsState()

    val pm = remember(context) { context.getSystemService(Context.POWER_SERVICE) as? PowerManager }
    var ignoringBattery by remember(context) {
        mutableStateOf(pm?.isIgnoringBatteryOptimizations(context.packageName) == true)
    }
    var crashLog by remember(context) { mutableStateOf(CrashLogger.readLastCrash(context)) }

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 14.dp, bottom = 120.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item(key = "title") {
            Text(
                text = L10n.t("tab_settings", lang),
                color = palette.textPrimary,
                fontSize = 22.sp,
                fontWeight = FontWeight.Bold,
            )
        }

        // Account
        item(key = "account") {
            SettingsCard(title = L10n.t("settings_account", lang)) {
                if (cookie.isNotBlank()) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        if (!account?.avatar.isNullOrBlank()) {
                            CoverArtwork(url = account!!.avatar, size = 44.dp, cornerRadius = 22.dp, imagePx = 128)
                            Spacer(Modifier.width(12.dp))
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = account?.name?.ifBlank { L10n.t("signed_in_as", lang) } ?: L10n.t("signed_in_as", lang),
                                color = palette.textPrimary,
                                fontWeight = FontWeight.SemiBold,
                            )
                            account?.handle?.takeIf { it.isNotBlank() }?.let {
                                Text(it, color = palette.textSecondary, fontSize = 12.sp)
                            }
                        }
                        OutlinedButton(onClick = { controller.signOut() }) {
                            Text(L10n.t("sign_out", lang))
                        }
                    }
                } else {
                    Button(
                        onClick = onRequestSignIn,
                        colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(L10n.t("sign_in_google", lang), color = Color.White)
                    }
                }
            }
        }

        // Playback & Audio
        item(key = "playback") {
            SettingsCard(title = L10n.t("settings_playback", lang)) {
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .clickable(onClick = onOpenEffects),
                    color = palette.accentSoft,
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Rounded.Equalizer, null, tint = palette.accent)
                        Spacer(Modifier.width(10.dp))
                        Text(
                            text = L10n.t("audio_effects", lang),
                            color = palette.accent,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                }

                Spacer(Modifier.height(12.dp))
                Text(L10n.t("audio_quality", lang), color = palette.textSecondary, fontSize = 13.sp)
                Spacer(Modifier.height(6.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    AudioQualityOption.entries.forEach { q ->
                        val label = when (q) {
                            AudioQualityOption.HIGH -> L10n.t("quality_high", lang)
                            AudioQualityOption.MEDIUM -> L10n.t("quality_medium", lang)
                            AudioQualityOption.LOW -> L10n.t("quality_low", lang)
                        }
                        FilterChip(
                            selected = quality == q,
                            onClick = { controller.setQuality(q) },
                            label = { Text(label, fontSize = 12.sp) },
                            colors = FilterChipDefaults.filterChipColors(
                                selectedContainerColor = palette.accent,
                                selectedLabelColor = Color.White,
                            ),
                        )
                    }
                }

                Spacer(Modifier.height(8.dp))
                SettingsToggleRow(
                    label = L10n.t("normalize_volume", lang),
                    checked = normalize,
                    onCheckedChange = { controller.setNormalizeVolume(it) },
                )
                SettingsToggleRow(
                    label = L10n.t("sponsorblock", lang),
                    checked = sponsorBlock,
                    onCheckedChange = { controller.setSponsorBlockEnabled(it) },
                )

                Spacer(Modifier.height(10.dp))
                Surface(
                    color = palette.surfaceElevated,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(12.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Rounded.BatteryChargingFull, null, tint = palette.accent, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(8.dp))
                            Text(
                                text = L10n.t("battery_opt_title", lang),
                                color = palette.textPrimary,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.SemiBold,
                            )
                        }
                        Spacer(Modifier.height(4.dp))
                        Text(
                            text = L10n.t("battery_opt_hint", lang),
                            color = palette.textSecondary,
                            fontSize = 12.sp,
                        )
                        Spacer(Modifier.height(8.dp))
                        if (ignoringBattery) {
                            Text(
                                text = L10n.t("battery_opt_enabled", lang),
                                color = Color(0xFF10B981),
                                fontSize = 13.sp,
                                fontWeight = FontWeight.SemiBold,
                            )
                        } else {
                            OutlinedButton(
                                onClick = {
                                    val intent = Intent(
                                        Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
                                        Uri.parse("package:${context.packageName}"),
                                    )
                                    val fallback = Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)
                                    runCatching { context.startActivity(intent) }
                                        .onFailure { runCatching { context.startActivity(fallback) } }
                                    ignoringBattery = pm?.isIgnoringBatteryOptimizations(context.packageName) == true
                                },
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text(L10n.t("battery_opt_allow", lang))
                            }
                        }
                    }
                }
            }
        }

        // Appearance
        item(key = "appearance") {
            SettingsCard(title = L10n.t("settings_appearance", lang)) {
                Text(L10n.t("background_style", lang), color = palette.textSecondary, fontSize = 13.sp)
                Spacer(Modifier.height(6.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    BackgroundStyle.entries.forEach { st ->
                        FilterChip(
                            selected = bgStyle == st,
                            onClick = { controller.setBackgroundStyle(st) },
                            label = { Text(st.label, fontSize = 12.sp) },
                            colors = FilterChipDefaults.filterChipColors(
                                selectedContainerColor = palette.accent,
                                selectedLabelColor = Color.White,
                            ),
                        )
                    }
                }

                Spacer(Modifier.height(10.dp))
                Text(L10n.t("accent_color", lang), color = palette.textSecondary, fontSize = 13.sp)
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    AccentPreset.entries.forEach { preset ->
                        val selected = accent == preset
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(CircleShape)
                                .background(preset.primary)
                                .border(
                                    width = if (selected) 3.dp else 0.dp,
                                    color = if (selected) Color.White else Color.Transparent,
                                    shape = CircleShape,
                                )
                                .clickable { controller.setAccentPreset(preset) },
                        )
                    }
                }
            }
        }

        // General (Language & Region)
        item(key = "general") {
            SettingsCard(title = L10n.t("settings_general", lang)) {
                Text(L10n.t("language", lang), color = palette.textSecondary, fontSize = 13.sp)
                Spacer(Modifier.height(6.dp))
                LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    items(AppLanguage.entries) { opt ->
                        FilterChip(
                            selected = lang == opt,
                            onClick = { controller.setLanguage(opt) },
                            label = { Text(opt.nativeLabel, fontSize = 12.sp) },
                            colors = FilterChipDefaults.filterChipColors(
                                selectedContainerColor = palette.accent,
                                selectedLabelColor = Color.White,
                            ),
                        )
                    }
                }

                Spacer(Modifier.height(10.dp))
                Text(L10n.t("country", lang), color = palette.textSecondary, fontSize = 13.sp)
                Spacer(Modifier.height(6.dp))
                LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    items(ContentCountry.entries) { opt ->
                        FilterChip(
                            selected = country == opt,
                            onClick = { controller.setCountry(opt) },
                            label = { Text(opt.displayName, fontSize = 12.sp) },
                            colors = FilterChipDefaults.filterChipColors(
                                selectedContainerColor = palette.accent,
                                selectedLabelColor = Color.White,
                            ),
                        )
                    }
                }
            }
        }

        // Storage, In-App Update & About
        item(key = "storage") {
            SettingsCard(title = L10n.t("settings_storage", lang)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(L10n.t("offline_storage", lang), color = palette.textSecondary, fontSize = 14.sp)
                    Text(
                        "${downloads.size} • ${formatBytes(controller.totalDownloadsBytes())}",
                        color = palette.textPrimary,
                        fontWeight = FontWeight.Medium,
                    )
                }
                if (downloads.isNotEmpty()) {
                    Spacer(Modifier.height(8.dp))
                    OutlinedButton(
                        onClick = { controller.clearAllDownloads() },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(L10n.t("clear_downloads", lang))
                    }
                }

                Spacer(Modifier.height(12.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(L10n.t("app_version", lang), color = palette.textSecondary, fontSize = 14.sp)
                    Text("v${BuildConfig.VERSION_NAME} (build ${BuildConfig.VERSION_CODE})", color = palette.textPrimary)
                }

                Spacer(Modifier.height(10.dp))

                // In-App Updater UI
                when (val st = updateState) {
                    is UpdateState.Idle -> {
                        Button(
                            onClick = { AppUpdater.checkForUpdate(silent = false) },
                            colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Icon(Icons.Rounded.SystemUpdate, null, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(8.dp))
                            Text(L10n.t("check_update", lang), color = Color.White)
                        }
                    }
                    is UpdateState.Checking -> {
                        OutlinedButton(onClick = {}, enabled = false, modifier = Modifier.fillMaxWidth()) {
                            Text(L10n.t("checking_update", lang))
                        }
                    }
                    is UpdateState.UpToDate -> {
                        Text(L10n.t("up_to_date", lang), color = Color(0xFF10B981), fontSize = 13.sp)
                        Spacer(Modifier.height(6.dp))
                        OutlinedButton(
                            onClick = { AppUpdater.checkForUpdate(silent = false) },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(L10n.t("check_update", lang))
                        }
                    }
                    is UpdateState.Available -> {
                        Text(
                            text = "${L10n.t("update_available", lang)}: v${st.info.versionName} (build ${st.info.versionCode})",
                            color = palette.accent,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Spacer(Modifier.height(6.dp))
                        Button(
                            onClick = { AppUpdater.downloadAndInstall(context, st.info) },
                            colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Icon(Icons.Rounded.SystemUpdate, null, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(8.dp))
                            Text(L10n.t("update_now", lang), color = Color.White)
                        }
                    }
                    is UpdateState.Downloading -> {
                        Text(
                            text = "${L10n.t("downloading_update", lang)} ${(st.progress * 100f).roundToInt()}%",
                            color = palette.textPrimary,
                            fontSize = 13.sp,
                        )
                        Spacer(Modifier.height(6.dp))
                        LinearProgressIndicator(
                            progress = { st.progress.coerceIn(0.02f, 1f) },
                            modifier = Modifier.fillMaxWidth(),
                            color = palette.accent,
                            trackColor = palette.border,
                        )
                    }
                    is UpdateState.ReadyToInstall -> {
                        Button(
                            onClick = { AppUpdater.launchInstaller(context, st.apkFile) },
                            colors = ButtonDefaults.buttonColors(containerColor = Color(0xFF10B981)),
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Icon(Icons.Rounded.SystemUpdate, null, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(8.dp))
                            Text(L10n.t("install_update", lang), color = Color.White)
                        }
                    }
                    is UpdateState.Error -> {
                        Text(st.message, color = Color(0xFFFF6B6B), fontSize = 12.sp)
                        Spacer(Modifier.height(6.dp))
                        OutlinedButton(
                            onClick = { AppUpdater.checkForUpdate(silent = false) },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(L10n.t("retry", lang))
                        }
                    }
                }

                Spacer(Modifier.height(8.dp))
                OutlinedButton(
                    onClick = {
                        val uri = Uri.parse("https://github.com/cobhamdev91/cobham-music/releases")
                        runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, uri)) }
                    },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Icon(Icons.Rounded.OpenInNew, null, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(6.dp))
                    Text(L10n.t("check_releases", lang))
                }
            }
        }

        // Diagnostic Crash Log (only visible if a crash was previously recorded)
        if (!crashLog.isNullOrBlank()) {
            item(key = "crash_log") {
                SettingsCard(title = L10n.t("crash_log_title", lang)) {
                    Text(
                        text = crashLog!!.take(1200),
                        color = palette.textSecondary,
                        fontSize = 11.sp,
                        fontFamily = FontFamily.Monospace,
                        maxLines = 12,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(Modifier.height(8.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(
                            onClick = {
                                val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                                cm?.setPrimaryClip(ClipData.newPlainText("CobhamCrashLog", crashLog))
                                controller.showToast(L10n.t("copied", lang))
                            },
                        ) {
                            Icon(Icons.Rounded.ContentCopy, null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text(L10n.t("copy_log", lang))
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

@Composable
private fun SettingsCard(
    title: String,
    content: @Composable () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    Surface(
        color = palette.surface,
        shape = RoundedCornerShape(16.dp),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.padding(14.dp)) {
            Text(
                text = title,
                color = palette.textPrimary,
                fontSize = 15.sp,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.padding(bottom = 10.dp),
            )
            content()
        }
    }
}

@Composable
private fun SettingsToggleRow(
    label: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    val palette = LocalCobhamPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(text = label, color = palette.textPrimary, fontSize = 14.sp, modifier = Modifier.weight(1f))
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(checkedTrackColor = palette.accent),
        )
    }
}
