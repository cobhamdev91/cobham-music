package com.cobham.music.core

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import androidx.annotation.DrawableRes
import com.cobham.music.R

/**
 * 15 seasonal & holiday launcher icons baked onto the flagship Cobham logo.
 * `previewRes` points strictly to dedicated `R.drawable.icon_preview_seasonal_*` bitmaps.
 */
enum class SeasonalHomeIcon(
    val occasionId: String,
    val aliasClass: String,
    @DrawableRes val previewRes: Int,
) {
    WINTER("winter", "com.cobham.music.LauncherSeasonalWinter", R.drawable.icon_preview_seasonal_winter),
    CHRISTMAS("christmas", "com.cobham.music.LauncherSeasonalChristmas", R.drawable.icon_preview_seasonal_christmas),
    TET("tet", "com.cobham.music.LauncherSeasonalTet", R.drawable.icon_preview_seasonal_tet),
    SPRING("spring", "com.cobham.music.LauncherSeasonalSpring", R.drawable.icon_preview_seasonal_spring),
    SUMMER("summer", "com.cobham.music.LauncherSeasonalSummer", R.drawable.icon_preview_seasonal_summer),
    AUTUMN("autumn", "com.cobham.music.LauncherSeasonalAutumn", R.drawable.icon_preview_seasonal_autumn),
    MID_AUTUMN("mid_autumn", "com.cobham.music.LauncherSeasonalMidAutumn", R.drawable.icon_preview_seasonal_mid_autumn),
    HALLOWEEN("halloween", "com.cobham.music.LauncherSeasonalHalloween", R.drawable.icon_preview_seasonal_halloween),
    VALENTINE("valentine", "com.cobham.music.LauncherSeasonalValentine", R.drawable.icon_preview_seasonal_valentine),
    WOMENS_DAY("womens_day", "com.cobham.music.LauncherSeasonalWomensDay", R.drawable.icon_preview_seasonal_womens_day),
    TEACHERS_DAY("teachers_day", "com.cobham.music.LauncherSeasonalTeachersDay", R.drawable.icon_preview_seasonal_teachers_day),
    BIRTHDAY("birthday", "com.cobham.music.LauncherSeasonalBirthday", R.drawable.icon_preview_seasonal_birthday),
    NEW_YEAR("new_year", "com.cobham.music.LauncherSeasonalNewYear", R.drawable.icon_preview_seasonal_new_year),
    HUNG_KINGS("hung_kings", "com.cobham.music.LauncherSeasonalHungKings", R.drawable.icon_preview_seasonal_hung_kings),
    NATIONAL_DAY("national_day", "com.cobham.music.LauncherSeasonalNationalDay", R.drawable.icon_preview_seasonal_national_day);

    companion object {
        fun forOccasion(occasionId: String?): SeasonalHomeIcon? =
            if (occasionId.isNullOrBlank()) null else entries.firstOrNull { it.occasionId == occasionId }
    }
}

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
        private const val KEY_SEASONAL_HOME_AUTO = "seasonal_home_icon_auto"
        private const val KEY_SEASONAL_HOME_PINNED = "seasonal_home_icon_pinned"
        private const val KEY_ACTIVE_ALIAS = "active_launcher_alias"

        private val allAliasClasses: List<String> by lazy {
            entries.map { it.aliasClass } + SeasonalHomeIcon.entries.map { it.aliasClass }
        }

        fun current(context: Context): AppIconChoice {
            val saved = context.applicationContext
                .getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .getString(KEY, COBHAM.id)
            return entries.firstOrNull { it.id == saved } ?: COBHAM
        }

        fun isAutoSeasonalHomeIcon(context: Context): Boolean {
            val prefs = context.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            // Default ON for flagship Cobham users so seasonal accessories appear automatically on Home Screen
            return if (prefs.contains(KEY_SEASONAL_HOME_AUTO)) {
                prefs.getBoolean(KEY_SEASONAL_HOME_AUTO, true)
            } else {
                current(context) == COBHAM
            }
        }

        fun activeSeasonalHomeIcon(context: Context): SeasonalHomeIcon? {
            val prefs = context.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            val saved = prefs.getString(KEY_SEASONAL_HOME_PINNED, null)
            return SeasonalHomeIcon.forOccasion(saved)
        }

        fun apply(context: Context, choice: AppIconChoice) {
            val appCtx = context.applicationContext
            appCtx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .edit()
                .putString(KEY, choice.id)
                .putBoolean(KEY_SEASONAL_HOME_AUTO, false)
                .remove(KEY_SEASONAL_HOME_PINNED)
                .apply()
            applyLauncherAlias(appCtx, choice.aliasClass)
        }

        fun applySeasonalHomeIcon(context: Context, icon: SeasonalHomeIcon, autoSync: Boolean = false) {
            val appCtx = context.applicationContext
            appCtx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .edit()
                .putString(KEY, COBHAM.id)
                .putBoolean(KEY_SEASONAL_HOME_AUTO, autoSync)
                .putString(KEY_SEASONAL_HOME_PINNED, icon.occasionId)
                .apply()
            applyLauncherAlias(appCtx, icon.aliasClass)
        }

        /**
         * Synchronizes the Android Home Screen launcher icon with the currently active
         * seasonal occasion when auto-sync is enabled. Idempotent: does nothing if the
         * desired alias is already active, avoiding unnecessary launcher refreshes.
         */
        fun syncSeasonalHomeIcon(context: Context, occasionId: String?): SeasonalHomeIcon? {
            val appCtx = context.applicationContext
            if (!isAutoSeasonalHomeIcon(appCtx)) {
                return activeSeasonalHomeIcon(appCtx)
            }
            val seasonal = SeasonalHomeIcon.forOccasion(occasionId)
            val targetAlias = seasonal?.aliasClass ?: current(appCtx).aliasClass
            appCtx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .edit()
                .apply {
                    if (seasonal != null) putString(KEY_SEASONAL_HOME_PINNED, seasonal.occasionId)
                    else remove(KEY_SEASONAL_HOME_PINNED)
                }
                .apply()
            applyLauncherAlias(appCtx, targetAlias)
            return seasonal
        }

        fun setAutoSeasonalHomeIcon(context: Context, enabled: Boolean, activeOccasionId: String?): SeasonalHomeIcon? {
            val appCtx = context.applicationContext
            val editor = appCtx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
                .putBoolean(KEY_SEASONAL_HOME_AUTO, enabled)
            if (enabled) {
                editor.putString(KEY, COBHAM.id)
            } else {
                editor.remove(KEY_SEASONAL_HOME_PINNED)
            }
            editor.apply()
            return if (enabled) {
                syncSeasonalHomeIcon(appCtx, activeOccasionId)
            } else {
                applyLauncherAlias(appCtx, current(appCtx).aliasClass)
                null
            }
        }

        private fun applyLauncherAlias(appCtx: Context, targetAlias: String) {
            val prefs = appCtx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            val pm = appCtx.packageManager
            val pkg = appCtx.packageName
            val lastApplied = prefs.getString(KEY_ACTIVE_ALIAS, null)
            val currentState = runCatching {
                pm.getComponentEnabledSetting(ComponentName(pkg, targetAlias))
            }.getOrDefault(PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
            val alreadyActive = lastApplied == targetAlias && (
                currentState == PackageManager.COMPONENT_ENABLED_STATE_ENABLED ||
                    (targetAlias == COBHAM.aliasClass && currentState == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
                )
            if (alreadyActive) return

            // Enable target alias first so the launcher always sees an active icon
            runCatching {
                pm.setComponentEnabledSetting(
                    ComponentName(pkg, targetAlias),
                    PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                    PackageManager.DONT_KILL_APP,
                )
            }
            allAliasClasses.forEach { other ->
                if (other != targetAlias) {
                    val state = runCatching {
                        pm.getComponentEnabledSetting(ComponentName(pkg, other))
                    }.getOrDefault(PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
                    val shouldDisable = state == PackageManager.COMPONENT_ENABLED_STATE_ENABLED ||
                        (other == COBHAM.aliasClass && state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT)
                    if (shouldDisable) {
                        runCatching {
                            pm.setComponentEnabledSetting(
                                ComponentName(pkg, other),
                                PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                                PackageManager.DONT_KILL_APP,
                            )
                        }
                    }
                }
            }
            prefs.edit().putString(KEY_ACTIVE_ALIAS, targetAlias).apply()
        }
    }
}
