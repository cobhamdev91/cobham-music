import SwiftUI
import UIKit

enum AccentPreset: String, CaseIterable, Identifiable {
    case crimson, ocean, emerald, amber, violet
    var id: String { rawValue }

    var color: Color {
        switch self {
        case .crimson: return Color(red: 1.0, green: 0.26, blue: 0.38)
        case .ocean: return Color(red: 0.20, green: 0.62, blue: 1.0)
        case .emerald: return Color(red: 0.16, green: 0.80, blue: 0.52)
        case .amber: return Color(red: 1.0, green: 0.66, blue: 0.18)
        case .violet: return Color(red: 0.66, green: 0.44, blue: 1.0)
        }
    }

    static var saved: AccentPreset {
        let raw = UserDefaults.standard.string(forKey: "accent_preset") ?? "crimson"
        return AccentPreset(rawValue: raw) ?? .crimson
    }
}

enum BackgroundStyle: String, CaseIterable, Identifiable {
    case obsidian, midnight, oled
    var id: String { rawValue }

    var bgColor: Color {
        switch self {
        case .obsidian: return Color(red: 0.055, green: 0.055, blue: 0.068)
        case .midnight: return Color(red: 0.04, green: 0.06, blue: 0.11)
        case .oled: return .black
        }
    }

    var surfaceColor: Color {
        switch self {
        case .obsidian: return Color(red: 0.11, green: 0.11, blue: 0.13)
        case .midnight: return Color(red: 0.08, green: 0.11, blue: 0.18)
        case .oled: return Color(red: 0.07, green: 0.07, blue: 0.08)
        }
    }

    static var saved: BackgroundStyle {
        let raw = UserDefaults.standard.string(forKey: "background_style") ?? "obsidian"
        return BackgroundStyle(rawValue: raw) ?? .obsidian
    }
}

/// Single source of truth for Cobham Music iOS colors, layout tokens, and reusable visual helpers.
enum AppTheme {
    static var accent: Color { AccentPreset.saved.color }
    static var obsidian: Color { BackgroundStyle.saved.bgColor }
    static var surface: Color { BackgroundStyle.saved.surfaceColor }
    static let card = Color.white.opacity(0.06)
    static let subtleBorder = Color.white.opacity(0.09)
    static let textPrimary = Color.white
    static let textSecondary = Color.white.opacity(0.66)
    static let textMuted = Color.white.opacity(0.42)

    static func formatDuration(_ seconds: Double) -> String {
        guard seconds.isFinite && seconds > 0 else { return "0:00" }
        let total = Int(seconds)
        let hours = total / 3600
        let mins = (total % 3600) / 60
        let secs = total % 60
        if hours > 0 {
            return String(format: "%d:%02d:%02d", hours, mins, secs)
        }
        return String(format: "%d:%02d", mins, secs)
    }
}

/// Dual-tone ambient colors sampled from the playing track's artwork.
struct AmbientPalette: Equatable {
    let primary: Color
    let secondary: Color

    static let `default` = AmbientPalette(
        primary: Color(red: 0.18, green: 0.11, blue: 0.15),
        secondary: Color(red: 0.08, green: 0.08, blue: 0.11)
    )

    /// Samples a tiny 16x16 downscale of `image` into upper-left and lower-right vibrant dark tones.
    static func extract(from image: UIImage) -> AmbientPalette {
        guard let cg = image.cgImage else { return .default }
        let side = 16
        var pixels = [UInt8](repeating: 0, count: side * side * 4)
        let colorSpace = CGColorSpaceCreateDeviceRGB()
        guard let ctx = CGContext(
            data: &pixels,
            width: side,
            height: side,
            bitsPerComponent: 8,
            bytesPerRow: side * 4,
            space: colorSpace,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else {
            return .default
        }
        ctx.draw(cg, in: CGRect(x: 0, y: 0, width: side, height: side))

        func pickTone(upperHalf: Bool) -> Color {
            var rSum = 0.0, gSum = 0.0, bSum = 0.0, wSum = 0.0
            for y in 0..<side {
                for x in 0..<side {
                    let isUpper = (x + y) < side
                    if isUpper != upperHalf { continue }
                    let idx = (y * side + x) * 4
                    let r = Double(pixels[idx]) / 255.0
                    let g = Double(pixels[idx + 1]) / 255.0
                    let b = Double(pixels[idx + 2]) / 255.0
                    let mx = max(r, g, b)
                    let mn = min(r, g, b)
                    let sat = mx > 0.01 ? (mx - mn) / mx : 0.0
                    let weight = 0.25 + sat * sat * 2.2
                    rSum += r * weight
                    gSum += g * weight
                    bSum += b * weight
                    wSum += weight
                }
            }
            guard wSum > 0 else { return AppTheme.obsidian }
            let r = min(0.42, (rSum / wSum) * 0.55 + 0.06)
            let g = min(0.42, (gSum / wSum) * 0.55 + 0.06)
            let b = min(0.46, (bSum / wSum) * 0.55 + 0.08)
            return Color(red: r, green: g, blue: b)
        }

        return AmbientPalette(primary: pickTone(upperHalf: true), secondary: pickTone(upperHalf: false))
    }
}

/// Rewrites Google CDN (`=wN-hN` / `=sN`) thumbnail URLs to request sharp Retina pixel sizes.
enum ImageURL {
    static func sized(_ urlString: String, width: Int, height: Int) -> String {
        guard !urlString.isEmpty else { return urlString }
        if let eqRange = urlString.range(of: "=w") {
            let prefix = urlString[..<eqRange.lowerBound]
            let rest = urlString[eqRange.upperBound...]
            let wDigits = rest.prefix(while: \.isNumber)
            let afterW = rest.dropFirst(wDigits.count)
            if !wDigits.isEmpty, afterW.hasPrefix("-h") {
                let afterHPrefix = afterW.dropFirst(2)
                let hDigits = afterHPrefix.prefix(while: \.isNumber)
                if !hDigits.isEmpty {
                    let suffix = afterHPrefix.dropFirst(hDigits.count)
                    return "\(prefix)=w\(width)-h\(height)\(suffix)"
                }
            }
        }
        if (urlString.contains("googleusercontent.com") || urlString.contains("ggpht.com")),
           let eqIdx = urlString.lastIndex(of: "=") {
            let opts = urlString[urlString.index(after: eqIdx)...]
            if opts.hasPrefix("s") {
                let digits = opts.dropFirst().prefix(while: \.isNumber)
                if !digits.isEmpty {
                    let crop = opts.split(separator: "-").contains(where: { $0 == "c" || $0 == "p" }) || width == height
                    let flag = crop ? "-p" : ""
                    return "\(urlString[..<eqIdx])=w\(width)-h\(height)\(flag)-l90-rj"
                }
            }
        }
        return urlString
    }

    static func bucketedPx(for points: CGFloat) -> Int {
        let px = Int(ceil(points * 3.0))
        for bucket in [180, 360, 600, 900] where px <= bucket {
            return bucket
        }
        return 1080
    }
}

/// Overflow-safe cover artwork view with Retina pixel sizing, strict clipping, and tap-target boundaries.
struct CoverArtwork: View {
    let urlString: String
    let size: CGFloat
    var cornerRadius: CGFloat = 10
    var isCircle: Bool = false

    var body: some View {
        let px = ImageURL.bucketedPx(for: size)
        let resolved = ImageURL.sized(urlString, width: px, height: px)
        Group {
            if let url = URL(string: resolved), !resolved.isEmpty {
                AsyncImage(url: url) { phase in
                    switch phase {
                    case .success(let img):
                        img.resizable().scaledToFill()
                    default:
                        placeholder
                    }
                }
            } else {
                placeholder
            }
        }
        .frame(width: size, height: size)
        .clipped()
        .clipShape(shape)
        .contentShape(shape)
    }

    private var shape: AnyShape {
        if isCircle {
            AnyShape(Circle())
        } else {
            AnyShape(RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
        }
    }

    private var placeholder: some View {
        ZStack {
            AppTheme.surface
            Image(systemName: "music.note")
                .font(.system(size: max(14, size * 0.3)))
                .foregroundStyle(AppTheme.textMuted)
        }
    }
}

/// Reusable dual-tone ambient gradient backdrop used in Now Playing and Home top wash.
struct AmbientBackdrop: View {
    let palette: AmbientPalette
    var immersive: Bool = true
    var showGlow: Bool = true

    var body: some View {
        ZStack {
            AppTheme.obsidian
            if showGlow {
                if immersive {
                    LinearGradient(
                        colors: [palette.primary, palette.secondary, AppTheme.obsidian],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    )
                    .opacity(0.95)
                } else {
                    LinearGradient(
                        colors: [palette.primary.opacity(0.55), AppTheme.obsidian.opacity(0.0)],
                        startPoint: .top,
                        endPoint: UnitPoint(x: 0.5, y: 0.42)
                    )
                }
            }
        }
        .ignoresSafeArea()
    }
}
