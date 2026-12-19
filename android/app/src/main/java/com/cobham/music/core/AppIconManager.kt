package com.cobham.music.core

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import androidx.annotation.DrawableRes
import com.cobham.music.R

/**
 * 10-variant Cobham Music launcher icon catalog matching Desktop v0.8.6.
 * Legacy ids (`default`, `obsidian`, `ocean`, `emerald`, `gold`) and activity-alias class
 * names are preserved so existing users keep their Home Screen shortcut across upgrades.
 * `previewRes` strictly points to `R.drawable.icon_preview_*` bitmaps (never adaptive
 * mipmap launcher XMLs) so Jetpack Compose `painterResource()` renders safely.
 */
enum class AppIconChoice(
    val id: String,
    val label: String,
    val labelKey: String,
    val aliasClass: String,
    @DrawableRes val previewRes: Int,
) {
    COBHAM("default", "Cobham", "icon_cobham", "com.cobham.music.LauncherDefault", R.drawable.icon_preview_default),
    CRIMSON("crimson", "Crimson", "icon_crimson", "com.cobham.music.LauncherCrimson", R.drawable.icon_preview_crimson),
    PEARL("pearl", "Pearl", "icon_pearl", "com.cobham.music.LauncherPearl", R.drawable.icon_preview_pearl),
    COPPER("copper", "Copper", "icon_copper", "com.cobham.music.LauncherCopper", R.drawable.icon_preview_copper),
    EMERALD("emerald", "Emerald", "icon_emerald", "com.cobham.music.LauncherEmerald", R.drawable.icon_preview_emerald),
    GRAPHITE("obsidian", "Graphite", "icon_graphite", "com.cobham.music.LauncherObsidian", R.drawable.icon_preview_obsidian),
    AMBER("gold", "Amber", "icon_amber", "com.cobham.music.LauncherGold", R.drawable.icon_preview_gold),
    OCEAN("ocean", "Ocean", "icon_ocean", "com.cobham.music.LauncherOcean", R.drawable.icon_preview_ocean),
    AURORA("aurora", "Aurora", "icon_aurora", "com.cobham.music.LauncherAurora", R.drawable.icon_preview_aurora),
    SUNSET("sunset", "Sunset", "icon_sunset", "com.cobham.music.LauncherSunset", R.drawable.icon_preview_sunset);

    companion object {
        private const val PREFS = "cobham_music_prefs"
        private const val KEY = "app_icon_choice"

        fun current(context: Context): AppIconChoice {
            val saved = context.applicationContext
                .getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .getString(KEY, COBHAM.id)
            return entries.firstOrNull { it.id == saved } ?: COBHAM
        }

        fun apply(context: Context, choice: AppIconChoice) {
            val appCtx = context.applicationContext
            val pm = appCtx.packageManager
            val pkg = appCtx.packageName

            // Enable target alias first so the launcher always sees an active icon
            runCatching {
                pm.setComponentEnabledSetting(
                    ComponentName(pkg, choice.aliasClass),
                    PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                    PackageManager.DONT_KILL_APP,
                )
            }
            entries.filter { it != choice }.forEach { other ->
                runCatching {
                    pm.setComponentEnabledSetting(
                        ComponentName(pkg, other.aliasClass),
                        PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                        PackageManager.DONT_KILL_APP,
                    )
                }
            }
            appCtx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .edit()
                .putString(KEY, choice.id)
                .apply()
        }
    }
}
