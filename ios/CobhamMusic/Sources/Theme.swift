import SwiftUI
import UIKit

extension Color {
    /// Parses a `#RRGGBB` or `#AARRGGBB` hex string safely with a dark neutral fallback.
    init(hex: String) {
        let cleaned = hex.trimmingCharacters(in: CharacterSet.alphanumerics.inverted)
        var value: UInt64 = 0
        Scanner(string: cleaned).scanHexInt64(&value)
        let r, g, b, a: Double
        switch cleaned.count {
        case 6:
            r = Double((value >> 16) & 0xFF) / 255.0
            g = Double((value >> 8) & 0xFF) / 255.0
            b = Double(value & 0xFF) / 255.0
            a = 1.0
        case 8:
            a = Double((value >> 24) & 0xFF) / 255.0
            r = Double((value >> 16) & 0xFF) / 255.0
            g = Double((value >> 8) & 0xFF) / 255.0
            b = Double(value & 0xFF) / 255.0
        default:
            r = 0.08
            g = 0.08
            b = 0.10
            a = 1.0
        }
        self.init(.sRGB, red: r, green: g, blue: b, opacity: a)
    }
}

enum AccentPreset: String, CaseIterable, Identifiable {
    case crimson, ocean, emerald, amber, violet, sakura, gold
    var id: String { rawValue }

    var color: Color {
        switch self {
        case .crimson: return Color(hex: "#FF4261")
        case .ocean: return Color(hex: "#339EFF")
        case .emerald: return Color(hex: "#29CC85")
        case .amber: return Color(hex: "#FFA82E")
        case .violet: return Color(hex: "#A870FF")
        case .sakura: return Color(hex: "#FF7EB6")
        case .gold: return Color(hex: "#FACC15")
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

enum AppearanceMode: String, CaseIterable, Identifiable {
    case system, dark, light
    var id: String { rawValue }

    var preferredColorScheme: ColorScheme? {
        switch self {
        case .system: return nil
        case .dark: return .dark
        case .light: return .light
        }
    }
}

enum NowPlayingStyleOption: String, CaseIterable, Identifiable {
    case carousel
    case vinyl
    case fullbleed
    case lyricsFocus = "lyrics_focus"

    var id: String { rawValue }
}

enum SeasonalModeOption: String, CaseIterable, Identifiable {
    case auto, manual, off
    var id: String { rawValue }
}

enum EffectIntensityOption: String, CaseIterable, Identifiable {
    case subtle, medium, vivid
    var id: String { rawValue }

    var maxParticles: Int {
        switch self {
        case .subtle: return 16
        case .medium: return 28
        case .vivid: return 42
        }
    }

    var opacityScale: Double {
        switch self {
        case .subtle: return 0.65
        case .medium: return 1.0
        case .vivid: return 1.25
        }
    }
}

/// Single source of truth for Cobham Music iOS colors, layout tokens, and reusable visual helpers.
/// Dynamically updated when the user switches any of the 14 Theme Presets, Light/Dark mode,
/// or Dynamic Cover Accent so every screen adapts immediately without breaking legacy call sites.
enum AppTheme {
    private(set) static var isLight: Bool = false
    private(set) static var accent: Color = AccentPreset.saved.color
    private(set) static var obsidian: Color = BackgroundStyle.saved.bgColor
    private(set) static var surface: Color = BackgroundStyle.saved.surfaceColor
    private(set) static var surfaceElevated: Color = Color(hex: "#25252C")
    private(set) static var gradientStart: Color = Color(hex: "#2E1A26")
    private(set) static var gradientEnd: Color = Color(hex: "#0E0E11")
    private(set) static var glassAlpha: Double = 0.20
    private(set) static var cardRadius: CGFloat = 14
    private(set) static var lyricGlow: Bool = false

    static var card: Color {
        isLight
            ? Color.black.opacity(0.05)
            : Color.white.opacity(max(0.06, min(0.14, glassAlpha * 0.28)))
    }

    static var subtleBorder: Color {
        isLight ? Color.black.opacity(0.10) : Color.white.opacity(0.10)
    }

    static var textPrimary: Color {
        isLight ? Color(red: 0.08, green: 0.08, blue: 0.11) : Color.white
    }

    static var textSecondary: Color {
        isLight ? Color.black.opacity(0.62) : Color.white.opacity(0.66)
    }

    static var textMuted: Color {
        isLight ? Color.black.opacity(0.42) : Color.white.opacity(0.42)
    }

    /// Synchronizes all shared static theme tokens with the active `ThemePresetSpec` and appearance mode.
    static func apply(preset: ThemePresetSpec, isLightMode: Bool, resolvedAccent: Color) {
        isLight = isLightMode
        accent = resolvedAccent
        glassAlpha = preset.glassAlpha
        cardRadius = CGFloat(preset.cardRadius)
        lyricGlow = preset.lyricGlow

        if isLightMode && !preset.isLight {
            obsidian = Color(hex: "#F7F6FA")
            surface = Color(hex: "#FFFFFF")
            surfaceElevated = Color(hex: "#EFEDF5")
            gradientStart = resolvedAccent.opacity(0.18)
            gradientEnd = Color(hex: "#F7F6FA")
        } else if !isLightMode && preset.isLight {
            obsidian = Color(hex: "#0E0E11")
            surface = Color(hex: "#1C1C21")
            surfaceElevated = Color(hex: "#25252C")
            gradientStart = resolvedAccent.opacity(0.28)
            gradientEnd = Color(hex: "#0E0E11")
        } else {
            obsidian = Color(hex: preset.bgHex)
            surface = Color(hex: preset.surfaceHex)
            surfaceElevated = Color(hex: preset.surfaceElevatedHex)
            gradientStart = Color(hex: preset.gradientStartHex)
            gradientEnd = Color(hex: preset.gradientEndHex)
        }
    }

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

/// Dual-tone ambient colors plus a vibrant dynamic accent sampled from the playing track's artwork.
struct AmbientPalette: Equatable {
    let primary: Color
    let secondary: Color
    let vibrantAccent: Color

    static let `default` = AmbientPalette(
        primary: Color(red: 0.18, green: 0.11, blue: 0.15),
        secondary: Color(red: 0.08, green: 0.08, blue: 0.11),
        vibrantAccent: Color(hex: "#FF4261")
    )

    /// Samples a tiny 16x16 downscale of `image` into upper-left/lower-right tones and a vibrant cover accent.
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

        // Vibrant accent: prefer saturated mid-bright pixels with safe legibility boost.
        var bestR = 1.0, bestG = 0.26, bestB = 0.38, bestScore = 0.0
        for y in 0..<side {
            for x in 0..<side {
                let idx = (y * side + x) * 4
                let r = Double(pixels[idx]) / 255.0
                let g = Double(pixels[idx + 1]) / 255.0
                let b = Double(pixels[idx + 2]) / 255.0
                let mx = max(r, g, b)
                let mn = min(r, g, b)
                let sat = mx > 0.01 ? (mx - mn) / mx : 0.0
                let lum = 0.299 * r + 0.587 * g + 0.114 * b
                let lumFit = 1.0 - abs(lum - 0.56) * 1.4
                let score = sat * sat * max(0.1, lumFit)
                if score > bestScore {
                    bestScore = score
                    bestR = r
                    bestG = g
                    bestB = b
                }
            }
        }
        let vibrant: Color
        if bestScore > 0.08 {
            let boost = max(bestR, bestG, bestB) < 0.72 ? 1.25 : 1.0
            vibrant = Color(
                red: min(1.0, bestR * boost),
                green: min(1.0, bestG * boost),
                blue: min(1.0, bestB * boost)
            )
        } else {
            vibrant = Color(hex: "#FF4261")
        }

        return AmbientPalette(
            primary: pickTone(upperHalf: true),
            secondary: pickTone(upperHalf: false),
            vibrantAccent: vibrant
        )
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
        .compatCoverClip(isCircle: isCircle, cornerRadius: cornerRadius)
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
                    if AppTheme.isLight {
                        LinearGradient(
                            colors: [palette.vibrantAccent.opacity(0.28), AppTheme.gradientStart, AppTheme.obsidian],
                            startPoint: .topLeading,
                            endPoint: .bottomTrailing
                        )
                    } else {
                        LinearGradient(
                            colors: [palette.primary, palette.secondary, AppTheme.obsidian],
                            startPoint: .topLeading,
                            endPoint: .bottomTrailing
                        )
                        .opacity(0.95)
                    }
                } else {
                    LinearGradient(
                        colors: [
                            (AppTheme.isLight ? AppTheme.gradientStart : palette.primary).opacity(0.55),
                            AppTheme.obsidian.opacity(0.0)
                        ],
                        startPoint: .top,
                        endPoint: UnitPoint(x: 0.5, y: 0.42)
                    )
                }
            } else {
                LinearGradient(
                    colors: [AppTheme.gradientStart.opacity(0.45), AppTheme.gradientEnd],
                    startPoint: .topLeading,
                    endPoint: .bottomTrailing
                )
            }
        }
        .ignoresSafeArea()
    }
}

/// Rotating vinyl record artwork view used by the `Spinning Vinyl` Now Playing style.
struct SpinningVinylDisc: View {
    let urlString: String
    let size: CGFloat
    let isPlaying: Bool
    let accent: Color

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        TimelineView(.animation(minimumInterval: 1.0 / 60.0, paused: !isPlaying || reduceMotion)) { timeline in
            let angle = (isPlaying && !reduceMotion)
                ? Angle.degrees((timeline.date.timeIntervalSinceReferenceDate * 24.0).truncatingRemainder(dividingBy: 360.0))
                : .zero

            ZStack {
                // Outer matte-black vinyl platter with subtle specular sheen
                Circle()
                    .fill(
                        AngularGradient(
                            colors: [
                                Color(white: 0.08),
                                Color(white: 0.16),
                                Color(white: 0.06),
                                Color(white: 0.18),
                                Color(white: 0.08)
                            ],
                            center: .center
                        )
                    )
                    .frame(width: size, height: size)

                // Concentric micro-grooves
                ForEach([0.92, 0.84, 0.76], id: \.self) { ratio in
                    Circle()
                        .stroke(Color.white.opacity(0.08), lineWidth: 0.8)
                        .frame(width: size * ratio, height: size * ratio)
                }

                // Circular album artwork center label
                CoverArtwork(urlString: urlString, size: size * 0.60, isCircle: true)
                    .overlay(Circle().stroke(accent.opacity(0.55), lineWidth: 2))

                // Center metallic spindle hole
                Circle()
                    .fill(Color.black)
                    .frame(width: max(12, size * 0.08), height: max(12, size * 0.08))
                    .overlay(Circle().stroke(Color.white.opacity(0.35), lineWidth: 1.2))
            }
            .rotationEffect(angle)
        }
        .frame(width: size, height: size)
    }
}

// MARK: - iOS 15 Compatibility Helpers

extension View {
    /// Clips and sets hit-testing shape without relying on iOS 16's `AnyShape`.
    @ViewBuilder
    func compatCoverClip(isCircle: Bool, cornerRadius: CGFloat) -> some View {
        if isCircle {
            self
                .clipShape(Circle())
                .contentShape(Circle())
        } else {
            let rect = RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
            self
                .clipShape(rect)
                .contentShape(rect)
        }
    }

    /// Hides List/Form scroll background on iOS 16+ (iOS 15 uses `UITableView.appearance()`).
    @ViewBuilder
    func compatHiddenScrollBackground() -> some View {
        if #available(iOS 16.0, *) {
            self.scrollContentBackground(.hidden)
        } else {
            self
        }
    }

    /// Applies medium/large sheet detents and visible drag indicator on iOS 16+.
    @ViewBuilder
    func compatSheetDetents() -> some View {
        if #available(iOS 16.0, *) {
            self
                .presentationDetents([.medium, .large])
                .presentationDragIndicator(.visible)
        } else {
            self
        }
    }

    /// Interactively dismisses keyboard on scroll when running on iOS 16+.
    @ViewBuilder
    func compatScrollDismissesKeyboard() -> some View {
        if #available(iOS 16.0, *) {
            self.scrollDismissesKeyboard(.interactively)
        } else {
            self
        }
    }
}
