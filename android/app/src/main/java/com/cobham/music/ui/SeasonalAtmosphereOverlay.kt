package com.cobham.music.ui

import android.content.Context
import android.os.PowerManager
import android.provider.Settings
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.EffectIntensityOption
import com.cobham.music.core.LunarDate
import com.cobham.music.core.OccasionSpec
import com.cobham.music.core.parseHexColor
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.pow
import kotlin.math.sin

private fun fract(x: Double): Double = x - floor(x)

/**
 * Lightweight, strictly non-interactive Jetpack Compose Canvas atmosphere overlay rendering
 * all 12 seasonal, Vietnamese lunar/solar holiday, and birthday particle families.
 * Respects Android Battery Saver (`PowerManager.isPowerSaveMode`) and system animator scale.
 */
@Composable
fun SeasonalAtmosphereOverlay(
    occasion: OccasionSpec?,
    intensity: EffectIntensityOption,
    subtleScale: Float = 1f,
    modifier: Modifier = Modifier,
) {
    if (occasion == null) return
    val context = LocalContext.current
    val powerSaver = remember(context) {
        (context.getSystemService(Context.POWER_SERVICE) as? PowerManager)?.isPowerSaveMode == true
    }
    val animDisabled = remember(context) {
        runCatching {
            Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
        }.getOrDefault(false)
    }
    if (powerSaver || animDisabled) return

    val colors = remember(occasion.colorsHex) {
        val parsed = occasion.colorsHex.map { parseHexColor(it, Color.White) }
        if (parsed.isEmpty()) listOf(Color.White) else parsed
    }
    val count = remember(occasion, intensity, subtleScale) {
        (intensity.maxParticles * occasion.defaultDensity * subtleScale).toInt().coerceAtLeast(6)
    }
    val opacityBase = intensity.opacityScale * subtleScale

    var timeSecs by remember(occasion.id) { mutableFloatStateOf(0f) }
    LaunchedEffect(occasion.id, intensity) {
        val startNanos = withFrameNanos { it }
        while (true) {
            withFrameNanos { frameNanos ->
                timeSecs = ((frameNanos - startNanos) / 1_000_000_000.0).toFloat()
            }
        }
    }

    Canvas(modifier = modifier.fillMaxSize()) {
        val w = size.width.toDouble()
        val h = size.height.toDouble()
        if (w <= 0.0 || h <= 0.0) return@Canvas
        val t = timeSecs.toDouble()

        for (i in 0 until count) {
            val seed = i * 1.61803398875
            val h1 = fract(sin(seed * 12.9898) * 43_758.5453)
            val h2 = fract(sin((seed + 1.7) * 78.233) * 19_134.312)
            val h3 = fract(sin((seed + 3.1) * 39.425) * 28_411.771)
            val h4 = fract(sin((seed + 5.3) * 91.113) * 15_731.901)

            val color = colors[i % colors.size]
            val depth = 0.45 + h3 * 0.75
            val speed = occasion.driftSpeed.toDouble().coerceAtLeast(0.08) * (0.55 + h2 * 0.85) * 0.085
            val swayAmp = occasion.swayAmplitude.toDouble() * (14.0 + h4 * 24.0) * density

            drawSeasonalParticle(
                kind = occasion.particleKind,
                w = w,
                h = h,
                t = t,
                index = i,
                h1 = h1,
                h2 = h2,
                h3 = h3,
                h4 = h4,
                depth = depth,
                speed = speed,
                swayAmp = swayAmp,
                color = color,
                opacityBase = opacityBase,
            )
        }
    }
}

private fun DrawScope.drawSeasonalParticle(
    kind: String,
    w: Double,
    h: Double,
    t: Double,
    index: Int,
    h1: Double,
    h2: Double,
    h3: Double,
    h4: Double,
    depth: Double,
    speed: Double,
    swayAmp: Double,
    color: Color,
    opacityBase: Float,
) {
    val dpScale = density.toDouble()
    when (kind) {
        "sunbeams" -> {
            val x = (h1 * w + sin(t * 0.25 + h2 * 6.28) * 26.0 * dpScale).toFloat()
            val y = (h2 * h * 0.65 + cos(t * 0.20 + h1 * 6.28) * 20.0 * dpScale).toFloat()
            val pulse = (0.45 + 0.55 * sin(t * (0.7 + h3) + h4 * 6.28)).toFloat()
            val radius = ((18.0 + h3 * 40.0) * depth * dpScale).toFloat()
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(
                        color.copy(alpha = (0.20f * pulse * opacityBase).coerceAtMost(0.28f)),
                        Color.Transparent,
                    ),
                    center = Offset(x, y),
                    radius = radius,
                ),
                radius = radius,
                center = Offset(x, y),
            )
        }

        "lanterns" -> {
            val progress = fract(h2 + t * speed * 0.55)
            val y = (h * (1.08 - progress * 1.18)).toFloat()
            val x = (fract(h1 + sin(t * 0.45 + h3 * 6.28) * 0.03) * w).toFloat()
            val r = ((7.0 + h3 * 7.0) * depth * dpScale).toFloat()
            val flicker = (0.78 + 0.22 * sin(t * 3.2 + h4 * 6.28)).toFloat()
            val glowR = r * 2.6f
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(
                        color.copy(alpha = (0.34f * flicker * opacityBase).coerceAtMost(0.45f)),
                        Color.Transparent,
                    ),
                    center = Offset(x, y),
                    radius = glowR,
                ),
                radius = glowR,
                center = Offset(x, y),
            )
            drawRoundRect(
                color = color.copy(alpha = (0.72f * flicker * opacityBase).coerceAtMost(0.88f)),
                topLeft = Offset(x - r * 0.72f, y - r),
                size = Size(r * 1.44f, r * 1.9f),
                cornerRadius = CornerRadius(r * 0.55f, r * 0.55f),
            )
        }

        "hearts" -> {
            val progress = fract(h2 + t * speed * 0.65)
            val y = (h * (1.06 - progress * 1.14)).toFloat()
            val x = (h1 * w + sin(t * (0.9 + h3 * 0.5) + h4 * 6.28) * swayAmp).toFloat()
            val s = ((6.0 + h3 * 6.0) * depth * dpScale).toFloat()
            val alpha = ((0.28f + 0.36f * sin(progress * PI).toFloat()) * opacityBase).coerceIn(0f, 0.70f)
            val path = Path().apply {
                moveTo(x, y + s * 0.68f)
                cubicTo(x - s * 1.1f, y + s * 0.1f, x - s * 1.1f, y - s * 0.85f, x, y - s * 0.25f)
                cubicTo(x + s * 1.1f, y - s * 0.85f, x + s * 1.1f, y + s * 0.1f, x, y + s * 0.68f)
                close()
            }
            drawPath(path = path, color = color.copy(alpha = alpha))
        }

        "fireflies" -> {
            val x = (fract(h1 + sin(t * (0.28 + h2 * 0.22) + h4 * 6.28) * 0.14) * w).toFloat()
            val y = (fract(h2 + cos(t * (0.24 + h3 * 0.20) + h1 * 6.28) * 0.12) * h).toFloat()
            val pulse = (0.25 + 0.75 * (0.5 + 0.5 * sin(t * (1.8 + h4 * 2.2) + h3 * 6.28)).pow(2.0)).toFloat()
            val r = ((5.0 + h3 * 8.0) * depth * dpScale).toFloat()
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(
                        color.copy(alpha = (0.52f * pulse * opacityBase).coerceAtMost(0.65f)),
                        Color.Transparent,
                    ),
                    center = Offset(x, y),
                    radius = r * 2.2f,
                ),
                radius = r * 2.2f,
                center = Offset(x, y),
            )
        }

        "fireworks" -> {
            val cycle = 2.6 + h2 * 1.8
            val phase = fract((t + h1 * cycle) / cycle)
            val burstIdx = index % 5
            val cx = (0.16 + burstIdx * 0.17 + sin(h4 * 9.0) * 0.05) * w
            val cy = (0.14 + h3 * 0.36) * h
            val angle = index * 2.39996 + h4 * 6.28
            val spread = phase * (44.0 + h2 * 52.0) * dpScale
            val px = (cx + cos(angle) * spread).toFloat()
            val py = (cy + sin(angle) * spread + phase * phase * 22.0 * dpScale).toFloat()
            val fade = (1.0 - phase).coerceAtLeast(0.0).toFloat()
            val r = ((2.2 + h3 * 2.6) * (0.4 + 0.6 * fade) * dpScale).toFloat()
            drawCircle(
                color = color.copy(alpha = (fade * 0.78f * opacityBase).coerceAtMost(0.85f)),
                radius = r,
                center = Offset(px, py),
            )
        }

        "snowflakes" -> {
            val progress = fract(h2 + t * speed * 0.75)
            val y = (-12.0 * dpScale + progress * (h + 24.0 * dpScale)).toFloat()
            val x = (fract(h1 + sin(t * (0.6 + h3 * 0.4) + h4 * 6.28) * 0.04) * w).toFloat()
            val r = ((2.0 + h3 * 4.2) * depth * dpScale).toFloat()
            val alpha = ((0.30f + h3.toFloat() * 0.42f) * opacityBase).coerceAtMost(0.75f)
            drawCircle(color = color.copy(alpha = alpha), radius = r, center = Offset(x, y))
        }

        "confetti" -> {
            val progress = fract(h2 + t * speed * 1.15)
            val y = (-16.0 * dpScale + progress * (h + 32.0 * dpScale)).toFloat()
            val x = (h1 * w + sin(t * (1.8 + h3) + h4 * 6.28) * swayAmp).toFloat()
            val spin = t * (2.2 + h4 * 2.4) + h1 * 6.28
            val rw = ((5.0 + h3 * 4.5) * depth * dpScale).toFloat()
            val rh = rw * (0.38f + 0.45f * abs(cos(spin)).toFloat())
            val alpha = (0.68f * opacityBase).coerceAtMost(0.82f)
            rotate(degrees = (spin * 34.0).toFloat(), pivot = Offset(x, y)) {
                drawRoundRect(
                    color = color.copy(alpha = alpha),
                    topLeft = Offset(x - rw / 2f, y - rh / 2f),
                    size = Size(rw, rh),
                    cornerRadius = CornerRadius(1.5f * density, 1.5f * density),
                )
            }
        }

        "petals_tet" -> {
            val progress = fract(h2 + t * speed * 0.85)
            val y = (-18.0 * dpScale + progress * (h + 36.0 * dpScale)).toFloat()
            val x = (h1 * w + sin(t * (0.95 + h3 * 0.5) + h4 * 6.28) * swayAmp).toFloat()
            val rotDeg = ((t * (0.8 + h4 * 0.9) + h1 * 6.28) * 57.2958).toFloat()
            val r = ((3.4 + h3 * 3.8) * depth * dpScale).toFloat()
            val alpha = ((0.45f + 0.30f * depth.toFloat()) * opacityBase).coerceAtMost(0.80f)
            rotate(degrees = rotDeg, pivot = Offset(x, y)) {
                for (p in 0 until 5) {
                    val a = p * (PI * 2.0 / 5.0)
                    val px = x + (cos(a) * r * 0.65).toFloat()
                    val py = y + (sin(a) * r * 0.65).toFloat()
                    drawOval(
                        color = color.copy(alpha = alpha),
                        topLeft = Offset(px - r * 0.55f, py - r * 0.42f),
                        size = Size(r * 1.1f, r * 0.84f),
                    )
                }
                drawCircle(
                    color = Color(0xFFFFF3B0).copy(alpha = alpha),
                    radius = r * 0.30f,
                    center = Offset(x, y),
                )
            }
        }

        else -> {
            // PetalsSakura, PetalsRose, AutumnLeaves, Sunflowers
            val progress = fract(h2 + t * speed * 0.85)
            val y = (-16.0 * dpScale + progress * (h + 32.0 * dpScale)).toFloat()
            val x = (h1 * w + sin(t * (1.0 + h3 * 0.5) + h4 * 6.28) * swayAmp).toFloat()
            val rotDeg = ((t * (1.1 + h4 * 1.2) + h2 * 6.28) * 57.2958).toFloat()
            val pw = ((5.0 + h3 * 6.5) * depth * dpScale).toFloat()
            val ph = pw * (if (kind == "autumn_leaves") 0.62f else 0.50f)
            val alpha = ((0.38f + 0.32f * depth.toFloat()) * opacityBase).coerceAtMost(0.76f)
            rotate(degrees = rotDeg, pivot = Offset(x, y)) {
                drawOval(
                    color = color.copy(alpha = alpha),
                    topLeft = Offset(x - pw / 2f, y - ph / 2f),
                    size = Size(pw, ph),
                )
            }
        }
    }
}

/**
 * Dismissible seasonal, holiday, or birthday greeting banner displayed on HomeScreen.
 */
@Composable
fun SeasonalGreetingBanner(
    occasion: OccasionSpec,
    lunar: LunarDate?,
    lang: AppLanguage,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val tint = parseHexColor(occasion.accentTintHex, Color(0xFFFF4261))
    val bg = parseHexColor(occasion.bannerBgHex, Color(0xFF1E1A26))

    Row(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(
                Brush.horizontalGradient(
                    colors = listOf(bg.copy(alpha = 0.95f), tint.copy(alpha = 0.34f)),
                ),
            )
            .border(1.dp, tint.copy(alpha = 0.35f), RoundedCornerShape(16.dp))
            .padding(horizontal = 14.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(40.dp)
                .clip(CircleShape)
                .background(tint.copy(alpha = 0.20f)),
            contentAlignment = Alignment.Center,
        ) {
            Text(text = occasion.emoji, fontSize = 22.sp)
        }
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(
                    text = occasion.name.localized(lang),
                    color = Color.White,
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (lunar != null && (occasion.id == "tet" || occasion.id == "mid_autumn" || occasion.id == "hung_kings")) {
                    Text(
                        text = "${lunar.day}/${lunar.month} ÂL",
                        color = tint,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.SemiBold,
                        modifier = Modifier
                            .clip(RoundedCornerShape(99.dp))
                            .background(tint.copy(alpha = 0.18f))
                            .padding(horizontal = 6.dp, vertical = 2.dp),
                    )
                }
            }
            Text(
                text = occasion.greeting.localized(lang),
                color = Color.White.copy(alpha = 0.85f),
                fontSize = 12.sp,
                lineHeight = 16.sp,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
        }
        Spacer(Modifier.width(8.dp))
        Box(
            modifier = Modifier
                .size(28.dp)
                .clip(CircleShape)
                .background(Color.White.copy(alpha = 0.10f))
                .clickable(onClick = onDismiss),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = Icons.Rounded.Close,
                contentDescription = null,
                tint = Color.White.copy(alpha = 0.78f),
                modifier = Modifier.size(16.dp),
            )
        }
    }
}

/**
 * Rotating vinyl record disc used by the `Spinning Vinyl` Now Playing style on Android.
 */
@Composable
fun SpinningVinylDisc(
    url: String,
    size: Dp,
    isPlaying: Boolean,
    accent: Color,
    modifier: Modifier = Modifier,
) {
    var angle by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(isPlaying) {
        if (!isPlaying) return@LaunchedEffect
        var lastNanos = withFrameNanos { it }
        while (true) {
            withFrameNanos { now ->
                val dt = ((now - lastNanos) / 1_000_000_000.0).toFloat().coerceIn(0f, 0.1f)
                lastNanos = now
                angle = (angle + dt * 24f) % 360f
            }
        }
    }

    Box(
        modifier = modifier
            .size(size)
            .graphicsLayer { rotationZ = angle },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val r = this.size.minDimension / 2f
            val center = Offset(this.size.width / 2f, this.size.height / 2f)
            drawCircle(
                brush = Brush.sweepGradient(
                    colors = listOf(
                        Color(0xFF141418),
                        Color(0xFF282830),
                        Color(0xFF101014),
                        Color(0xFF2B2B34),
                        Color(0xFF141418),
                    ),
                    center = center,
                ),
                radius = r,
                center = center,
            )
            for (ratio in floatArrayOf(0.92f, 0.84f, 0.76f)) {
                drawCircle(
                    color = Color.White.copy(alpha = 0.08f),
                    radius = r * ratio,
                    center = center,
                    style = androidx.compose.ui.graphics.drawscope.Stroke(width = 1f * density),
                )
            }
        }

        CoverArtwork(
            url = url,
            size = size * 0.60f,
            cornerRadius = size * 0.30f,
            imagePx = 640,
            modifier = Modifier
                .clip(CircleShape)
                .border(2.dp, accent.copy(alpha = 0.55f), CircleShape),
        )

        Box(
            modifier = Modifier
                .size((size * 0.08f).coerceAtLeast(12.dp))
                .clip(CircleShape)
                .background(Color.Black)
                .border(1.2.dp, Color.White.copy(alpha = 0.35f), CircleShape),
        )
    }
}
