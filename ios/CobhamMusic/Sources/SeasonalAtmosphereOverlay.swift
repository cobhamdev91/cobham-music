import Foundation
import SwiftUI

/// Lightweight, non-interactive 60fps Canvas atmosphere layer rendering all 12 seasonal,
/// Vietnamese lunar/solar holiday, and birthday particle families across iOS screens.
/// Automatically respects `accessibilityReduceMotion`, iOS Low Power Mode, and app backgrounding.
struct SeasonalAtmosphereOverlay: View {
    let occasion: OccasionSpec?
    let intensity: EffectIntensityOption
    var subtleScale: Double = 1.0

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.scenePhase) private var scenePhase

    var body: some View {
        if let occasion, !reduceMotion, !ProcessInfo.processInfo.isLowPowerModeEnabled {
            let paused = scenePhase != .active
            let palette = occasion.colorsHex.map { Color(hex: $0) }
            let count = max(6, Int(Double(intensity.maxParticles) * occasion.defaultDensity * subtleScale))
            let opacityBase = intensity.opacityScale * subtleScale

            TimelineView(.animation(minimumInterval: 1.0 / 60.0, paused: paused)) { timeline in
                let t = timeline.date.timeIntervalSinceReferenceDate
                Canvas(opaque: false, rendersAsynchronously: true) { context, size in
                    guard size.width > 0, size.height > 0 else { return }
                    let colors = palette.isEmpty ? [Color.white] : palette

                    for i in 0..<count {
                        let seed = Double(i) * 1.61803398875
                        let h1 = fract(sin(seed * 12.9898) * 43_758.5453)
                        let h2 = fract(sin((seed + 1.7) * 78.233) * 19_134.312)
                        let h3 = fract(sin((seed + 3.1) * 39.425) * 28_411.771)
                        let h4 = fract(sin((seed + 5.3) * 91.113) * 15_731.901)

                        let color = colors[i % colors.count]
                        let depth = 0.45 + h3 * 0.75
                        let speed = max(0.08, occasion.driftSpeed) * (0.55 + h2 * 0.85) * 0.085
                        let swayAmp = occasion.swayAmplitude * (10.0 + h4 * 18.0)

                        drawParticle(
                            kind: occasion.particleKind,
                            context: &context,
                            size: size,
                            time: t,
                            index: i,
                            h1: h1,
                            h2: h2,
                            h3: h3,
                            h4: h4,
                            depth: depth,
                            speed: speed,
                            swayAmp: swayAmp,
                            color: color,
                            opacityBase: opacityBase
                        )
                    }
                }
            }
            .ignoresSafeArea()
            .allowsHitTesting(false)
            .accessibilityHidden(true)
        }
    }

    private func fract(_ x: Double) -> Double {
        x - floor(x)
    }

    private func drawParticle(
        kind: String,
        context: inout GraphicsContext,
        size: CGSize,
        time: Double,
        index: Int,
        h1: Double,
        h2: Double,
        h3: Double,
        h4: Double,
        depth: Double,
        speed: Double,
        swayAmp: Double,
        color: Color,
        opacityBase: Double
    ) {
        let w = Double(size.width)
        let h = Double(size.height)

        switch kind {
        case "sunbeams":
            let x = (h1 * w) + sin(time * 0.25 + h2 * 6.28) * 24.0
            let y = (h2 * h * 0.65) + cos(time * 0.20 + h1 * 6.28) * 18.0
            let pulse = 0.45 + 0.55 * sin(time * (0.7 + h3) + h4 * 6.28)
            let radius = (18.0 + h3 * 40.0) * depth
            let rect = CGRect(x: x - radius, y: y - radius, width: radius * 2, height: radius * 2)
            context.fill(
                Path(ellipseIn: rect),
                with: .radialGradient(
                    Gradient(colors: [
                        color.opacity(min(0.28, 0.20 * pulse * opacityBase)),
                        color.opacity(0.0)
                    ]),
                    center: CGPoint(x: x, y: y),
                    startRadius: 1,
                    endRadius: radius
                )
            )

        case "lanterns":
            let progress = fract(h2 + time * speed * 0.55)
            let y = h * (1.08 - progress * 1.18)
            let x = fract(h1 + sin(time * 0.45 + h3 * 6.28) * 0.03) * w
            let r = (7.0 + h3 * 7.0) * depth
            let flicker = 0.78 + 0.22 * sin(time * 3.2 + h4 * 6.28)
            let glowR = r * 2.6
            context.fill(
                Path(ellipseIn: CGRect(x: x - glowR, y: y - glowR, width: glowR * 2, height: glowR * 2)),
                with: .radialGradient(
                    Gradient(colors: [
                        color.opacity(min(0.45, 0.34 * flicker * opacityBase)),
                        color.opacity(0.0)
                    ]),
                    center: CGPoint(x: x, y: y),
                    startRadius: 1,
                    endRadius: glowR
                )
            )
            let bodyRect = CGRect(x: x - r * 0.72, y: y - r, width: r * 1.44, height: r * 1.9)
            context.fill(
                Path(roundedRect: bodyRect, cornerRadius: r * 0.55),
                with: .color(color.opacity(min(0.88, 0.72 * flicker * opacityBase)))
            )

        case "hearts":
            let progress = fract(h2 + time * speed * 0.65)
            let y = h * (1.06 - progress * 1.14)
            let x = h1 * w + sin(time * (0.9 + h3 * 0.5) + h4 * 6.28) * swayAmp
            let s = (6.0 + h3 * 6.0) * depth
            let alpha = min(0.70, (0.28 + 0.36 * sin(progress * .pi)) * opacityBase)
            var heart = Path()
            heart.move(to: CGPoint(x: x, y: y + s * 0.65))
            heart.addCurve(
                to: CGPoint(x: x - s, y: y - s * 0.2),
                control1: CGPoint(x: x - s * 0.9, y: y + s * 0.25),
                control2: CGPoint(x: x - s, y: y - s * 0.05)
            )
            heart.addArc(
                center: CGPoint(x: x - s * 0.5, y: y - s * 0.3),
                radius: s * 0.5,
                startAngle: .degrees(180),
                endAngle: .degrees(0),
                clockwise: false
            )
            heart.addArc(
                center: CGPoint(x: x + s * 0.5, y: y - s * 0.3),
                radius: s * 0.5,
                startAngle: .degrees(180),
                endAngle: .degrees(0),
                clockwise: false
            )
            heart.addCurve(
                to: CGPoint(x: x, y: y + s * 0.65),
                control1: CGPoint(x: x + s, y: y - s * 0.05),
                control2: CGPoint(x: x + s * 0.9, y: y + s * 0.25)
            )
            context.fill(heart, with: .color(color.opacity(alpha)))

        case "fireflies":
            let x = fract(h1 + sin(time * (0.28 + h2 * 0.22) + h4 * 6.28) * 0.14) * w
            let y = fract(h2 + cos(time * (0.24 + h3 * 0.20) + h1 * 6.28) * 0.12) * h
            let pulse = 0.25 + 0.75 * pow(0.5 + 0.5 * sin(time * (1.8 + h4 * 2.2) + h3 * 6.28), 2.0)
            let r = (5.0 + h3 * 8.0) * depth
            context.fill(
                Path(ellipseIn: CGRect(x: x - r * 2.2, y: y - r * 2.2, width: r * 4.4, height: r * 4.4)),
                with: .radialGradient(
                    Gradient(colors: [
                        color.opacity(min(0.65, 0.52 * pulse * opacityBase)),
                        color.opacity(0.0)
                    ]),
                    center: CGPoint(x: x, y: y),
                    startRadius: 0.5,
                    endRadius: r * 2.2
                )
            )

        case "fireworks":
            let cycle = 2.6 + h2 * 1.8
            let phase = fract((time + h1 * cycle) / cycle)
            let burstIdx = index % 5
            let cx = (0.16 + Double(burstIdx) * 0.17 + sin(h4 * 9.0) * 0.05) * w
            let cy = (0.14 + h3 * 0.36) * h
            let angle = (Double(index) * 2.39996) + h4 * 6.28
            let spread = phase * (44.0 + h2 * 52.0)
            let px = cx + cos(angle) * spread
            let py = cy + sin(angle) * spread + phase * phase * 22.0
            let fade = max(0.0, 1.0 - phase)
            let r = (2.2 + h3 * 2.6) * (0.4 + 0.6 * fade)
            context.fill(
                Path(ellipseIn: CGRect(x: px - r, y: py - r, width: r * 2, height: r * 2)),
                with: .color(color.opacity(min(0.85, fade * 0.78 * opacityBase)))
            )

        case "snowflakes":
            let progress = fract(h2 + time * speed * 0.75)
            let y = -12.0 + progress * (h + 24.0)
            let x = fract(h1 + sin(time * (0.6 + h3 * 0.4) + h4 * 6.28) * 0.04) * w
            let r = (2.0 + h3 * 4.2) * depth
            let alpha = min(0.75, (0.30 + h3 * 0.42) * opacityBase)
            context.fill(
                Path(ellipseIn: CGRect(x: x - r, y: y - r, width: r * 2, height: r * 2)),
                with: .color(color.opacity(alpha))
            )

        case "confetti":
            let progress = fract(h2 + time * speed * 1.15)
            let y = -16.0 + progress * (h + 32.0)
            let x = h1 * w + sin(time * (1.8 + h3) + h4 * 6.28) * swayAmp
            let spin = time * (2.2 + h4 * 2.4) + h1 * 6.28
            let rw = (5.0 + h3 * 4.5) * depth
            let rh = rw * (0.38 + 0.45 * abs(cos(spin)))
            let alpha = min(0.82, 0.68 * opacityBase)
            var ctx = context
            ctx.translateBy(x: x, y: y)
            ctx.rotate(by: Angle(radians: spin * 0.6))
            ctx.fill(
                Path(roundedRect: CGRect(x: -rw / 2, y: -rh / 2, width: rw, height: rh), cornerRadius: 1.5),
                with: .color(color.opacity(alpha))
            )

        case "petals_tet":
            let progress = fract(h2 + time * speed * 0.85)
            let y = -18.0 + progress * (h + 36.0)
            let x = h1 * w + sin(time * (0.95 + h3 * 0.5) + h4 * 6.28) * swayAmp
            let rot = time * (0.8 + h4 * 0.9) + h1 * 6.28
            let r = (3.4 + h3 * 3.8) * depth
            let alpha = min(0.80, (0.45 + 0.30 * depth) * opacityBase)
            var ctx = context
            ctx.translateBy(x: x, y: y)
            ctx.rotate(by: Angle(radians: rot))
            for p in 0..<5 {
                let a = Double(p) * (.pi * 2.0 / 5.0)
                let px = cos(a) * r * 0.65
                let py = sin(a) * r * 0.65
                ctx.fill(
                    Path(ellipseIn: CGRect(x: px - r * 0.55, y: py - r * 0.42, width: r * 1.1, height: r * 0.84)),
                    with: .color(color.opacity(alpha))
                )
            }
            ctx.fill(
                Path(ellipseIn: CGRect(x: -r * 0.3, y: -r * 0.3, width: r * 0.6, height: r * 0.6)),
                with: .color(Color(hex: "#FFF3B0").opacity(alpha))
            )

        default:
            // PetalsSakura, PetalsRose, AutumnLeaves, Sunflowers
            let progress = fract(h2 + time * speed * 0.85)
            let y = -16.0 + progress * (h + 32.0)
            let x = h1 * w + sin(time * (1.0 + h3 * 0.5) + h4 * 6.28) * swayAmp
            let rot = time * (1.1 + h4 * 1.2) + h2 * 6.28
            let pw = (5.0 + h3 * 6.5) * depth
            let ph = pw * (kind == "autumn_leaves" ? 0.62 : 0.50)
            let alpha = min(0.76, (0.38 + 0.32 * depth) * opacityBase)
            var ctx = context
            ctx.translateBy(x: x, y: y)
            ctx.rotate(by: Angle(radians: rot))
            ctx.fill(
                Path(ellipseIn: CGRect(x: -pw / 2, y: -ph / 2, width: pw, height: ph)),
                with: .color(color.opacity(alpha))
            )
        }
    }
}

/// Dismissible seasonal, holiday, or birthday greeting banner displayed on the Home tab.
struct SeasonalGreetingBanner: View {
    let occasion: OccasionSpec
    let lunar: LunarDate?
    let locale: ResolvedLocale
    let onDismiss: () -> Void

    var body: some View {
        let tint = Color(hex: occasion.accentTintHex)
        let bg = Color(hex: occasion.bannerBgHex)
        HStack(spacing: 12) {
            Text(occasion.emoji)
                .font(.system(size: 26))
                .frame(width: 40, height: 40)
                .background(tint.opacity(0.20), in: Circle())

            VStack(alignment: .leading, spacing: 3) {
                HStack(spacing: 6) {
                    Text(occasion.name.localized(for: locale))
                        .font(.subheadline.weight(.bold))
                        .foregroundStyle(.white)
                        .lineLimit(1)
                    if let lunar, (occasion.id == "tet" || occasion.id == "mid_autumn" || occasion.id == "hung_kings") {
                        Text("\(lunar.day)/\(lunar.month) ÂL")
                            .font(.caption2.weight(.semibold))
                            .foregroundStyle(tint)
                            .padding(.horizontal, 6)
                            .padding(.vertical, 2)
                            .background(tint.opacity(0.18), in: Capsule())
                    }
                }
                Text(occasion.greeting.localized(for: locale))
                    .font(.caption)
                    .foregroundStyle(.white.opacity(0.84))
                    .lineLimit(2)
            }
            .frame(maxWidth: .infinity, alignment: .leading)

            Button(action: onDismiss) {
                Image(systemName: "xmark")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(.white.opacity(0.7))
                    .frame(width: 28, height: 28)
                    .background(Color.white.opacity(0.10), in: Circle())
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
        .background(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .fill(
                    LinearGradient(
                        colors: [bg.opacity(0.95), tint.opacity(0.32)],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    )
                )
        )
        .overlay(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .stroke(tint.opacity(0.35), lineWidth: 1)
        )
    }
}
