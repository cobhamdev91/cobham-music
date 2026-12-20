import SwiftUI
import UIKit
import WebKit

enum AppIconOption: String, CaseIterable, Identifiable {
    case cobham = "default"
    case crimson = "crimson"
    case pearl = "pearl"
    case copper = "copper"
    case emerald = "emerald"
    case graphite = "obsidian"
    case amber = "gold"
    case ocean = "ocean"
    case aurora = "aurora"
    case sunset = "sunset"

    var id: String { rawValue }

    var label: String {
        switch self {
        case .cobham: return "Cobham"
        case .crimson: return "Crimson"
        case .pearl: return "Pearl"
        case .copper: return "Copper"
        case .emerald: return "Emerald"
        case .graphite: return "Graphite"
        case .amber: return "Amber"
        case .ocean: return "Ocean"
        case .aurora: return "Aurora"
        case .sunset: return "Sunset"
        }
    }

    /// Maps to Xcode `.appiconset` names while preserving all 5 legacy alternate icon names.
    var alternateIconName: String? {
        switch self {
        case .cobham: return nil
        case .crimson: return "AppIconCrimson"
        case .pearl: return "AppIconPearl"
        case .copper: return "AppIconCopper"
        case .emerald: return "AppIconEmerald"
        case .graphite: return "AppIconObsidian"
        case .amber: return "AppIconGold"
        case .ocean: return "AppIconOcean"
        case .aurora: return "AppIconAurora"
        case .sunset: return "AppIconSunset"
        }
    }

    var previewAssetName: String {
        "IconPreview_\(rawValue)"
    }

    static var current: AppIconOption {
        let active = UIApplication.shared.alternateIconName
        return allCases.first(where: { $0.alternateIconName == active }) ?? .cobham
    }
}

/// 15 seasonal & holiday Home Screen icon variants baked onto the flagship Cobham logo.
enum SeasonalHomeIcon: String, CaseIterable, Identifiable {
    case winter = "winter"
    case christmas = "christmas"
    case tet = "tet"
    case spring = "spring"
    case summer = "summer"
    case autumn = "autumn"
    case midAutumn = "mid_autumn"
    case halloween = "halloween"
    case valentine = "valentine"
    case womensDay = "womens_day"
    case teachersDay = "teachers_day"
    case birthday = "birthday"
    case newYear = "new_year"
    case hungKings = "hung_kings"
    case nationalDay = "national_day"

    var id: String { rawValue }

    var alternateIconName: String {
        switch self {
        case .winter: return "AppIconSeasonalWinter"
        case .christmas: return "AppIconSeasonalChristmas"
        case .tet: return "AppIconSeasonalTet"
        case .spring: return "AppIconSeasonalSpring"
        case .summer: return "AppIconSeasonalSummer"
        case .autumn: return "AppIconSeasonalAutumn"
        case .midAutumn: return "AppIconSeasonalMidAutumn"
        case .halloween: return "AppIconSeasonalHalloween"
        case .valentine: return "AppIconSeasonalValentine"
        case .womensDay: return "AppIconSeasonalWomensDay"
        case .teachersDay: return "AppIconSeasonalTeachersDay"
        case .birthday: return "AppIconSeasonalBirthday"
        case .newYear: return "AppIconSeasonalNewYear"
        case .hungKings: return "AppIconSeasonalHungKings"
        case .nationalDay: return "AppIconSeasonalNationalDay"
        }
    }

    var previewAssetName: String {
        "IconPreview_seasonal_\(rawValue)"
    }

    static func forOccasion(_ occasionId: String?) -> SeasonalHomeIcon? {
        guard let occasionId else { return nil }
        return allCases.first(where: { $0.rawValue == occasionId })
    }

    static var current: SeasonalHomeIcon? {
        guard let active = UIApplication.shared.alternateIconName else { return nil }
        return allCases.first(where: { $0.alternateIconName == active })
    }
}

/// Reusable iOS SwiftUI App Icon switcher embedded in Settings -> Themes.
struct AppIconPickerSection: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var errorMsg: String?

    private let columns = [
        GridItem(.flexible(), spacing: 10),
        GridItem(.flexible(), spacing: 10),
        GridItem(.flexible(), spacing: 10),
    ]

    var body: some View {
        let l10n = player.l10n
        let activeSeasonal = SeasonalHomeIcon.forOccasion(player.activeLogoOccasionId)
        Section {
            LazyVGrid(columns: columns, spacing: 14) {
                ForEach(AppIconOption.allCases) { option in
                    let active = player.selectedSeasonalHomeIcon == nil && player.selectedAppIcon == option
                    Button {
                        applyIcon(option)
                    } label: {
                        VStack(spacing: 6) {
                            ZStack(alignment: .bottomTrailing) {
                                CobhamBrandLogo(
                                    option: option,
                                    occasionId: player.activeLogoOccasionId,
                                    size: 58,
                                    cornerRadius: 14,
                                    borderColor: active ? player.accent : Color.white.opacity(0.14),
                                    borderWidth: active ? 2 : 0.75
                                )
                                if active {
                                    Image(systemName: "checkmark.circle.fill")
                                        .font(.system(size: 16))
                                        .foregroundStyle(player.accent)
                                        .background(Circle().fill(Color.black))
                                        .offset(x: 3, y: 3)
                                }
                            }
                            Text(l10n.appIconName(option))
                                .font(.caption2.weight(active ? .semibold : .medium))
                                .foregroundStyle(active ? player.accent : AppTheme.textPrimary)
                                .lineLimit(1)
                        }
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 6)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.vertical, 6)

            if let activeSeasonal {
                let occName = occasionDisplayName(activeSeasonal.rawValue, locale: l10n.locale)
                let isApplied = player.selectedSeasonalHomeIcon == activeSeasonal
                Button {
                    applySeasonalHomeIcon(activeSeasonal)
                } label: {
                    HStack(spacing: 12) {
                        Image(activeSeasonal.previewAssetName)
                            .resizable()
                            .scaledToFill()
                            .frame(width: 44, height: 44)
                            .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                            .overlay(
                                RoundedRectangle(cornerRadius: 10, style: .continuous)
                                    .stroke(isApplied ? player.accent : Color.white.opacity(0.16), lineWidth: isApplied ? 2 : 0.75)
                            )
                        VStack(alignment: .leading, spacing: 2) {
                            Text(l10n.applyCurrentSeasonalHomeIcon)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(AppTheme.textPrimary)
                            Text(occName)
                                .font(.caption)
                                .foregroundStyle(isApplied ? player.accent : AppTheme.textSecondary)
                        }
                        Spacer()
                        Image(systemName: isApplied ? "checkmark.circle.fill" : "sparkles")
                            .foregroundStyle(player.accent)
                    }
                    .padding(.vertical, 4)
                }
                .buttonStyle(.plain)
            }

            VStack(alignment: .leading, spacing: 8) {
                Text(l10n.seasonalHomeIconSection)
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(AppTheme.textSecondary)
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 12) {
                        ForEach(SeasonalHomeIcon.allCases) { sIcon in
                            let active = player.selectedSeasonalHomeIcon == sIcon
                            Button {
                                applySeasonalHomeIcon(sIcon)
                            } label: {
                                VStack(spacing: 5) {
                                    ZStack(alignment: .bottomTrailing) {
                                        Image(sIcon.previewAssetName)
                                            .resizable()
                                            .scaledToFill()
                                            .frame(width: 54, height: 54)
                                            .clipShape(RoundedRectangle(cornerRadius: 13, style: .continuous))
                                            .overlay(
                                                RoundedRectangle(cornerRadius: 13, style: .continuous)
                                                    .stroke(active ? player.accent : Color.white.opacity(0.14), lineWidth: active ? 2 : 0.75)
                                            )
                                        if active {
                                            Image(systemName: "checkmark.circle.fill")
                                                .font(.system(size: 15))
                                                .foregroundStyle(player.accent)
                                                .background(Circle().fill(Color.black))
                                                .offset(x: 3, y: 3)
                                        }
                                    }
                                    Text(occasionDisplayName(sIcon.rawValue, locale: l10n.locale))
                                        .font(.caption2.weight(active ? .semibold : .medium))
                                        .foregroundStyle(active ? player.accent : AppTheme.textPrimary)
                                        .lineLimit(1)
                                        .frame(width: 68)
                                }
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.vertical, 4)
                }
            }

            if let errorMsg {
                Text(errorMsg)
                    .font(.caption)
                    .foregroundStyle(player.accent)
            }
        } header: {
            Text(l10n.appIconSectionTitle)
        } footer: {
            Text(l10n.seasonalHomeIconIosHint)
        }
        .onAppear {
            player.selectedAppIcon = .current
            player.selectedSeasonalHomeIcon = .current
        }
    }

    private func occasionDisplayName(_ id: String, locale: ResolvedLocale) -> String {
        if let spec = player.occasionCatalog.first(where: { $0.id == id }) {
            return "\(spec.emoji) \(spec.name.localized(for: locale))"
        }
        return id.replacingOccurrences(of: "_", with: " ").capitalized
    }

    private func applyIcon(_ option: AppIconOption) {
        guard UIApplication.shared.supportsAlternateIcons else {
            errorMsg = player.l10n.appIconUnsupportedError
            return
        }
        errorMsg = nil
        UIApplication.shared.setAlternateIconName(option.alternateIconName) { err in
            DispatchQueue.main.async {
                if let err {
                    errorMsg = err.localizedDescription
                } else {
                    player.selectedAppIcon = option
                    player.selectedSeasonalHomeIcon = nil
                }
            }
        }
    }

    private func applySeasonalHomeIcon(_ icon: SeasonalHomeIcon) {
        guard UIApplication.shared.supportsAlternateIcons else {
            errorMsg = player.l10n.appIconUnsupportedError
            return
        }
        errorMsg = nil
        UIApplication.shared.setAlternateIconName(icon.alternateIconName) { err in
            DispatchQueue.main.async {
                if let err {
                    errorMsg = err.localizedDescription
                } else {
                    player.selectedAppIcon = .cobham
                    player.selectedSeasonalHomeIcon = icon
                }
            }
        }
    }
}

/// Spotify account connection + playlist/album/track sync to YouTube Music & Cobham Music.
struct SpotifySyncView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @AppStorage("spotify_cred") private var spotifyCred: String = ""
    @AppStorage("spotify_profile_name") private var spotifyProfileName: String = ""

    @State private var showWebLogin = false
    @State private var profile: SpotifyProfile?
    @State private var playlists: [SpotifyCollection] = []
    @State private var loadingAccount = false
    @State private var linkInput = ""
    @State private var syncing = false
    @State private var statusMessage: String?
    @State private var isErrorStatus = false

    private let spotifyGreen = Color(red: 0.114, green: 0.725, blue: 0.329)

    private var isVi: Bool {
        player.language == .vi || (player.language == .auto && Locale.preferredLanguages.first?.hasPrefix("vi") == true)
    }

    var body: some View {
        Form {
            // 1. Account Section
            Section(isVi ? "Tài khoản Spotify" : "Spotify Account") {
                if loadingAccount {
                    HStack(spacing: 10) {
                        ProgressView().tint(spotifyGreen)
                        Text(isVi ? "Đang tải tài khoản Spotify..." : "Loading Spotify account...")
                            .font(.subheadline)
                            .foregroundStyle(AppTheme.textSecondary)
                    }
                } else if let profile {
                    HStack(spacing: 12) {
                        if !profile.avatar.isEmpty {
                            CoverArtwork(urlString: profile.avatar, size: 42, cornerRadius: 21, isCircle: true)
                        } else {
                            Image(systemName: "person.crop.circle.fill")
                                .font(.system(size: 36))
                                .foregroundStyle(spotifyGreen)
                        }
                        VStack(alignment: .leading, spacing: 2) {
                            Text(profile.name)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(.white)
                            Text(profile.email.isEmpty ? (isVi ? "Đã kết nối" : "Connected") : profile.email)
                                .font(.caption)
                                .foregroundStyle(spotifyGreen)
                        }
                    }
                    Button(role: .destructive) {
                        spotifyCred = ""
                        spotifyProfileName = ""
                        self.profile = nil
                        self.playlists = []
                        self.statusMessage = nil
                    } label: {
                        Label(
                            isVi ? "Ngắt kết nối Spotify" : "Disconnect Spotify",
                            systemImage: "rectangle.portrait.and.arrow.right"
                        )
                    }
                } else {
                    Button {
                        showWebLogin = true
                    } label: {
                        HStack {
                            Image(systemName: "arrow.triangle.2.circlepath.circle.fill")
                                .foregroundStyle(spotifyGreen)
                            Text(
                                spotifyCred.isEmpty
                                    ? (isVi ? "Kết nối tài khoản Spotify" : "Connect Spotify Account")
                                    : (isVi ? "Đăng nhập lại Spotify" : "Reconnect Spotify Account")
                            )
                            .fontWeight(.semibold)
                            .foregroundStyle(spotifyGreen)
                        }
                    }
                    if !spotifyCred.isEmpty {
                        Button(role: .destructive) {
                            spotifyCred = ""
                            spotifyProfileName = ""
                            self.profile = nil
                            self.playlists = []
                            self.statusMessage = nil
                        } label: {
                            Label(
                                isVi ? "Xoá phiên Spotify đã lưu" : "Clear Saved Spotify Session",
                                systemImage: "trash"
                            )
                        }
                    }
                }
            }

            // 2. Zero-login Public Link Import
            Section(isVi ? "Nhập link Spotify (Không cần đăng nhập)" : "Import Spotify Link (No Login Needed)") {
                TextField(
                    isVi ? "Dán link playlist, album hoặc bài hát Spotify..." : "Paste Spotify playlist, album, or track URL...",
                    text: $linkInput
                )
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()

                Button {
                    Task { await runImport(target: linkInput.trimmingCharacters(in: .whitespacesAndNewlines), saveToYtm: false) }
                } label: {
                    HStack {
                        Label(
                            isVi ? "Nhập & Phát ngay" : "Import & Play Now",
                            systemImage: "play.fill"
                        )
                        .foregroundStyle(spotifyGreen)
                        if syncing { Spacer(); ProgressView().tint(spotifyGreen) }
                    }
                }
                .disabled(linkInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || syncing)

                Button {
                    Task { await runImport(target: linkInput.trimmingCharacters(in: .whitespacesAndNewlines), saveToYtm: true) }
                } label: {
                    Label(
                        isVi ? "Đồng bộ sang Playlist YouTube Music" : "Sync to YouTube Music Playlist",
                        systemImage: "text.badge.plus"
                    )
                    .foregroundStyle(player.isSignedIn ? player.accent : AppTheme.textMuted)
                }
                .disabled(linkInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || syncing || !player.isSignedIn)

                if let statusMessage {
                    Text(statusMessage)
                        .font(.caption)
                        .foregroundStyle(isErrorStatus ? player.accent : spotifyGreen)
                }
            }

            // 3. Connected Spotify Playlists
            if !playlists.isEmpty {
                Section(isVi ? "Playlist Spotify của bạn" : "Your Spotify Playlists") {
                    ForEach(playlists) { pl in
                        let target = pl.kind == "liked" ? "liked" : "spotify:playlist:\(pl.id)"
                        HStack(spacing: 12) {
                            CoverArtwork(urlString: pl.cover, size: 44, cornerRadius: 8)
                            VStack(alignment: .leading, spacing: 2) {
                                Text(pl.title)
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(.white)
                                    .lineLimit(1)
                                Text("\(pl.trackCount) tracks\(pl.owner.isEmpty ? "" : " • \(pl.owner)")")
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.textSecondary)
                                    .lineLimit(1)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)

                            Button {
                                Task { await runImport(target: target, saveToYtm: false) }
                            } label: {
                                Image(systemName: "play.circle.fill")
                                    .font(.title3)
                                    .foregroundStyle(spotifyGreen)
                            }
                            .buttonStyle(.plain)
                            .disabled(syncing)

                            if player.isSignedIn {
                                Button {
                                    Task { await runImport(target: target, saveToYtm: true) }
                                } label: {
                                    Image(systemName: "plus.circle.fill")
                                        .font(.title3)
                                        .foregroundStyle(player.accent)
                                }
                                .buttonStyle(.plain)
                                .disabled(syncing)
                            }
                        }
                    }
                }
            }
        }
        .compatHiddenScrollBackground()
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(isVi ? "Đồng bộ Spotify" : "Spotify Sync")
        .navigationBarTitleDisplayMode(.inline)
        .sheet(isPresented: $showWebLogin) {
            SpotifySignInSheet { capturedCookie in
                spotifyCred = capturedCookie
                showWebLogin = false
                Task { await loadAccount() }
            }
        }
        .task {
            if !spotifyCred.isEmpty {
                await loadAccount()
            }
        }
    }

    private func loadAccount() async {
        guard !spotifyCred.isEmpty else { return }
        loadingAccount = true
        statusMessage = nil
        do {
            let p = try await CoreBridge.spotifyProfile(cred: spotifyCred)
            profile = p
            spotifyProfileName = p.name
            isErrorStatus = false
            playlists = (try? await CoreBridge.spotifyPlaylists(cred: spotifyCred)) ?? []
        } catch {
            profile = nil
            spotifyProfileName = ""
            playlists = []
            isErrorStatus = true
            statusMessage = error.localizedDescription
        }
        loadingAccount = false
    }

    private func runImport(target: String, saveToYtm: Bool) async {
        guard !target.isEmpty, !syncing else { return }
        syncing = true
        isErrorStatus = false
        statusMessage = isVi ? "Đang khớp bài hát sang YouTube Music..." : "Matching tracks on YouTube Music..."
        do {
            let imported = try await CoreBridge.spotifyImport(urlOrId: target, cred: spotifyCred)
            let res = try await CoreBridge.spotifySync(
                ytmCookie: player.cookie,
                lang: player.language.hlCode,
                playlistTitle: imported.title,
                tracks: imported.tracks,
                saveToPlaylist: saveToYtm
            )
            if !res.items.isEmpty {
                player.playList(res.items, startAt: 0, context: imported.title)
            }
            if saveToYtm && !res.playlistId.isEmpty {
                statusMessage = "✓ \(imported.title): \(res.matchedCount)/\(res.totalCount) → YouTube Music"
            } else {
                statusMessage = "✓ \(imported.title): \(res.matchedCount)/\(res.totalCount)"
            }
        } catch {
            isErrorStatus = true
            statusMessage = error.localizedDescription
        }
        syncing = false
    }
}

private struct SpotifySignInSheet: View {
    @Environment(\.dismiss) private var dismiss
    let onCaptured: (String) -> Void

    var body: some View {
        NavigationView {
            SpotifySignInWebView(onCaptured: onCaptured)
                .navigationTitle("Spotify")
                .navigationBarTitleDisplayMode(.inline)
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) {
                        Button("Cancel") { dismiss() }
                    }
                }
        }
        .navigationViewStyle(.stack)
    }
}

private struct SpotifySignInWebView: UIViewRepresentable {
    let onCaptured: (String) -> Void

    func makeCoordinator() -> Coordinator {
        Coordinator(onCaptured: onCaptured)
    }

    func makeUIView(context: Context) -> WKWebView {
        let cfg = WKWebViewConfiguration()
        cfg.websiteDataStore = .nonPersistent()
        let web = WKWebView(frame: .zero, configuration: cfg)
        web.navigationDelegate = context.coordinator
        if let url = URL(string: "https://accounts.spotify.com/login?continue=https%3A%2F%2Fopen.spotify.com%2F") {
            web.load(URLRequest(url: url))
        }
        return web
    }

    func updateUIView(_ uiView: WKWebView, context: Context) {}

    final class Coordinator: NSObject, WKNavigationDelegate {
        let onCaptured: (String) -> Void
        private var captured = false

        init(onCaptured: @escaping (String) -> Void) {
            self.onCaptured = onCaptured
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            guard !captured else { return }
            webView.configuration.websiteDataStore.httpCookieStore.getAllCookies { [weak self] cookies in
                guard let self, !self.captured else { return }
                if let spDc = cookies.first(where: { $0.name == "sp_dc" && $0.domain.contains("spotify.com") && !$0.value.isEmpty }) {
                    self.captured = true
                    DispatchQueue.main.async {
                        self.onCaptured("sp_dc=\(spDc.value)")
                    }
                }
            }
        }
    }
}
