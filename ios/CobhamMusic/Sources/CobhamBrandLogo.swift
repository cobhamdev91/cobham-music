import SwiftUI

/// Renders the user's selected Cobham Music app icon variant with an optional
/// live vector seasonal accessory matching Desktop `src/seasonal.rs:paint_logo_overlay`.
struct CobhamBrandLogo: View {
    let option: AppIconOption
    let occasionId: String?
    let size: CGFloat
    var cornerRadius: CGFloat? = nil
    var borderColor: Color = Color.white.opacity(0.14)
    var borderWidth: CGFloat = 0.75

    var body: some View {
        let radius = cornerRadius ?? (size * 0.24)
        Image(option.previewAssetName)
            .resizable()
            .scaledToFill()
            .frame(width: size, height: size)
            .clipShape(RoundedRectangle(cornerRadius: radius, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: radius, style: .continuous)
                    .stroke(borderColor, lineWidth: borderWidth)
            )
            .overlay {
                if let occasionId, !occasionId.isEmpty {
                    SeasonalLogoOverlay(occasionId: occasionId, size: size)
                        .allowsHitTesting(false)
                }
            }
    }
}

/// Crisp vector seasonal accessories for all 15 occasions in `cobham_core::occasions`.
/// Uses an expanded transparent Canvas centered over the logo so hats and blossoms
/// extending beyond normalized [0, 1] bounds are never clipped by the logo frame.
struct SeasonalLogoOverlay: View {
    let occasionId: String
    let size: CGFloat

    private static let bleedRatio: CGFloat = 0.26

    var body: some View {
        let pad = size * Self.bleedRatio
        let total = size + pad * 2
        Canvas { context, _ in
            guard size >= 8 else { return }
            let rect = CGRect(x: pad, y: pad, width: size, height: size)
            drawOverlay(in: &context, rect: rect, occasionId: occasionId)
        }
        .frame(width: total, height: total)
    }

    private func pt(_ rect: CGRect, _ u: CGFloat, _ v: CGFloat) -> CGPoint {
        CGPoint(x: rect.minX + u * rect.width, y: rect.minY + v * rect.height)
    }

    private func rgb(_ r: Double, _ g: Double, _ b: Double, _ a: Double = 1.0) -> Color {
        Color(red: r / 255.0, green: g / 255.0, blue: b / 255.0, opacity: a)
    }

    private func fillCircle(_ context: inout GraphicsContext, center: CGPoint, radius: CGFloat, color: Color) {
        let box = CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2)
        context.fill(Path(ellipseIn: box), with: .color(color))
    }

    private func fillPolygon(_ context: inout GraphicsContext, points: [CGPoint], color: Color) {
        guard let first = points.first, points.count >= 3 else { return }
        var path = Path()
        path.move(to: first)
        for p in points.dropFirst() {
            path.addLine(to: p)
        }
        path.closeSubpath()
        context.fill(path, with: .color(color))
    }

    private func strokeSegment(
        _ context: inout GraphicsContext,
        from: CGPoint,
        to: CGPoint,
        width: CGFloat,
        color: Color
    ) {
        var path = Path()
        path.move(to: from)
        path.addLine(to: to)
        context.stroke(path, with: .color(color), style: StrokeStyle(lineWidth: width, lineCap: .round))
    }

    private func paintBlossom(
        _ context: inout GraphicsContext,
        center: CGPoint,
        radius: CGFloat,
        petal: Color,
        core: Color
    ) {
        for i in 0..<5 {
            let a = CGFloat(i) * (.pi * 2.0 / 5.0) - (.pi * 0.5)
            let p = CGPoint(
                x: center.x + cos(a) * radius * 0.58,
                y: center.y + sin(a) * radius * 0.58
            )
            fillCircle(&context, center: p, radius: radius * 0.48, color: petal)
        }
        fillCircle(&context, center: center, radius: radius * 0.34, color: core)
    }

    private func paintSparkle(
        _ context: inout GraphicsContext,
        center: CGPoint,
        radius: CGFloat,
        color: Color
    ) {
        let w = max(radius * 0.24, 1.0)
        strokeSegment(
            &context,
            from: CGPoint(x: center.x - radius, y: center.y),
            to: CGPoint(x: center.x + radius, y: center.y),
            width: w,
            color: color
        )
        strokeSegment(
            &context,
            from: CGPoint(x: center.x, y: center.y - radius),
            to: CGPoint(x: center.x, y: center.y + radius),
            width: w,
            color: color
        )
        fillCircle(&context, center: center, radius: radius * 0.28, color: .white)
    }

    private func paintStar5(
        _ context: inout GraphicsContext,
        center: CGPoint,
        outer: CGFloat,
        inner: CGFloat,
        color: Color
    ) {
        var pts: [CGPoint] = []
        pts.reserveCapacity(10)
        for i in 0..<10 {
            let r = (i % 2 == 0) ? outer : inner
            let a = CGFloat(i) * (.pi / 5.0) - (.pi * 0.5)
            pts.append(CGPoint(x: center.x + cos(a) * r, y: center.y + sin(a) * r))
        }
        fillPolygon(&context, points: pts, color: color)
    }

    private func drawOverlay(in context: inout GraphicsContext, rect: CGRect, occasionId: String) {
        let s = min(rect.width, rect.height)
        switch occasionId {
        case "winter":
            let snow = rgb(245, 250, 255, 245.0 / 255.0)
            let shade = rgb(186, 224, 255, 200.0 / 255.0)
            fillPolygon(&context, points: [
                pt(rect, 0.08, 0.08), pt(rect, 0.24, 0.0), pt(rect, 0.76, 0.0),
                pt(rect, 0.92, 0.08), pt(rect, 0.88, 0.21), pt(rect, 0.12, 0.21),
            ], color: shade)
            let puffs: [(CGFloat, CGFloat, CGFloat)] = [
                (0.18, 0.10, 0.10), (0.32, 0.07, 0.115), (0.49, 0.08, 0.12),
                (0.66, 0.07, 0.11), (0.82, 0.10, 0.095), (0.24, 0.16, 0.07),
                (0.42, 0.17, 0.075), (0.61, 0.15, 0.065), (0.76, 0.16, 0.06),
            ]
            for (u, v, r) in puffs {
                fillCircle(&context, center: pt(rect, u, v), radius: s * r, color: snow)
            }
            paintSparkle(&context, center: pt(rect, 0.84, 0.30), radius: s * 0.075, color: rgb(165, 230, 255, 240.0 / 255.0))

        case "christmas":
            let red = rgb(220, 38, 52)
            let redDark = rgb(172, 24, 38)
            let fur = rgb(250, 250, 252)
            let shadow = Color.black.opacity(65.0 / 255.0)
            fillCircle(&context, center: pt(rect, 0.76, 0.19), radius: s * 0.21, color: shadow)
            fillPolygon(&context, points: [
                pt(rect, 0.45, 0.18), pt(rect, 0.92, 0.16), pt(rect, 0.82, -0.14),
            ], color: red)
            fillPolygon(&context, points: [
                pt(rect, 0.74, -0.12), pt(rect, 1.03, 0.03), pt(rect, 0.88, 0.08),
            ], color: redDark)
            let brim: [(CGFloat, CGFloat, CGFloat)] = [
                (0.48, 0.18, 0.075), (0.59, 0.17, 0.082), (0.71, 0.165, 0.082),
                (0.83, 0.17, 0.08), (0.93, 0.185, 0.072),
            ]
            for (u, v, r) in brim {
                fillCircle(&context, center: pt(rect, u, v), radius: s * r, color: fur)
            }
            fillCircle(&context, center: pt(rect, 1.02, 0.03), radius: s * 0.085, color: fur)

        case "tet":
            paintBlossom(&context, center: pt(rect, 0.82, 0.12), radius: s * 0.13, petal: rgb(255, 208, 46), core: rgb(217, 119, 6))
            paintBlossom(&context, center: pt(rect, 0.64, 0.08), radius: s * 0.095, petal: rgb(255, 138, 174), core: rgb(255, 218, 92))

        case "spring":
            paintBlossom(&context, center: pt(rect, 0.82, 0.12), radius: s * 0.125, petal: rgb(255, 182, 208), core: rgb(251, 113, 133))
            paintBlossom(&context, center: pt(rect, 0.64, 0.10), radius: s * 0.09, petal: rgb(255, 214, 228), core: rgb(244, 114, 182))

        case "summer":
            let c = pt(rect, 0.86, 0.12)
            let sun = rgb(255, 204, 51)
            let core = rgb(255, 232, 128)
            fillCircle(&context, center: c, radius: s * 0.16, color: rgb(255, 196, 46, 95.0 / 255.0))
            for i in 0..<8 {
                let a = CGFloat(i) * (.pi * 2.0 / 8.0)
                let from = CGPoint(x: c.x + cos(a) * s * 0.135, y: c.y + sin(a) * s * 0.135)
                let to = CGPoint(x: c.x + cos(a) * s * 0.215, y: c.y + sin(a) * s * 0.215)
                strokeSegment(&context, from: from, to: to, width: max(s * 0.032, 1.2), color: sun)
            }
            fillCircle(&context, center: c, radius: s * 0.11, color: sun)
            fillCircle(&context, center: c, radius: s * 0.068, color: core)

        case "autumn":
            let leaf = rgb(234, 88, 12)
            let tip = rgb(251, 191, 36)
            fillCircle(&context, center: pt(rect, 0.83, 0.14), radius: s * 0.11, color: rgb(234, 88, 12, 80.0 / 255.0))
            fillPolygon(&context, points: [
                pt(rect, 0.83, -0.02), pt(rect, 0.88, 0.09), pt(rect, 0.99, 0.07),
                pt(rect, 0.91, 0.16), pt(rect, 0.96, 0.24), pt(rect, 0.85, 0.21),
                pt(rect, 0.83, 0.28), pt(rect, 0.81, 0.21), pt(rect, 0.70, 0.24),
                pt(rect, 0.75, 0.16), pt(rect, 0.67, 0.07), pt(rect, 0.78, 0.09),
            ], color: leaf)
            fillCircle(&context, center: pt(rect, 0.83, 0.13), radius: s * 0.045, color: tip)

        case "mid_autumn":
            let c = pt(rect, 0.84, 0.13)
            fillCircle(&context, center: c, radius: s * 0.18, color: rgb(253, 224, 71, 60.0 / 255.0))
            fillCircle(&context, center: c, radius: s * 0.125, color: rgb(253, 224, 71))
            fillCircle(&context, center: pt(rect, 0.89, 0.095), radius: s * 0.105, color: rgb(18, 22, 42))
            paintSparkle(&context, center: pt(rect, 0.66, 0.11), radius: s * 0.065, color: rgb(254, 240, 138))

        case "halloween":
            let hat = rgb(88, 28, 135)
            let band = rgb(249, 115, 22)
            let brim = rgb(66, 20, 104)
            fillPolygon(&context, points: [
                pt(rect, 0.46, 0.17), pt(rect, 0.98, 0.19), pt(rect, 0.76, -0.18),
            ], color: hat)
            strokeSegment(&context, from: pt(rect, 0.40, 0.18), to: pt(rect, 1.03, 0.20), width: max(s * 0.08, 2.2), color: brim)
            strokeSegment(&context, from: pt(rect, 0.55, 0.13), to: pt(rect, 0.90, 0.145), width: max(s * 0.045, 1.5), color: band)
            let buckleCenter = pt(rect, 0.72, 0.14)
            let bw = s * 0.06
            let bh = s * 0.05
            let buckleRect = CGRect(x: buckleCenter.x - bw * 0.5, y: buckleCenter.y - bh * 0.5, width: bw, height: bh)
            context.fill(Path(roundedRect: buckleRect, cornerRadius: 1.0), with: .color(rgb(253, 224, 71)))

        case "valentine":
            let c = pt(rect, 0.83, 0.14)
            let r = s * 0.082
            let heart = rgb(244, 63, 94)
            fillCircle(&context, center: c, radius: s * 0.15, color: rgb(244, 63, 94, 70.0 / 255.0))
            fillCircle(&context, center: CGPoint(x: c.x - r * 0.65, y: c.y - r * 0.35), radius: r, color: heart)
            fillCircle(&context, center: CGPoint(x: c.x + r * 0.65, y: c.y - r * 0.35), radius: r, color: heart)
            fillPolygon(&context, points: [
                CGPoint(x: c.x - r * 1.55, y: c.y - r * 0.05),
                CGPoint(x: c.x + r * 1.55, y: c.y - r * 0.05),
                CGPoint(x: c.x, y: c.y + r * 1.75),
            ], color: heart)

        case "womens_day":
            fillCircle(&context, center: pt(rect, 0.74, 0.18), radius: s * 0.06, color: rgb(34, 197, 94))
            paintBlossom(&context, center: pt(rect, 0.83, 0.12), radius: s * 0.125, petal: rgb(244, 114, 182), core: rgb(190, 24, 93))

        case "teachers_day":
            paintBlossom(&context, center: pt(rect, 0.83, 0.13), radius: s * 0.135, petal: rgb(250, 204, 21), core: rgb(120, 53, 15))

        case "birthday":
            let hat = rgb(236, 72, 153)
            let stripe = rgb(250, 204, 21)
            fillPolygon(&context, points: [
                pt(rect, 0.56, 0.19), pt(rect, 0.95, 0.14), pt(rect, 0.72, -0.17),
            ], color: hat)
            strokeSegment(&context, from: pt(rect, 0.62, 0.09), to: pt(rect, 0.89, 0.05), width: max(s * 0.04, 1.2), color: stripe)
            fillCircle(&context, center: pt(rect, 0.72, -0.17), radius: s * 0.065, color: stripe)
            fillCircle(&context, center: pt(rect, 0.14, 0.16), radius: s * 0.04, color: rgb(56, 189, 248))
            fillCircle(&context, center: pt(rect, 0.92, 0.34), radius: s * 0.036, color: stripe)

        case "new_year":
            paintSparkle(&context, center: pt(rect, 0.82, 0.12), radius: s * 0.15, color: rgb(253, 224, 71))
            paintSparkle(&context, center: pt(rect, 0.64, 0.08), radius: s * 0.08, color: rgb(251, 146, 60))

        case "hung_kings":
            let c = pt(rect, 0.83, 0.13)
            fillCircle(&context, center: c, radius: s * 0.16, color: rgb(245, 158, 11, 75.0 / 255.0))
            paintSparkle(&context, center: c, radius: s * 0.12, color: rgb(252, 211, 77))

        case "national_day":
            let c = pt(rect, 0.83, 0.13)
            fillCircle(&context, center: c, radius: s * 0.14, color: rgb(218, 37, 29))
            paintStar5(&context, center: c, outer: s * 0.095, inner: s * 0.04, color: rgb(255, 222, 0))

        default:
            break
        }
    }
}
