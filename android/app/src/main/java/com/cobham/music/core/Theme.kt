package com.cobham.music.core

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch

fun parseHexColor(hex: String, fallback: Color = Color(0xFF0E0E11)): Color {
    val clean = hex.trim().removePrefix("#")
    val parsed = clean.toLongOrNull(16) ?: return fallback
    return when (clean.length) {
        6 -> Color((0xFF000000L or parsed).toInt())
        8 -> Color(parsed.toInt())
        else -> fallback
    }
}

enum class AppearanceMode(val id: String) {
    SYSTEM("system"),
    DARK("dark"),
    LIGHT("light");

    companion object {
        fun fromId(id: String?): AppearanceMode = entries.firstOrNull { it.id == id } ?: DARK
    }
}

enum class NowPlayingStyleOption(val id: String) {
    CAROUSEL("carousel"),
    VINYL("vinyl"),
    FULLBLEED("fullbleed"),
    LYRICS_FOCUS("lyrics_focus");

    companion object {
        fun fromId(id: String?): NowPlayingStyleOption = entries.firstOrNull { it.id == id } ?: CAROUSEL
    }
}

enum class SeasonalModeOption(val id: String) {
    AUTO("auto"),
    MANUAL("manual"),
    OFF("off");

    companion object {
        fun fromId(id: String?): SeasonalModeOption = entries.firstOrNull { it.id == id } ?: AUTO
    }
}

enum class EffectIntensityOption(val id: String, val maxParticles: Int, val opacityScale: Float) {
    SUBTLE("subtle", 16, 0.65f),
    MEDIUM("medium", 28, 1.0f),
    VIVID("vivid", 42, 1.25f);

    companion object {
        fun fromId(id: String?): EffectIntensityOption = entries.firstOrNull { it.id == id } ?: MEDIUM
    }
}

enum class BackgroundStyle(val id: String, val label: String) {
    OBSIDIAN("obsidian", "Obsidian"),
    MIDNIGHT("midnight", "Midnight"),
    OLED("oled", "Pure OLED");

    companion object {
        fun fromId(id: String?): BackgroundStyle = entries.firstOrNull { it.id == id } ?: OBSIDIAN
    }
}

enum class AccentPreset(val id: String, val label: String, val primary: Color, val soft: Color) {
    COBHAM_RED("red", "Crimson", Color(0xFFFF4261), Color(0x26FF4261)),
    COBALT("cobalt", "Ocean", Color(0xFF339EFF), Color(0x26339EFF)),
    EMERALD("emerald", "Emerald", Color(0xFF29CC85), Color(0x2629CC85)),
    AMBER("amber", "Amber", Color(0xFFFFA82E), Color(0x26FFA82E)),
    VIOLET("violet", "Violet", Color(0xFFA870FF), Color(0x26A870FF)),
    SAKURA("sakura", "Sakura", Color(0xFFFF7EB6), Color(0x26FF7EB6)),
    GOLD("gold", "Gold", Color(0xFFFACC15), Color(0x26FACC15));

    companion object {
        fun fromId(id: String?): AccentPreset = entries.firstOrNull { it.id == id } ?: COBHAM_RED
    }
}

@Immutable
data class CobhamPalette(
    val bg: Color,
    val surface: Color,
    val surfaceElevated: Color,
    val card: Color,
    val border: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textMuted: Color,
    val accent: Color,
    val accentSoft: Color,
    val isLight: Boolean = false,
    val gradientStart: Color = Color(0xFF2E1A26),
    val gradientEnd: Color = Color(0xFF0E0E11),
    val glassAlpha: Float = 0.20f,
    val cardRadiusDp: Float = 14f,
    val lyricGlow: Boolean = false,
)

val LocalCobhamPalette = staticCompositionLocalOf {
    paletteFor(BackgroundStyle.OBSIDIAN, AccentPreset.COBHAM_RED)
}

fun paletteForPreset(
    preset: ThemePresetSpec,
    isLight: Boolean,
    accentOverride: Color?,
): CobhamPalette {
    val resolvedAccent = accentOverride ?: parseHexColor(preset.accentHex, Color(0xFFFF4261))
    val resolvedAccentSoft = resolvedAccent.copy(alpha = if (isLight) 0.14f else 0.18f)
    val bg: Color
    val surface: Color
    val surfaceElevated: Color
    val gradStart: Color
    val gradEnd: Color
    if (isLight && !preset.isLight) {
        bg = Color(0xFFF7F6FA)
        surface = Color(0xFFFFFFFF)
        surfaceElevated = Color(0xFFEFEDF5)
        gradStart = resolvedAccent.copy(alpha = 0.16f)
        gradEnd = bg
    } else if (!isLight && preset.isLight) {
        bg = Color(0xFF0E0E11)
        surface = Color(0xFF1C1C21)
        surfaceElevated = Color(0xFF25252C)
        gradStart = resolvedAccent.copy(alpha = 0.24f)
        gradEnd = bg
    } else {
        bg = parseHexColor(preset.bgHex)
        surface = parseHexColor(preset.surfaceHex, Color(0xFF1C1C21))
        surfaceElevated = parseHexColor(preset.surfaceElevatedHex, Color(0xFF25252C))
        gradStart = parseHexColor(preset.gradientStartHex, Color(0xFF2E1A26))
        gradEnd = parseHexColor(preset.gradientEndHex, bg)
    }
    return if (isLight) {
        val ink = Color(0xFF14141B)
        CobhamPalette(
            bg = bg,
            surface = surface,
            surfaceElevated = surfaceElevated,
            card = ink.copy(alpha = 0.05f),
            border = ink.copy(alpha = 0.11f),
            textPrimary = ink,
            textSecondary = ink.copy(alpha = 0.65f),
            textMuted = ink.copy(alpha = 0.44f),
            accent = resolvedAccent,
            accentSoft = resolvedAccentSoft,
            isLight = true,
            gradientStart = gradStart,
            gradientEnd = gradEnd,
            glassAlpha = preset.glassAlpha,
            cardRadiusDp = preset.cardRadius,
            lyricGlow = preset.lyricGlow,
        )
    } else {
        val white = Color.White
        CobhamPalette(
            bg = bg,
            surface = surface,
            surfaceElevated = surfaceElevated,
            card = white.copy(alpha = (preset.glassAlpha * 0.28f).coerceIn(0.06f, 0.14f)),
            border = white.copy(alpha = 0.10f),
            textPrimary = white,
            textSecondary = white.copy(alpha = 0.68f),
            textMuted = white.copy(alpha = 0.44f),
            accent = resolvedAccent,
            accentSoft = resolvedAccentSoft,
            isLight = false,
            gradientStart = gradStart,
            gradientEnd = gradEnd,
            glassAlpha = preset.glassAlpha,
            cardRadiusDp = preset.cardRadius,
            lyricGlow = preset.lyricGlow,
        )
    }
}

fun paletteFor(bgStyle: BackgroundStyle, accent: AccentPreset): CobhamPalette {
    val white = Color.White
    return when (bgStyle) {
        BackgroundStyle.OBSIDIAN -> CobhamPalette(
            bg = Color(0xFF0E0E11),
            surface = Color(0xFF1C1C21),
            surfaceElevated = Color(0xFF25252C),
            card = white.copy(alpha = 0.06f),
            border = white.copy(alpha = 0.09f),
            textPrimary = white,
            textSecondary = white.copy(alpha = 0.66f),
            textMuted = white.copy(alpha = 0.42f),
            accent = accent.primary,
            accentSoft = accent.soft,
        )
        BackgroundStyle.MIDNIGHT -> CobhamPalette(
            bg = Color(0xFF0A0F1C),
            surface = Color(0xFF141C2E),
            surfaceElevated = Color(0xFF1C2740),
            card = white.copy(alpha = 0.06f),
            border = white.copy(alpha = 0.09f),
            textPrimary = white,
            textSecondary = white.copy(alpha = 0.66f),
            textMuted = white.copy(alpha = 0.42f),
            accent = accent.primary,
            accentSoft = accent.soft,
        )
        BackgroundStyle.OLED -> CobhamPalette(
            bg = Color(0xFF000000),
            surface = Color(0xFF121214),
            surfaceElevated = Color(0xFF1B1B1F),
            card = white.copy(alpha = 0.06f),
            border = white.copy(alpha = 0.09f),
            textPrimary = white,
            textSecondary = white.copy(alpha = 0.66f),
            textMuted = white.copy(alpha = 0.42f),
            accent = accent.primary,
            accentSoft = accent.soft,
        )
    }
}

@Composable
fun CobhamMusicTheme(
    backgroundStyle: BackgroundStyle = BackgroundStyle.OBSIDIAN,
    accentPreset: AccentPreset = AccentPreset.COBHAM_RED,
    themePreset: ThemePresetSpec? = null,
    isLight: Boolean = false,
    accentOverride: Color? = null,
    content: @Composable () -> Unit,
) {
    val palette = if (themePreset != null) {
        paletteForPreset(themePreset, isLight, accentOverride)
    } else {
        paletteFor(backgroundStyle, accentPreset)
    }
    val scheme = if (palette.isLight) {
        lightColorScheme(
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
    } else {
        darkColorScheme(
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
    }
    CompositionLocalProvider(LocalCobhamPalette provides palette) {
        MaterialTheme(
            colorScheme = scheme,
            content = content,
        )
    }
}

// --- Shared iOS-inspired Jetpack Compose Design Primitives ---

@Composable
fun IosSegmentedControl(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalCobhamPalette.current
    val trackBg = if (palette.isLight) Color.Black.copy(alpha = 0.07f) else Color.White.copy(alpha = 0.09f)
    val activeBg = if (palette.isLight) Color.White else Color.White.copy(alpha = 0.18f)
    Row(
        modifier = modifier
            .clip(RoundedCornerShape(10.dp))
            .background(trackBg)
            .pointerInput(options.size, selectedIndex) {
                var accum = 0f
                detectHorizontalDragGestures(
                    onDragStart = { accum = 0f },
                    onDragEnd = {
                        if (accum > 24f && selectedIndex < options.lastIndex) {
                            onSelect(selectedIndex + 1)
                        } else if (accum < -24f && selectedIndex > 0) {
                            onSelect(selectedIndex - 1)
                        }
                        accum = 0f
                    },
                    onHorizontalDrag = { _, dragAmount -> accum += dragAmount },
                )
            }
            .padding(3.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        options.forEachIndexed { index, label ->
            val selected = index == selectedIndex
            Box(
                modifier = Modifier
                    .clip(RoundedCornerShape(8.dp))
                    .background(if (selected) activeBg else Color.Transparent)
                    .clickable { onSelect(index) }
                    .padding(horizontal = 12.dp, vertical = 6.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = label,
                    color = if (selected) palette.textPrimary else palette.textSecondary,
                    fontSize = 13.sp,
                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                    maxLines = 1,
                    softWrap = false,
                )
            }
        }
    }
}

/**
 * Slim Apple Music / iOS-style interactive slider replacing the bulky 16dp Material 3 Slider.
 */
@Composable
fun IosSlider(
    value: Float,
    valueRange: ClosedFloatingPointRange<Float>,
    onValueChange: (Float) -> Unit,
    onValueChangeFinished: (() -> Unit)? = null,
    activeColor: Color = Color.White,
    inactiveColor: Color = Color.White.copy(alpha = 0.22f),
    thumbColor: Color = Color.White,
    modifier: Modifier = Modifier,
) {
    val span = (valueRange.endInclusive - valueRange.start).coerceAtLeast(0.0001f)
    val fraction = ((value - valueRange.start) / span).coerceIn(0f, 1f)
    var dragging by remember { mutableStateOf(false) }
    val latestOnChange by rememberUpdatedState(onValueChange)
    val latestOnFinished by rememberUpdatedState(onValueChangeFinished)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(28.dp)
            .pointerInput(valueRange) {
                detectTapGestures { offset ->
                    val frac = (offset.x / size.width.toFloat().coerceAtLeast(1f)).coerceIn(0f, 1f)
                    latestOnChange(valueRange.start + frac * span)
                    latestOnFinished?.invoke()
                }
            }
            .pointerInput(valueRange) {
                detectHorizontalDragGestures(
                    onDragStart = { offset ->
                        dragging = true
                        val frac = (offset.x / size.width.toFloat().coerceAtLeast(1f)).coerceIn(0f, 1f)
                        latestOnChange(valueRange.start + frac * span)
                    },
                    onDragEnd = {
                        dragging = false
                        latestOnFinished?.invoke()
                    },
                    onDragCancel = {
                        dragging = false
                        latestOnFinished?.invoke()
                    },
                    onHorizontalDrag = { change, _ ->
                        change.consume()
                        val frac = (change.position.x / size.width.toFloat().coerceAtLeast(1f)).coerceIn(0f, 1f)
                        latestOnChange(valueRange.start + frac * span)
                    },
                )
            },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(modifier = Modifier.fillMaxWidth().height(28.dp)) {
            val trackH = if (dragging) 5.5.dp.toPx() else 3.5.dp.toPx()
            val thumbR = if (dragging) 7.5.dp.toPx() else 5.5.dp.toPx()
            val padX = thumbR
            val usableW = (size.width - padX * 2f).coerceAtLeast(1f)
            val cy = size.height / 2f
            val thumbX = padX + usableW * fraction

            drawRoundRect(
                color = inactiveColor,
                topLeft = Offset(padX, cy - trackH / 2f),
                size = Size(usableW, trackH),
                cornerRadius = CornerRadius(trackH / 2f, trackH / 2f),
            )
            drawRoundRect(
                color = activeColor,
                topLeft = Offset(padX, cy - trackH / 2f),
                size = Size((thumbX - padX).coerceAtLeast(0f), trackH),
                cornerRadius = CornerRadius(trackH / 2f, trackH / 2f),
            )
            drawCircle(
                color = thumbColor,
                radius = thumbR,
                center = Offset(thumbX, cy),
            )
        }
    }
}

/**
 * Smooth horizontal pill strip that works reliably with touch swipes, mouse drags, and
 * mouse-wheel scrolling (important on Waydroid, tablets, and Chromebooks).
 */
@Composable
fun IosHorizontalPillRow(
    modifier: Modifier = Modifier,
    horizontalPaddingDp: Int = 16,
    content: @Composable RowScope.() -> Unit,
) {
    val scrollState = rememberScrollState()
    val scope = rememberCoroutineScope()
    Row(
        modifier = modifier
            .fillMaxWidth()
            .pointerInput(scrollState) {
                awaitPointerEventScope {
                    while (true) {
                        val event = awaitPointerEvent()
                        if (event.type == PointerEventType.Scroll) {
                            val delta = event.changes.firstOrNull()?.scrollDelta ?: Offset.Zero
                            val px = (delta.y + delta.x) * 72f
                            if (px != 0f) {
                                scope.launch { scrollState.scrollBy(px) }
                            }
                        }
                    }
                }
            }
            .horizontalScroll(scrollState)
            .padding(horizontal = horizontalPaddingDp.dp, vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
        content = content,
    )
}

@Composable
fun IosPillChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    useAccentWhenSelected: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val palette = LocalCobhamPalette.current
    val bg = when {
        selected && useAccentWhenSelected -> palette.accent
        selected -> palette.textPrimary
        else -> palette.card
    }
    val fg = when {
        selected && useAccentWhenSelected -> Color.White
        selected -> palette.bg
        else -> palette.textPrimary
    }
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(10.dp))
            .background(bg)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 7.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            color = fg,
            fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
        )
    }
}

@Composable
fun IosSectionHeader(
    title: String,
    modifier: Modifier = Modifier,
) {
    val palette = LocalCobhamPalette.current
    Text(
        text = title.uppercase(),
        color = palette.textMuted,
        fontSize = 12.sp,
        fontWeight = FontWeight.SemiBold,
        letterSpacing = 0.6.sp,
        modifier = modifier.padding(start = 16.dp, end = 16.dp, bottom = 6.dp),
    )
}

@Composable
fun IosGroupedCard(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    val palette = LocalCobhamPalette.current
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(palette.surface)
            .border(0.5.dp, palette.border, RoundedCornerShape(14.dp)),
        content = content,
    )
}

@Composable
fun IosRowDivider(insetStart: Boolean = true) {
    val palette = LocalCobhamPalette.current
    HorizontalDivider(
        modifier = Modifier.padding(start = if (insetStart) 54.dp else 16.dp),
        thickness = 0.5.dp,
        color = palette.border,
    )
}

@Composable
fun IosIconBadge(
    icon: ImageVector,
    tint: Color = LocalCobhamPalette.current.accent,
) {
    Box(
        modifier = Modifier
            .size(28.dp)
            .clip(RoundedCornerShape(7.dp))
            .background(tint.copy(alpha = 0.15f)),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = tint,
            modifier = Modifier.size(17.dp),
        )
    }
}

@Composable
fun IosNavRow(
    icon: ImageVector,
    title: String,
    value: String? = null,
    valueColor: Color? = null,
    iconTint: Color = LocalCobhamPalette.current.accent,
    showChevron: Boolean = true,
    onClick: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IosIconBadge(icon = icon, tint = iconTint)
        Spacer(Modifier.width(12.dp))
        Text(
            text = title,
            color = palette.textPrimary,
            fontSize = 15.sp,
            fontWeight = FontWeight.Medium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        if (!value.isNullOrBlank()) {
            Spacer(Modifier.width(8.dp))
            Text(
                text = value,
                color = valueColor ?: palette.textSecondary,
                fontSize = 13.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (showChevron) {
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

@Composable
fun IosToggleRow(
    icon: ImageVector,
    title: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    iconTint: Color = LocalCobhamPalette.current.accent,
) {
    val palette = LocalCobhamPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { onCheckedChange(!checked) }
            .padding(horizontal = 14.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IosIconBadge(icon = icon, tint = iconTint)
        Spacer(Modifier.width(12.dp))
        Text(
            text = title,
            color = palette.textPrimary,
            fontSize = 15.sp,
            fontWeight = FontWeight.Medium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        Spacer(Modifier.width(8.dp))
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = Color.White,
                checkedTrackColor = palette.accent,
                uncheckedThumbColor = Color.White.copy(alpha = 0.85f),
                uncheckedTrackColor = Color.White.copy(alpha = 0.16f),
                uncheckedBorderColor = Color.Transparent,
            ),
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun <T> IosSelectionSheet(
    title: String,
    options: List<Pair<T, String>>,
    selected: T,
    onSelect: (T) -> Unit,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = palette.surface,
        contentColor = palette.textPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 28.dp),
        ) {
            Text(
                text = title,
                color = palette.textPrimary,
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.padding(horizontal = 18.dp, vertical = 8.dp),
            )
            Spacer(Modifier.height(4.dp))
            LazyColumn(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(palette.surfaceElevated),
            ) {
                items(options.size) { idx ->
                    val (value, label) = options[idx]
                    val active = value == selected
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable {
                                onSelect(value)
                                onDismiss()
                            }
                            .padding(horizontal = 16.dp, vertical = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = label,
                            color = if (active) palette.accent else palette.textPrimary,
                            fontSize = 15.sp,
                            fontWeight = if (active) FontWeight.SemiBold else FontWeight.Normal,
                            modifier = Modifier.weight(1f),
                        )
                        if (active) {
                            Icon(
                                imageVector = Icons.Rounded.Check,
                                contentDescription = null,
                                tint = palette.accent,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                    }
                    if (idx < options.lastIndex) {
                        HorizontalDivider(
                            modifier = Modifier.padding(start = 16.dp),
                            thickness = 0.5.dp,
                            color = palette.border,
                        )
                    }
                }
            }
        }
    }
}
