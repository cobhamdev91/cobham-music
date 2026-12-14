package com.cobham.music.core

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import androidx.annotation.DrawableRes
import com.cobham.music.R

enum class AppIconChoice(
    val id: String,
    val label: String,
    val aliasClass: String,
    @DrawableRes val previewRes: Int,
) {
    DEFAULT("default", "Classic", "com.cobham.music.LauncherDefault", R.mipmap.ic_launcher),
    OBSIDIAN("obsidian", "Obsidian", "com.cobham.music.LauncherObsidian", R.mipmap.ic_launcher_obsidian),
    OCEAN("ocean", "Ocean", "com.cobham.music.LauncherOcean", R.mipmap.ic_launcher_ocean),
    EMERALD("emerald", "Emerald", "com.cobham.music.LauncherEmerald", R.mipmap.ic_launcher_emerald),
    GOLD("gold", "Gold Vinyl", "com.cobham.music.LauncherGold", R.mipmap.ic_launcher_gold);

    companion object {
        private const val PREFS = "cobham_music_prefs"
        private const val KEY = "app_icon_choice"

        fun current(context: Context): AppIconChoice {
            val saved = context.applicationContext
                .getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .getString(KEY, DEFAULT.id)
            return entries.firstOrNull { it.id == saved } ?: DEFAULT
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
