package com.cobham.music.player

import android.media.audiofx.DynamicsProcessing
import android.media.audiofx.EnvironmentalReverb
import android.media.audiofx.Equalizer
import android.media.audiofx.PresetReverb
import android.os.Build
import com.cobham.music.core.AcousticSpaceConfig
import com.cobham.music.core.DspStatus
import com.cobham.music.core.EqConfig
import kotlin.math.ln
import kotlin.math.max
import kotlin.math.roundToInt

/**
 * Lazy, crash-safe hardware Android audio DSP controller bound to ExoPlayer's `audioSessionId`.
 *
 * AudioEffects are allocated ONLY when EQ or Acoustic Space is actively enabled and released
 * immediately when bypassed — preventing OEM AudioFlinger session stalls during background playback.
 */
class AudioDspController {

    private var attachedSessionId: Int = 0
    private var dynamicsProcessing: DynamicsProcessing? = null
    private var legacyEqualizer: Equalizer? = null
    private var environmentalReverb: EnvironmentalReverb? = null
    private var presetReverb: PresetReverb? = null

    private var eqConfig: EqConfig = EqConfig()
    private var spaceConfig: AcousticSpaceConfig = AcousticSpaceConfig()

    var status: DspStatus = DspStatus.INACTIVE
        private set

    fun attach(sessionId: Int): DspStatus {
        if (sessionId <= 0) {
            release()
            status = DspStatus.INACTIVE
            return status
        }
        if (sessionId != attachedSessionId) {
            release()
            attachedSessionId = sessionId
        }
        applyCurrent()
        return status
    }

    fun update(eq: EqConfig, space: AcousticSpaceConfig): DspStatus {
        eqConfig = eq.normalized()
        spaceConfig = space
        applyCurrent()
        return status
    }

    private fun ensureEqEffect(): Boolean {
        if (attachedSessionId <= 0) return false
        if (dynamicsProcessing != null || legacyEqualizer != null) return true

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            try {
                val cfg = DynamicsProcessing.Config.Builder(
                    DynamicsProcessing.VARIANT_FAVOR_FREQUENCY_RESOLUTION,
                    1,
                    false, 0,
                    false, 0,
                    true, 10,
                    true,
                ).build()
                dynamicsProcessing = DynamicsProcessing(0, attachedSessionId, cfg)
                return true
            } catch (_: Throwable) {
                releaseEqEffects()
            }
        }

        return try {
            legacyEqualizer = Equalizer(0, attachedSessionId)
            true
        } catch (_: Throwable) {
            releaseEqEffects()
            false
        }
    }

    private fun ensureReverbEffect(): Boolean {
        if (attachedSessionId <= 0) return false
        if (environmentalReverb != null || presetReverb != null) return true

        try {
            environmentalReverb = EnvironmentalReverb(0, attachedSessionId)
            return true
        } catch (_: Throwable) {
            releaseReverbEffects()
        }

        return try {
            presetReverb = PresetReverb(0, attachedSessionId)
            true
        } catch (_: Throwable) {
            releaseReverbEffects()
            false
        }
    }

    private fun applyCurrent() {
        val wantEq = eqConfig.enabled
        val wantSpace = spaceConfig.isActive

        if (!wantEq) {
            releaseEqEffects()
        }
        if (!wantSpace) {
            releaseReverbEffects()
        }
        if (!wantEq && !wantSpace) {
            status = DspStatus.INACTIVE
            return
        }
        if (attachedSessionId <= 0) {
            status = DspStatus.INACTIVE
            return
        }

        var eqOk = false
        var isDynamics = false

        if (wantEq && ensureEqEffect()) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P && dynamicsProcessing != null) {
                val dp = dynamicsProcessing!!
                try {
                    val eq = DynamicsProcessing.Eq(true, true, 10)
                    for (i in 0 until 10) {
                        val gain = eqConfig.bands.getOrElse(i) { 0f }.coerceIn(-12f, 12f)
                        eq.setBand(i, DynamicsProcessing.EqBand(true, BAND_CUTOFF_HZ[i], gain))
                    }
                    dp.setPostEqAllChannelsTo(eq)

                    val maxBoost = eqConfig.bands.maxOrNull()?.coerceAtLeast(0f) ?: 0f
                    val headroomDb = if (eqConfig.preventClipping && maxBoost > 0f) {
                        -(maxBoost * 0.75f).coerceAtMost(9f)
                    } else {
                        0f
                    }
                    dp.setInputGainAllChannelsTo(headroomDb)

                    val limiter = DynamicsProcessing.Limiter(
                        true,
                        eqConfig.preventClipping,
                        0,
                        1.5f,
                        60f,
                        10f,
                        -1.0f,
                        0f,
                    )
                    dp.setLimiterAllChannelsTo(limiter)
                    dp.enabled = true
                    eqOk = true
                    isDynamics = true
                } catch (_: Throwable) {
                    releaseEqEffects()
                }
            } else if (legacyEqualizer != null) {
                val eq = legacyEqualizer!!
                try {
                    val numBands = eq.numberOfBands.toInt().coerceAtLeast(1)
                    val range = eq.bandLevelRange
                    val minMb = range[0].toInt()
                    val maxMb = range[1].toInt()
                    val maxBoost = eqConfig.bands.maxOrNull()?.coerceAtLeast(0f) ?: 0f
                    val trim = if (eqConfig.preventClipping && maxBoost > 0f) -(maxBoost * 0.5f) else 0f

                    for (b in 0 until numBands) {
                        val centerHz = (eq.getCenterFreq(b.toShort()) / 1000f).coerceAtLeast(20f)
                        val interpolatedDb = interpolate10BandDb(centerHz, eqConfig.bands) + trim
                        val mb = (interpolatedDb * 100f).roundToInt().coerceIn(minMb, maxMb)
                        eq.setBandLevel(b.toShort(), mb.toShort())
                    }
                    eq.enabled = true
                    eqOk = true
                } catch (_: Throwable) {
                    releaseEqEffects()
                }
            }
        }

        var reverbOk = false
        if (wantSpace && ensureReverbEffect()) {
            val env = environmentalReverb
            if (env != null) {
                try {
                    val profile = SPACE_PROFILES[spaceConfig.spaceId] ?: SPACE_PROFILES["hall"]!!
                    val mix = (spaceConfig.reverbMix / 100f).coerceIn(0f, 1f)
                    val wetBoostMb = ((mix - 0.5f) * 1400f).roundToInt()
                    val roomLevel = (profile.roomLevel + wetBoostMb).coerceIn(-9000, 0).toShort()
                    val reverbLevel = (profile.reverbLevel + wetBoostMb).coerceIn(-9000, 2000).toShort()
                    val reflectionsLevel = (profile.reflectionsLevel + wetBoostMb / 2).coerceIn(-9000, 1000).toShort()
                    val decayTime = (profile.decayTimeMs * (0.65f + mix * 0.7f)).roundToInt().coerceIn(100, 7000)

                    env.roomLevel = roomLevel
                    env.roomHFLevel = profile.roomHfLevel
                    env.decayTime = decayTime
                    env.decayHFRatio = profile.decayHfRatio
                    env.reflectionsLevel = reflectionsLevel
                    env.reflectionsDelay = profile.reflectionsDelayMs
                    env.reverbLevel = reverbLevel
                    env.reverbDelay = profile.reverbDelayMs
                    env.diffusion = profile.diffusion
                    env.density = profile.density
                    env.enabled = true
                    reverbOk = true
                } catch (_: Throwable) {
                    releaseReverbEffects()
                }
            } else if (presetReverb != null) {
                val pr = presetReverb!!
                try {
                    pr.preset = presetForSpace(spaceConfig.spaceId)
                    pr.enabled = true
                    reverbOk = true
                } catch (_: Throwable) {
                    releaseReverbEffects()
                }
            }
        }

        status = when {
            !eqOk && !reverbOk -> DspStatus.UNAVAILABLE
            isDynamics -> DspStatus.ACTIVE_DYNAMICS
            else -> DspStatus.ACTIVE_LEGACY
        }
    }

    private fun releaseEqEffects() {
        try { dynamicsProcessing?.release() } catch (_: Throwable) {}
        try { legacyEqualizer?.release() } catch (_: Throwable) {}
        dynamicsProcessing = null
        legacyEqualizer = null
    }

    private fun releaseReverbEffects() {
        try { environmentalReverb?.release() } catch (_: Throwable) {}
        try { presetReverb?.release() } catch (_: Throwable) {}
        environmentalReverb = null
        presetReverb = null
    }

    fun release() {
        releaseEqEffects()
        releaseReverbEffects()
        attachedSessionId = 0
    }

    private fun interpolate10BandDb(freqHz: Float, bands: List<Float>): Float {
        val freqs = EqConfig.FALLBACK_FREQS
        if (freqHz <= freqs.first()) return bands.firstOrNull() ?: 0f
        if (freqHz >= freqs.last()) return bands.lastOrNull() ?: 0f
        val logF = ln(freqHz)
        for (i in 0 until freqs.size - 1) {
            if (freqHz <= freqs[i + 1]) {
                val t = ((logF - ln(freqs[i])) / max(ln(freqs[i + 1]) - ln(freqs[i]), 0.001f)).coerceIn(0f, 1f)
                val a = bands.getOrElse(i) { 0f }
                val b = bands.getOrElse(i + 1) { 0f }
                return a + (b - a) * t
            }
        }
        return 0f
    }

    private fun presetForSpace(spaceId: String): Short = when (spaceId) {
        "studio" -> PresetReverb.PRESET_SMALLROOM
        "room" -> PresetReverb.PRESET_MEDIUMROOM
        "lounge" -> PresetReverb.PRESET_LARGEROOM
        "plate" -> PresetReverb.PRESET_PLATE
        "hall" -> PresetReverb.PRESET_MEDIUMHALL
        "grand_hall", "cathedral", "arena" -> PresetReverb.PRESET_LARGEHALL
        "karaoke" -> PresetReverb.PRESET_MEDIUMHALL
        else -> PresetReverb.PRESET_NONE
    }

    private data class ReverbProfile(
        val roomLevel: Short,
        val roomHfLevel: Short,
        val decayTimeMs: Int,
        val decayHfRatio: Short,
        val reflectionsLevel: Short,
        val reflectionsDelayMs: Int,
        val reverbLevel: Short,
        val reverbDelayMs: Int,
        val diffusion: Short,
        val density: Short,
    )

    companion object {
        private val BAND_CUTOFF_HZ = floatArrayOf(
            44f, 88f, 177f, 354f, 707f, 1414f, 2828f, 5657f, 11314f, 20000f,
        )

        private val SPACE_PROFILES = mapOf(
            "studio" to ReverbProfile(-1200, -400, 480, 650, -900, 8, -700, 14, 750, 850),
            "room" to ReverbProfile(-1000, -500, 850, 720, -750, 12, -550, 20, 800, 850),
            "lounge" to ReverbProfile(-850, -600, 1250, 760, -600, 16, -350, 28, 860, 900),
            "plate" to ReverbProfile(-700, -200, 1500, 920, -450, 10, -200, 18, 1000, 1000),
            "hall" to ReverbProfile(-600, -500, 2100, 780, -450, 22, -100, 36, 920, 920),
            "grand_hall" to ReverbProfile(-450, -600, 3100, 720, -350, 30, 150, 48, 960, 950),
            "cathedral" to ReverbProfile(-300, -750, 4600, 650, -300, 40, 400, 62, 1000, 1000),
            "arena" to ReverbProfile(-400, -550, 3400, 700, -200, 45, 300, 58, 900, 850),
            "karaoke" to ReverbProfile(-500, -300, 1950, 850, -250, 26, 250, 42, 950, 920),
        )
    }
}
