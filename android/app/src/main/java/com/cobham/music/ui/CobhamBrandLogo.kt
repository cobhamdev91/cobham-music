package com.cobham.music.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.cobham.music.core.AppIconChoice
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.sin

/**
 * Renders the selected Cobham Music app icon variant using its dedicated Compose preview
 * bitmap (`R.drawable.icon_preview_*`, safe on API 26+ adaptive icon builds) with an optional
 * live unclipped vector seasonal accessory matching Desktop `src/seasonal.rs:paint_logo_overlay`.
 */
@Composable
fun CobhamBrandLogo(
    choice: AppIconChoice,
    occasionId: String?,
    size: Dp,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = size * 0.24f,
    borderColor: Color = Color.White.copy(alpha = 0.14f),
    borderWidth: Dp = 0.75.dp,
) {
    val shape = RoundedCornerShape(cornerRadius)
    Box(
        modifier = modifier
            .size(size)
            .graphicsLayer { clip = false },
    ) {
        Image(
            painter = painterResource(choice.previewRes),
            contentDescription = choice.label,
            contentScale = ContentScale.Crop,
            modifier = Modifier
                .fillMaxSize()
                .clip(shape)
                .border(borderWidth, borderColor, shape),
        )
        if (!occasionId.isNullOrBlank()) {
            Canvas(
                modifier = Modifier
                    .fillMaxSize()
                    .graphicsLayer { clip = false },
            ) {
                drawSeasonalLogoOverlay(occasionId)
            }
        }
    }
}

private fun DrawScope.drawSeasonalLogoOverlay(occasionId: String) {
    val s = min(size.width, size.height)
    if (s < 8f) return

    fun pt(u: Float, v: Float) = Offset(u * size.width, v * size.height)

    fun fillPolygon(points: List<Offset>, color: Color) {
        if (points.size < 3) return
        val path = Path().apply {
            moveTo(points[0].x, points[0].y)
            for (i in 1 until points.size) {
                lineTo(points[i].x, points[i].y)
            }
            close()
        }
        drawPath(path = path, color = color)
    }

    fun paintBlossom(center: Offset, radius: Float, petal: Color, core: Color) {
        for (i in 0 until 5) {
            val a = i * (2.0 * PI / 5.0) - (PI * 0.5)
            val p = Offset(
                center.x + (cos(a) * radius * 0.58f).toFloat(),
                center.y + (sin(a) * radius * 0.58f).toFloat(),
            )
            drawCircle(color = petal, radius = radius * 0.48f, center = p)
        }
        drawCircle(color = core, radius = radius * 0.34f, center = center)
    }

    fun paintSparkle(center: Offset, r: Float, color: Color) {
        val w = (r * 0.24f).coerceAtLeast(1f)
        drawLine(
            color = color,
            start = Offset(center.x - r, center.y),
            end = Offset(center.x + r, center.y),
            strokeWidth = w,
            cap = StrokeCap.Round,
        )
        drawLine(
            color = color,
            start = Offset(center.x, center.y - r),
            end = Offset(center.x, center.y + r),
            strokeWidth = w,
            cap = StrokeCap.Round,
        )
        drawCircle(color = Color.White, radius = r * 0.28f, center = center)
    }

    fun paintStar5(center: Offset, outer: Float, inner: Float, color: Color) {
        val pts = ArrayList<Offset>(10)
        for (i in 0 until 10) {
            val r = if (i % 2 == 0) outer else inner
            val a = i * (PI / 5.0) - (PI * 0.5)
            pts.add(Offset(center.x + (cos(a) * r).toFloat(), center.y + (sin(a) * r).toFloat()))
        }
        fillPolygon(pts, color)
    }

    when (occasionId) {
        "winter" -> {
            val snow = Color(245, 250, 255, 245)
            val shade = Color(186, 224, 255, 200)
            fillPolygon(
                listOf(
                    pt(0.08f, 0.08f), pt(0.24f, 0.0f), pt(0.76f, 0.0f),
                    pt(0.92f, 0.08f), pt(0.88f, 0.21f), pt(0.12f, 0.21f),
                ),
                shade,
            )
            val puffs = listOf(
                Triple(0.18f, 0.10f, 0.10f), Triple(0.32f, 0.07f, 0.115f), Triple(0.49f, 0.08f, 0.12f),
                Triple(0.66f, 0.07f, 0.11f), Triple(0.82f, 0.10f, 0.095f), Triple(0.24f, 0.16f, 0.07f),
                Triple(0.42f, 0.17f, 0.075f), Triple(0.61f, 0.15f, 0.065f), Triple(0.76f, 0.16f, 0.06f),
            )
            for ((u, v, r) in puffs) {
                drawCircle(color = snow, radius = s * r, center = pt(u, v))
            }
            paintSparkle(pt(0.84f, 0.30f), s * 0.075f, Color(165, 230, 255, 240))
        }

        "christmas" -> {
            val red = Color(220, 38, 52)
            val redDark = Color(172, 24, 38)
            val fur = Color(250, 250, 252)
            val shadow = Color(0, 0, 0, 65)
            drawCircle(color = shadow, radius = s * 0.21f, center = pt(0.76f, 0.19f))
            fillPolygon(listOf(pt(0.45f, 0.18f), pt(0.92f, 0.16f), pt(0.82f, -0.14f)), red)
            fillPolygon(listOf(pt(0.74f, -0.12f), pt(1.03f, 0.03f), pt(0.88f, 0.08f)), redDark)
            val brim = listOf(
                Triple(0.48f, 0.18f, 0.075f), Triple(0.59f, 0.17f, 0.082f),
                Triple(0.71f, 0.165f, 0.082f), Triple(0.83f, 0.17f, 0.08f),
                Triple(0.93f, 0.185f, 0.072f),
            )
            for ((u, v, r) in brim) {
                drawCircle(color = fur, radius = s * r, center = pt(u, v))
            }
            drawCircle(color = fur, radius = s * 0.085f, center = pt(1.02f, 0.03f))
        }

        "tet" -> {
            paintBlossom(pt(0.82f, 0.12f), s * 0.13f, Color(255, 208, 46), Color(217, 119, 6))
            paintBlossom(pt(0.64f, 0.08f), s * 0.095f, Color(255, 138, 174), Color(255, 218, 92))
        }

        "spring" -> {
            paintBlossom(pt(0.82f, 0.12f), s * 0.125f, Color(255, 182, 208), Color(251, 113, 133))
            paintBlossom(pt(0.64f, 0.10f), s * 0.09f, Color(255, 214, 228), Color(244, 114, 182))
        }

        "summer" -> {
            val c = pt(0.86f, 0.12f)
            val sun = Color(255, 204, 51)
            val core = Color(255, 232, 128)
            drawCircle(color = Color(255, 196, 46, 95), radius = s * 0.16f, center = c)
            for (i in 0 until 8) {
                val a = i * (2.0 * PI / 8.0)
                val dx = cos(a).toFloat()
                val dy = sin(a).toFloat()
                drawLine(
                    color = sun,
                    start = Offset(c.x + dx * s * 0.135f, c.y + dy * s * 0.135f),
                    end = Offset(c.x + dx * s * 0.215f, c.y + dy * s * 0.215f),
                    strokeWidth = (s * 0.032f).coerceAtLeast(1.2f),
                    cap = StrokeCap.Round,
                )
            }
            drawCircle(color = sun, radius = s * 0.11f, center = c)
            drawCircle(color = core, radius = s * 0.068f, center = c)
        }

        "autumn" -> {
            val leaf = Color(234, 88, 12)
            val tip = Color(251, 191, 36)
            drawCircle(color = Color(234, 88, 12, 80), radius = s * 0.11f, center = pt(0.83f, 0.14f))
            fillPolygon(
                listOf(
                    pt(0.83f, -0.02f), pt(0.88f, 0.09f), pt(0.99f, 0.07f),
                    pt(0.91f, 0.16f), pt(0.96f, 0.24f), pt(0.85f, 0.21f),
                    pt(0.83f, 0.28f), pt(0.81f, 0.21f), pt(0.70f, 0.24f),
                    pt(0.75f, 0.16f), pt(0.67f, 0.07f), pt(0.78f, 0.09f),
                ),
                leaf,
            )
            drawCircle(color = tip, radius = s * 0.045f, center = pt(0.83f, 0.13f))
        }

        "mid_autumn" -> {
            val c = pt(0.84f, 0.13f)
            drawCircle(color = Color(253, 224, 71, 60), radius = s * 0.18f, center = c)
            drawCircle(color = Color(253, 224, 71), radius = s * 0.125f, center = c)
            drawCircle(color = Color(18, 22, 42), radius = s * 0.105f, center = pt(0.89f, 0.095f))
            paintSparkle(pt(0.66f, 0.11f), s * 0.065f, Color(254, 240, 138))
        }

        "halloween" -> {
            val hat = Color(88, 28, 135)
            val band = Color(249, 115, 22)
            val brim = Color(66, 20, 104)
            fillPolygon(listOf(pt(0.46f, 0.17f), pt(0.98f, 0.19f), pt(0.76f, -0.18f)), hat)
            drawLine(
                color = brim,
                start = pt(0.40f, 0.18f),
                end = pt(1.03f, 0.20f),
                strokeWidth = (s * 0.08f).coerceAtLeast(2.2f),
                cap = StrokeCap.Round,
            )
            drawLine(
                color = band,
                start = pt(0.55f, 0.13f),
                end = pt(0.90f, 0.145f),
                strokeWidth = (s * 0.045f).coerceAtLeast(1.5f),
                cap = StrokeCap.Round,
            )
            val bc = pt(0.72f, 0.14f)
            val bw = s * 0.06f
            val bh = s * 0.05f
            drawRoundRect(
                color = Color(253, 224, 71),
                topLeft = Offset(bc.x - bw * 0.5f, bc.y - bh * 0.5f),
                size = Size(bw, bh),
                cornerRadius = CornerRadius(1.5f, 1.5f),
            )
        }

        "valentine" -> {
            val c = pt(0.83f, 0.14f)
            val r = s * 0.082f
            val heart = Color(244, 63, 94)
            drawCircle(color = Color(244, 63, 94, 70), radius = s * 0.15f, center = c)
            drawCircle(color = heart, radius = r, center = Offset(c.x - r * 0.65f, c.y - r * 0.35f))
            drawCircle(color = heart, radius = r, center = Offset(c.x + r * 0.65f, c.y - r * 0.35f))
            fillPolygon(
                listOf(
                    Offset(c.x - r * 1.55f, c.y - r * 0.05f),
                    Offset(c.x + r * 1.55f, c.y - r * 0.05f),
                    Offset(c.x, c.y + r * 1.75f),
                ),
                heart,
            )
        }

        "womens_day" -> {
            drawCircle(color = Color(34, 197, 94), radius = s * 0.06f, center = pt(0.74f, 0.18f))
            paintBlossom(pt(0.83f, 0.12f), s * 0.125f, Color(244, 114, 182), Color(190, 24, 93))
        }

        "teachers_day" -> {
            paintBlossom(pt(0.83f, 0.13f), s * 0.135f, Color(250, 204, 21), Color(120, 53, 15))
        }

        "birthday" -> {
            val hat = Color(236, 72, 153)
            val stripe = Color(250, 204, 21)
            fillPolygon(listOf(pt(0.56f, 0.19f), pt(0.95f, 0.14f), pt(0.72f, -0.17f)), hat)
            drawLine(
                color = stripe,
                start = pt(0.62f, 0.09f),
                end = pt(0.89f, 0.05f),
                strokeWidth = (s * 0.04f).coerceAtLeast(1.2f),
                cap = StrokeCap.Round,
            )
            drawCircle(color = stripe, radius = s * 0.065f, center = pt(0.72f, -0.17f))
            drawCircle(color = Color(56, 189, 248), radius = s * 0.04f, center = pt(0.14f, 0.16f))
            drawCircle(color = stripe, radius = s * 0.036f, center = pt(0.92f, 0.34f))
        }

        "new_year" -> {
            paintSparkle(pt(0.82f, 0.12f), s * 0.15f, Color(253, 224, 71))
            paintSparkle(pt(0.64f, 0.08f), s * 0.08f, Color(251, 146, 60))
        }

        "hung_kings" -> {
            val c = pt(0.83f, 0.13f)
            drawCircle(color = Color(245, 158, 11, 75), radius = s * 0.16f, center = c)
            paintSparkle(c, s * 0.12f, Color(252, 211, 77))
        }

        "national_day" -> {
            val c = pt(0.83f, 0.13f)
            drawCircle(color = Color(218, 37, 29), radius = s * 0.14f, center = c)
            paintStar5(c, s * 0.095f, s * 0.04f, Color(255, 222, 0))
        }
    }
}
