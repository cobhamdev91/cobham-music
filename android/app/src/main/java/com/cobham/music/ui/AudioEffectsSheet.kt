package com.cobham.music.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Remove
import androidx.compose.material.icons.rounded.SpatialAudio
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.cobham.music.core.AppLanguage
import com.cobham.music.core.DspStatus
import com.cobham.music.core.L10n
import com.cobham.music.core.LocalCobhamPalette
import com.cobham.music.player.PlayerController
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AudioEffectsSheet(
    controller: PlayerController,
    lang: AppLanguage,
    onDismiss: () -> Unit,
) {
    val palette = LocalCobhamPalette.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val eq by controller.eqConfig.collectAsState()
    val space by controller.spaceConfig.collectAsState()
    val dspStatus by controller.dspStatus.collectAsState()
    val pitch by controller.pitchSemitones.collectAsState()
    val speed by controller.playbackSpeed.collectAsState()
    val catalog = controller.eqCatalog

    var selectedCategory by remember { mutableStateOf("all") }
    val filteredPresets = remember(selectedCategory, catalog) {
        if (selectedCategory == "all") catalog.presets else catalog.presets.filter { it.category == selectedCategory }
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.surface,
        contentColor = palette.textPrimary,
    ) {
        Column(modifier = Modifier.fillMaxWidth()) {
            // Top bar
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp, vertical = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Rounded.GraphicEq, null, tint = palette.accent)
                Spacer(Modifier.width(10.dp))
                Text(
                    text = L10n.t("audio_effects", lang),
                    color = palette.textPrimary,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Bold,
                    modifier = Modifier.weight(1f),
                )
                IconButton(onClick = onDismiss) {
                    Icon(Icons.Rounded.Close, null, tint = palette.textSecondary)
                }
            }

            // Live DSP badge
            val (dspText, dspColor) = when (dspStatus) {
                DspStatus.ACTIVE_DYNAMICS -> L10n.t("dsp_active", lang) to Color(0xFF10B981)
                DspStatus.ACTIVE_LEGACY -> L10n.t("dsp_legacy", lang) to Color(0xFF3B82F6)
                DspStatus.INACTIVE -> L10n.t("dsp_inactive", lang) to palette.textMuted
                DspStatus.UNAVAILABLE -> L10n.t("dsp_unavailable", lang) to Color(0xFFF59E0B)
            }
            Row(
                modifier = Modifier
                    .padding(horizontal = 18.dp, vertical = 6.dp)
                    .clip(RoundedCornerShape(20.dp))
                    .background(dspColor.copy(alpha = 0.16f))
                    .padding(horizontal = 12.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .size(8.dp)
                        .clip(CircleShape)
                        .background(dspColor),
                )
                Spacer(Modifier.width(8.dp))
                Text(text = dspText, color = dspColor, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            }

            LazyColumn(
                modifier = Modifier.fillMaxWidth(),
                contentPadding = PaddingValues(horizontal = 18.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                // 1. Acoustic Spaces
                item(key = "spaces_section") {
                    Surface(
                        color = palette.surfaceElevated,
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Column(modifier = Modifier.padding(14.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Icon(Icons.Rounded.SpatialAudio, null, tint = palette.accent, modifier = Modifier.size(20.dp))
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    text = L10n.t("acoustic_space", lang),
                                    color = palette.textPrimary,
                                    fontSize = 16.sp,
                                    fontWeight = FontWeight.Bold,
                                )
                            }
                            Spacer(Modifier.height(10.dp))

                            // 2-column grid of 10 Acoustic Spaces
                            val rows = catalog.spaces.chunked(2)
                            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                rows.forEach { pair ->
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        pair.forEach { sp ->
                                            val active = space.spaceId == sp.id
                                            Column(
                                                modifier = Modifier
                                                    .weight(1f)
                                                    .clip(RoundedCornerShape(12.dp))
                                                    .background(if (active) palette.accentSoft else palette.surface)
                                                    .border(
                                                        width = 1.dp,
                                                        color = if (active) palette.accent else palette.border,
                                                        shape = RoundedCornerShape(12.dp),
                                                    )
                                                    .clickable { controller.selectAcousticSpace(sp.id) }
                                                    .padding(horizontal = 10.dp, vertical = 9.dp),
                                            ) {
                                                Text(
                                                    text = L10n.spaceName(sp.id, lang),
                                                    color = if (active) palette.accent else palette.textPrimary,
                                                    fontSize = 13.sp,
                                                    fontWeight = FontWeight.SemiBold,
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis,
                                                )
                                                Text(
                                                    text = L10n.spaceSubtitle(sp.id, lang),
                                                    color = palette.textMuted,
                                                    fontSize = 11.sp,
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis,
                                                )
                                            }
                                        }
                                        if (pair.size == 1) Spacer(Modifier.weight(1f))
                                    }
                                }
                            }

                            if (space.spaceId != "off") {
                                Spacer(Modifier.height(12.dp))
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(L10n.t("reverb_depth", lang), color = palette.textSecondary, fontSize = 13.sp)
                                    Text(
                                        "${space.reverbMix.roundToInt()}%",
                                        color = palette.accent,
                                        fontSize = 13.sp,
                                        fontWeight = FontWeight.SemiBold,
                                    )
                                }
                                Slider(
                                    value = space.reverbMix,
                                    onValueChange = { controller.setReverbMix(it) },
                                    valueRange = 0f..100f,
                                    colors = SliderDefaults.colors(
                                        thumbColor = palette.accent,
                                        activeTrackColor = palette.accent,
                                    ),
                                )
                            }
                        }
                    }
                }

                // 2. 10-Band Equalizer
                item(key = "eq_section") {
                    Surface(
                        color = palette.surfaceElevated,
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Column(modifier = Modifier.padding(14.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Icon(Icons.Rounded.Tune, null, tint = palette.accent, modifier = Modifier.size(20.dp))
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    text = L10n.t("equalizer", lang),
                                    color = palette.textPrimary,
                                    fontSize = 16.sp,
                                    fontWeight = FontWeight.Bold,
                                    modifier = Modifier.weight(1f),
                                )
                                Switch(
                                    checked = eq.enabled,
                                    onCheckedChange = { controller.setEqEnabled(it) },
                                    colors = SwitchDefaults.colors(checkedTrackColor = palette.accent),
                                )
                            }

                            Spacer(Modifier.height(8.dp))

                            // Live Frequency Response Curve
                            EqCurveCanvas(
                                bands = eq.bands,
                                enabled = eq.enabled,
                                accent = palette.accent,
                                gridColor = palette.border,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(104.dp)
                                    .clip(RoundedCornerShape(12.dp))
                                    .background(palette.surface),
                            )

                            Spacer(Modifier.height(10.dp))

                            // Preset Category Filter
                            val cats = listOf(
                                "all" to L10n.t("cat_all", lang),
                                "genre" to L10n.t("cat_genre", lang),
                                "studio" to L10n.t("cat_studio", lang),
                                "headphone" to L10n.t("cat_headphone", lang),
                            )
                            LazyRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                items(cats) { (catId, label) ->
                                    FilterChip(
                                        selected = selectedCategory == catId,
                                        onClick = { selectedCategory = catId },
                                        label = { Text(label, fontSize = 12.sp) },
                                        colors = FilterChipDefaults.filterChipColors(
                                            selectedContainerColor = palette.accentSoft,
                                            selectedLabelColor = palette.accent,
                                        ),
                                    )
                                }
                            }

                            Spacer(Modifier.height(6.dp))

                            // Preset Chips
                            LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                items(filteredPresets, key = { it.id }) { preset ->
                                    val active = eq.presetId == preset.id
                                    FilterChip(
                                        selected = active,
                                        onClick = { controller.selectEqPreset(preset.id) },
                                        label = { Text(L10n.eqPresetName(preset.id, lang), fontSize = 12.sp) },
                                        colors = FilterChipDefaults.filterChipColors(
                                            selectedContainerColor = palette.accent,
                                            selectedLabelColor = Color.White,
                                        ),
                                    )
                                }
                            }

                            Spacer(Modifier.height(10.dp))

                            // 10 Band Sliders
                            val labels = catalog.bandLabels
                            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                for (i in 0 until 10) {
                                    val gain = eq.bands.getOrElse(i) { 0f }
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        Text(
                                            text = "${labels.getOrElse(i) { "" }} Hz",
                                            color = palette.textSecondary,
                                            fontSize = 11.sp,
                                            modifier = Modifier.width(50.dp),
                                        )
                                        Slider(
                                            value = gain,
                                            onValueChange = { controller.setEqBand(i, it) },
                                            valueRange = catalog.minDb..catalog.maxDb,
                                            modifier = Modifier.weight(1f),
                                            colors = SliderDefaults.colors(
                                                thumbColor = if (eq.enabled) palette.accent else palette.textMuted,
                                                activeTrackColor = if (eq.enabled) palette.accent else palette.textMuted,
                                            ),
                                        )
                                        Text(
                                            text = "%+.1f".format(gain),
                                            color = if (eq.enabled && gain != 0f) palette.accent else palette.textMuted,
                                            fontSize = 11.sp,
                                            fontWeight = FontWeight.Medium,
                                            modifier = Modifier.width(42.dp),
                                        )
                                    }
                                }
                            }

                            Spacer(Modifier.height(6.dp))

                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(L10n.t("prevent_clipping", lang), color = palette.textSecondary, fontSize = 13.sp)
                                Switch(
                                    checked = eq.preventClipping,
                                    onCheckedChange = { controller.setPreventClipping(it) },
                                    colors = SwitchDefaults.colors(checkedTrackColor = palette.accent),
                                )
                            }

                            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                                TextButton(onClick = { controller.resetEqFlat() }) {
                                    Text(L10n.t("reset_flat", lang), color = palette.accent)
                                }
                            }
                        }
                    }
                }

                // 3. Pitch & Speed
                item(key = "pitch_speed_section") {
                    Surface(
                        color = palette.surfaceElevated,
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Column(modifier = Modifier.padding(14.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(
                                    text = L10n.t("pitch_speed", lang),
                                    color = palette.textPrimary,
                                    fontSize = 16.sp,
                                    fontWeight = FontWeight.Bold,
                                )
                                TextButton(onClick = { controller.resetPitchAndSpeed() }) {
                                    Text(L10n.t("reset", lang), color = palette.accent, fontSize = 12.sp)
                                }
                            }

                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(L10n.t("pitch", lang), color = palette.textSecondary, fontSize = 14.sp)
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    IconButton(onClick = { controller.setPitchSemitones(pitch - 1) }) {
                                        Icon(Icons.Rounded.Remove, null, tint = palette.textPrimary)
                                    }
                                    Text(
                                        text = if (pitch > 0) "+$pitch st" else "$pitch st",
                                        color = if (pitch != 0) palette.accent else palette.textPrimary,
                                        fontWeight = FontWeight.SemiBold,
                                    )
                                    IconButton(onClick = { controller.setPitchSemitones(pitch + 1) }) {
                                        Icon(Icons.Rounded.Add, null, tint = palette.textPrimary)
                                    }
                                }
                            }

                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(L10n.t("speed", lang), color = palette.textSecondary, fontSize = 14.sp)
                                Text(
                                    text = "%.2fx".format(speed),
                                    color = if (speed != 1.0f) palette.accent else palette.textPrimary,
                                    fontWeight = FontWeight.SemiBold,
                                )
                            }
                            Slider(
                                value = speed,
                                onValueChange = { controller.setPlaybackSpeed((it * 20f).roundToInt() / 20f) },
                                valueRange = 0.5f..2.0f,
                                colors = SliderDefaults.colors(
                                    thumbColor = palette.accent,
                                    activeTrackColor = palette.accent,
                                ),
                            )
                        }
                    }
                }

                item(key = "bottom_spacer") { Spacer(Modifier.height(24.dp)) }
            }
        }
    }
}

@Composable
private fun EqCurveCanvas(
    bands: List<Float>,
    enabled: Boolean,
    accent: Color,
    gridColor: Color,
    modifier: Modifier = Modifier,
) {
    Canvas(modifier = modifier.padding(horizontal = 12.dp, vertical = 12.dp)) {
        val w = size.width
        val h = size.height
        val midY = h / 2f

        // 0 dB center line + +/-6 dB guides
        drawLine(gridColor, Offset(0f, midY), Offset(w, midY), strokeWidth = 1.5f)
        drawLine(gridColor.copy(alpha = 0.5f), Offset(0f, h * 0.25f), Offset(w, h * 0.25f), strokeWidth = 1f)
        drawLine(gridColor.copy(alpha = 0.5f), Offset(0f, h * 0.75f), Offset(w, h * 0.75f), strokeWidth = 1f)

        val count = bands.size.coerceAtLeast(2)
        val pts = List(count) { i ->
            val x = w * i / (count - 1).toFloat()
            val g = if (enabled) bands[i].coerceIn(-12f, 12f) else 0f
            val y = midY - (g / 12f) * (h * 0.44f)
            Offset(x, y)
        }

        val lineColor = if (enabled) accent else gridColor
        val strokePath = Path().apply {
            moveTo(pts.first().x, pts.first().y)
            for (i in 0 until pts.size - 1) {
                val p0 = pts[i]
                val p1 = pts[i + 1]
                val cx = (p0.x + p1.x) / 2f
                cubicTo(cx, p0.y, cx, p1.y, p1.x, p1.y)
            }
        }

        val fillPath = Path().apply {
            addPath(strokePath)
            lineTo(pts.last().x, midY)
            lineTo(pts.first().x, midY)
            close()
        }

        drawPath(
            path = fillPath,
            brush = Brush.verticalGradient(
                colors = listOf(lineColor.copy(alpha = 0.32f), Color.Transparent),
                startY = 0f,
                endY = h,
            ),
        )
        drawPath(
            path = strokePath,
            color = lineColor,
            style = Stroke(width = 4f, cap = StrokeCap.Round),
        )
        pts.forEach { p ->
            drawCircle(color = lineColor, radius = 5f, center = p)
        }
    }
}
