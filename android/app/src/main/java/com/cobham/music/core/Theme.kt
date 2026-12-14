package com.cobham.music.core

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

enum class BackgroundStyle(val id: String, val label: String) {
    OBSIDIAN("obsidian", "Obsidian"),
    MIDNIGHT("midnight", "Midnight"),
    OLED("oled", "Pure OLED");

    companion object {
        fun fromId(id: String?): BackgroundStyle = entries.firstOrNull { it.id == id } ?: OBSIDIAN
    }
}

enum class AccentPreset(val id: String, val label: String, val primary: Color, val soft: Color) {
    COBHAM_RED("red", "Cobham Red", Color(0xFFFF3B5C), Color(0x33FF3B5C)),
    AMBER("amber", "Amber Gold", Color(0xFFFFA726), Color(0x33FFA726)),
    EMERALD("emerald", "Emerald", Color(0xFF10B981), Color(0x3310B981)),
    COBALT("cobalt", "Cobalt Blue", Color(0xFF3B82F6), Color(0x333B82F6)),
    VIOLET("violet", "Violet", Color(0xFFA855F7), Color(0x33A855F7));

    companion object {
        fun fromId(id: String?): AccentPreset = entries.firstOrNull { it.id == id } ?: COBHAM_RED
    }
}

@Immutable
data class CobhamPalette(
    val bg: Color,
    val surface: Color,
    val surfaceElevated: Color,
    val surfacePressed: Color,
    val border: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textMuted: Color,
    val accent: Color,
    val accentSoft: Color,
)

val LocalCobhamPalette = staticCompositionLocalOf {
    paletteFor(BackgroundStyle.OBSIDIAN, AccentPreset.COBHAM_RED)
}

fun paletteFor(bgStyle: BackgroundStyle, accent: AccentPreset): CobhamPalette {
    return when (bgStyle) {
        BackgroundStyle.OBSIDIAN -> CobhamPalette(
            bg = Color(0xFF0A0A0D),
            surface = Color(0xFF141419),
            surfaceElevated = Color(0xFF1C1C24),
            surfacePressed = Color(0xFF252530),
            border = Color(0xFF262632),
            textPrimary = Color(0xFFF6F6FA),
            textSecondary = Color(0xFFA7A7B8),
            textMuted = Color(0xFF6E6E80),
            accent = accent.primary,
            accentSoft = accent.soft,
        )
        BackgroundStyle.MIDNIGHT -> CobhamPalette(
            bg = Color(0xFF070C16),
            surface = Color(0xFF0E1626),
            surfaceElevated = Color(0xFF162238),
            surfacePressed = Color(0xFF1F2F4C),
            border = Color(0xFF21314F),
            textPrimary = Color(0xFFF4F7FF),
            textSecondary = Color(0xFF9EB0CC),
            textMuted = Color(0xFF667896),
            accent = accent.primary,
            accentSoft = accent.soft,
        )
        BackgroundStyle.OLED -> CobhamPalette(
            bg = Color(0xFF000000),
            surface = Color(0xFF0D0D10),
            surfaceElevated = Color(0xFF16161B),
            surfacePressed = Color(0xFF202028),
            border = Color(0xFF22222B),
            textPrimary = Color(0xFFFFFFFF),
            textSecondary = Color(0xFFA0A0B0),
            textMuted = Color(0xFF646474),
            accent = accent.primary,
            accentSoft = accent.soft,
        )
    }
}

@Composable
fun CobhamMusicTheme(
    backgroundStyle: BackgroundStyle = BackgroundStyle.OBSIDIAN,
    accentPreset: AccentPreset = AccentPreset.COBHAM_RED,
    content: @Composable () -> Unit,
) {
    val palette = paletteFor(backgroundStyle, accentPreset)
    val scheme = darkColorScheme(
        primary = palette.accent,
        onPrimary = Color.White,
        secondary = palette.accent,
        onSecondary = Color.White,
        background = palette.bg,
        onBackground = palette.textPrimary,
        surface = palette.surface,
        onSurface = palette.textPrimary,
        surfaceVariant = palette.surfaceElevated,
        onSurfaceVariant = palette.textSecondary,
        outline = palette.border,
    )
    CompositionLocalProvider(LocalCobhamPalette provides palette) {
        MaterialTheme(
            colorScheme = scheme,
            content = content,
        )
    }
}
