import SwiftUI

/// Structured, searchable PC-style Settings hub mirroring Desktop's 4 groups & focused pages:
/// Listening (Playback, Sound, Equalizer & Pitch, Lyrics, Videos, Content), Look (Themes & Display),
/// Accounts (YouTube Music, ListenBrainz), and App (General, Downloads & Storage, Updates, About).
struct SettingsView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.openURL) private var openURL
    @StateObject private var updater = UpdateChecker()
    @State private var searchQuery = ""

    enum Category: String, CaseIterable, Identifiable {
        case playback, sound, equalizer, lyrics, videos, content
        case themes
        case account, connections
        case general, downloads, updates, about
        var id: String { rawValue }
    }

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            List {
                if !trimmedQuery.isEmpty {
                    let hits = matchingCategories(l10n: l10n)
                    if hits.isEmpty {
                        Text(l10n.noResults)
                            .font(.subheadline)
                            .foregroundStyle(AppTheme.textSecondary)
                            .listRowBackground(Color.clear)
                    } else {
                        Section {
                            ForEach(hits) { cat in
                                categoryRow(cat, l10n: l10n)
                            }
                        }
                    }
                } else {
                    // Quick account hero card at top of Settings
                    Section {
                        NavigationLink(value: Category.account) {
                            accountHero(l10n: l10n)
                        }
                        .listRowBackground(AppTheme.surface)
                    }

                    Section(l10n.groupListening) {
                        categoryRow(.playback, l10n: l10n)
                        categoryRow(.sound, l10n: l10n)
                        categoryRow(.equalizer, l10n: l10n)
                        categoryRow(.lyrics, l10n: l10n)
                        categoryRow(.videos, l10n: l10n)
                        categoryRow(.content, l10n: l10n)
                    }

                    Section(l10n.groupLook) {
                        categoryRow(.themes, l10n: l10n)
                    }

                    Section(l10n.groupAccounts) {
                        categoryRow(.account, l10n: l10n)
                        categoryRow(.connections, l10n: l10n)
                    }

                    Section(l10n.groupApp) {
                        categoryRow(.general, l10n: l10n)
                        categoryRow(.downloads, l10n: l10n)
                        categoryRow(.updates, l10n: l10n)
                        categoryRow(.about, l10n: l10n)
                    }
                }
            }
            .listStyle(.insetGrouped)
            .scrollContentBackground(.hidden)
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.tabSettings)
            .searchable(text: $searchQuery, prompt: l10n.settingsSearchPrompt)
            .navigationDestination(for: Category.self) { cat in
                destinationView(for: cat, l10n: l10n)
            }
            .task {
                if updater.latest == nil {
                    await updater.check()
                }
            }
        }
    }

    private var trimmedQuery: String {
        searchQuery.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
    }

    private func categoryMeta(_ cat: Category, l10n: L10n) -> (title: String, icon: String, badge: String?, keywords: String) {
        switch cat {
        case .playback:
            return (l10n.catPlayback, "play.fill", player.autoplayEnabled ? "Autoplay" : nil, "playback speed autoplay restore queue gapless")
        case .sound:
            return (l10n.catSound, "speaker.wave.2.fill", player.quality.rawValue.uppercased(), "sound quality normalize volume audio")
        case .equalizer:
            let b = player.eqConfig.enabled ? l10n.eqPresetName(player.eqConfig.presetId) : (player.pitchSemitones != 0 ? String(format: "%+d st", player.pitchSemitones) : nil)
            return (l10n.catEqualizer, "slider.horizontal.3", b, "equalizer eq bass boost preset pitch transpose")
        case .lyrics:
            return (l10n.catLyrics, "quote.bubble.fill", nil, "lyrics translation romanization font center offset")
        case .videos:
            return (l10n.catVideos, "film.fill", player.sponsorBlockEnabled ? "SponsorBlock" : nil, "video mv picture in picture sponsorblock skip")
        case .content:
            return (l10n.catContent, "shield.fill", player.contentCountry.rawValue.isEmpty ? "Auto" : player.contentCountry.rawValue, "content country region explicit clean filter")
        case .themes:
            return (l10n.catThemes, "paintpalette.fill", l10n.backgroundStyleName(player.backgroundStyle), "theme accent color background dark oled ambient mini player")
        case .account:
            return (l10n.catAccount, "person.crop.circle.fill", player.isSignedIn ? l10n.signedInAs : nil, "account google login cookie sign out")
        case .connections:
            return (l10n.catConnections, "link", player.listenBrainzUser.isEmpty ? nil : player.listenBrainzUser, "listenbrainz scrobble connection token")
        case .general:
            return (l10n.catGeneral, "gearshape.fill", player.language.displayName, "language english vietnamese chinese")
        case .downloads:
            return (l10n.catDownloads, "arrow.down.circle.fill", "\(player.downloads.count)", "downloads offline cache storage folders keep")
        case .updates:
            return (l10n.catUpdates, "arrow.triangle.2.circlepath", updater.hasUpdate ? "New" : "v\(updater.currentVersion)", "sidestore altstore ipa update version")
        case .about:
            return (l10n.catAbout, "info.circle.fill", "v\(updater.currentVersion) (\(updater.currentBuild))", "about privacy policy github")
        }
    }

    private func matchingCategories(l10n: L10n) -> [Category] {
        let q = trimmedQuery
        return Category.allCases.filter { cat in
            let meta = categoryMeta(cat, l10n: l10n)
            return meta.title.lowercased().contains(q)
                || meta.keywords.contains(q)
                || (meta.badge?.lowercased().contains(q) ?? false)
        }
    }

    private func categoryRow(_ cat: Category, l10n: L10n) -> some View {
        let meta = categoryMeta(cat, l10n: l10n)
        return NavigationLink(value: cat) {
            HStack(spacing: 12) {
                Image(systemName: meta.icon)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(player.accent)
                    .frame(width: 26, height: 26)
                    .background(player.accent.opacity(0.14), in: RoundedRectangle(cornerRadius: 7, style: .continuous))
                Text(meta.title)
                    .font(.subheadline.weight(.medium))
                    .foregroundStyle(.white)
                Spacer()
                if let badge = meta.badge {
                    Text(badge)
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }
            }
        }
        .listRowBackground(AppTheme.surface)
    }

    private func accountHero(l10n: L10n) -> some View {
        HStack(spacing: 12) {
            if let avatar = player.account?.avatar, !avatar.isEmpty {
                CoverArtwork(urlString: avatar, size: 46, cornerRadius: 23, isCircle: true)
            } else {
                Image(systemName: "person.crop.circle.fill")
                    .font(.system(size: 38))
                    .foregroundStyle(player.accent)
            }
            VStack(alignment: .leading, spacing: 2) {
                Text(player.isSignedIn ? (player.account?.name ?? l10n.signedInAs) : l10n.signInWithGoogle)
                    .font(.headline)
                    .foregroundStyle(.white)
                Text(player.isSignedIn ? (player.account?.handle ?? l10n.likedSongsSubtitle) : l10n.librarySignedOutBody)
                    .font(.caption)
                    .foregroundStyle(AppTheme.textSecondary)
                    .lineLimit(1)
            }
        }
        .padding(.vertical, 4)
    }

    @ViewBuilder
    private func destinationView(for cat: Category, l10n: L10n) -> some View {
        switch cat {
        case .playback:
            PlaybackSettingsPage()
        case .sound:
            SoundSettingsPage()
        case .equalizer:
            EqualizerSettingsPage()
        case .lyrics:
            LyricsSettingsPage()
        case .videos:
            VideosSettingsPage()
        case .content:
            ContentSettingsPage()
        case .themes:
            ThemesSettingsPage()
        case .account:
            AccountSettingsPage()
        case .connections:
            ConnectionsSettingsPage()
        case .general:
            GeneralSettingsPage()
        case .downloads:
            DownloadsSettingsPage()
        case .updates:
            UpdatesSettingsPage(updater: updater)
        case .about:
            AboutSettingsPage(updater: updater)
        }
    }
}

// MARK: - Sub-pages

private struct PlaybackSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                Toggle(l10n.autoplayLabel, isOn: $player.autoplayEnabled)
                    .tint(player.accent)
                Toggle(l10n.restoreSessionLabel, isOn: $player.restoreSessionEnabled)
                    .tint(player.accent)
                Picker(l10n.playbackSpeedTitle, selection: $player.playbackSpeed) {
                    Text("0.5×").tag(Float(0.5))
                    Text("0.75×").tag(Float(0.75))
                    Text("1×").tag(Float(1.0))
                    Text("1.25×").tag(Float(1.25))
                    Text("1.5×").tag(Float(1.5))
                    Text("2×").tag(Float(2.0))
                }
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catPlayback)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct SoundSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                Picker(l10n.settingsQuality, selection: $player.quality) {
                    ForEach(AudioQualityOption.allCases) { q in
                        Text(l10n.qualityLabel(q)).tag(q)
                    }
                }
                Toggle(l10n.normalizeVolumeLabel, isOn: $player.normalizeVolume)
                    .tint(player.accent)
            } footer: {
                Text("\(l10n.settingsQualityHint) \(l10n.normalizeVolumeHint)")
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catSound)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct EqualizerSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    private var presets: [EqPresetInfo] {
        player.eqPayload?.presets ?? EqConfig.fallbackPresets
    }

    private var bandLabels: [String] {
        player.eqPayload?.bandLabels ?? EqConfig.fallbackLabels
    }

    var body: some View {
        let l10n = player.l10n
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                HStack {
                    Toggle(isOn: Binding(
                        get: { player.eqConfig.enabled },
                        set: { enabled in
                            var cfg = player.eqConfig
                            cfg.enabled = enabled
                            player.eqConfig = cfg
                        }
                    )) {
                        Text(l10n.equalizerLabel).font(.headline)
                    }
                    .tint(player.accent)

                    Button(l10n.resetLabel) { player.resetEq() }
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(player.accent)
                        .padding(.leading, 8)
                }

                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        ForEach(presets) { preset in
                            let active = player.eqConfig.presetId == preset.id
                            Button { player.selectEqPreset(preset.id) } label: {
                                Text(l10n.eqPresetName(preset.id))
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(active ? .black : .white)
                                    .padding(.horizontal, 12)
                                    .padding(.vertical, 7)
                                    .background(Capsule().fill(active ? Color.white : Color.white.opacity(0.12)))
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }

                VStack(spacing: 12) {
                    ForEach(0..<min(6, bandLabels.count), id: \.self) { idx in
                        let val = idx < player.eqConfig.bands.count ? player.eqConfig.bands[idx] : 0
                        HStack(spacing: 12) {
                            Text("\(bandLabels[idx]) Hz")
                                .font(.caption.monospacedDigit())
                                .foregroundStyle(AppTheme.textSecondary)
                                .frame(width: 58, alignment: .leading)
                            Slider(
                                value: Binding(get: { Double(val) }, set: { player.setEqBand(index: idx, db: Float($0)) }),
                                in: -12...12,
                                step: 0.5
                            )
                            .tint(player.accent)
                            Text(String(format: "%+.1f dB", val))
                                .font(.caption2.monospacedDigit())
                                .frame(width: 54, alignment: .trailing)
                        }
                    }
                }
                .padding(14)
                .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))

                HStack {
                    Text(l10n.pitchTransposeLabel).font(.headline)
                    Spacer()
                    if player.pitchSemitones != 0 {
                        Button(l10n.resetLabel) { player.pitchSemitones = 0 }
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(player.accent)
                    }
                }

                HStack {
                    Button { player.pitchSemitones = max(-12, player.pitchSemitones - 1) } label: {
                        Image(systemName: "minus.circle.fill").font(.title2).foregroundStyle(.white)
                    }
                    .buttonStyle(.plain)
                    Spacer()
                    Text(player.pitchSemitones == 0 ? "0 st" : String(format: "%+d st", player.pitchSemitones))
                        .font(.title3.bold().monospacedDigit())
                        .foregroundStyle(player.pitchSemitones == 0 ? AppTheme.textSecondary : player.accent)
                    Spacer()
                    Button { player.pitchSemitones = min(12, player.pitchSemitones + 1) } label: {
                        Image(systemName: "plus.circle.fill").font(.title2).foregroundStyle(.white)
                    }
                    .buttonStyle(.plain)
                }
                .padding(14)
                .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
            }
            .padding(16)
        }
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catEqualizer)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct LyricsSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        Form {
            Section(l10n.lyricsLookLabel) {
                Picker(l10n.lyricsFontSizeLabel, selection: $player.lyricsFontScale) {
                    Text("S").tag(LyricsFontScale.compact)
                    Text("M").tag(LyricsFontScale.standard)
                    Text("L").tag(LyricsFontScale.large)
                }
                .pickerStyle(.segmented)
                Toggle(l10n.lyricsCenteredLabel, isOn: $player.lyricsCentered)
                    .tint(player.accent)
            }
            Section {
                Toggle(l10n.translateLyrics, isOn: $player.showLyricsTranslation)
                    .tint(player.accent)
                Toggle(l10n.romanizeLyrics, isOn: $player.showLyricsRomanization)
                    .tint(player.accent)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catLyrics)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct VideosSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                Toggle(l10n.preferVideoLabel, isOn: $player.preferVideoMode)
                    .tint(player.accent)
                Toggle(l10n.sponsorBlockLabel, isOn: $player.sponsorBlockEnabled)
                    .tint(player.accent)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catVideos)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct ContentSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var showCountrySheet = false

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                Button {
                    showCountrySheet = true
                } label: {
                    HStack {
                        Text(l10n.contentCountryLabel).foregroundStyle(.white)
                        Spacer()
                        Text(player.contentCountry.displayName)
                            .font(.caption)
                            .foregroundStyle(AppTheme.textSecondary)
                        Image(systemName: "chevron.right")
                            .font(.caption2)
                            .foregroundStyle(AppTheme.textMuted)
                    }
                }
                Toggle(l10n.hideExplicitLabel, isOn: $player.hideExplicit)
                    .tint(player.accent)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catContent)
        .navigationBarTitleDisplayMode(.inline)
        .sheet(isPresented: $showCountrySheet) {
            CountryPickerSheet()
                .environmentObject(player)
        }
    }
}

private struct ThemesSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                HStack {
                    Text(l10n.accentColorLabel)
                    Spacer()
                    HStack(spacing: 10) {
                        ForEach(AccentPreset.allCases) { preset in
                            Button { player.accentPreset = preset } label: {
                                Circle()
                                    .fill(preset.color)
                                    .frame(width: 24, height: 24)
                                    .overlay(
                                        Circle().stroke(Color.white, lineWidth: player.accentPreset == preset ? 2 : 0)
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }

                Picker(l10n.backgroundStyleLabel, selection: $player.backgroundStyle) {
                    ForEach(BackgroundStyle.allCases) { st in
                        Text(l10n.backgroundStyleName(st)).tag(st)
                    }
                }
            }

            Section {
                Toggle(l10n.miniPlayerLyricsLabel, isOn: $player.miniPlayerLyrics)
                    .tint(player.accent)
                Toggle(l10n.ambientGlowLabel, isOn: $player.ambientGlowEnabled)
                    .tint(player.accent)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catThemes)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct AccountSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var showGoogleSignIn = false
    @State private var showManualCookie = false

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                if player.isSignedIn {
                    HStack(spacing: 12) {
                        if let avatar = player.account?.avatar, !avatar.isEmpty {
                            CoverArtwork(urlString: avatar, size: 40, cornerRadius: 20, isCircle: true)
                        } else {
                            Image(systemName: "person.crop.circle.fill")
                                .font(.title2)
                                .foregroundStyle(player.accent)
                        }
                        VStack(alignment: .leading, spacing: 2) {
                            Text(player.account?.name ?? l10n.signedInAs)
                                .font(.subheadline.weight(.semibold))
                            if let handle = player.account?.handle, !handle.isEmpty {
                                Text(handle)
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.textSecondary)
                            }
                        }
                    }

                    Button(role: .destructive) { player.signOut() } label: {
                        Label(l10n.signOut, systemImage: "rectangle.portrait.and.arrow.right")
                    }
                } else {
                    Button { showGoogleSignIn = true } label: {
                        Label(l10n.signInWithGoogle, systemImage: "person.crop.circle.badge.plus")
                            .foregroundStyle(player.accent)
                            .fontWeight(.semibold)
                    }
                }

                DisclosureGroup(l10n.manualCookieLabel, isExpanded: $showManualCookie) {
                    SecureField(l10n.settingsCookiePlaceholder, text: $player.cookie)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    if !player.cookie.isEmpty {
                        Button(role: .destructive) { player.signOut() } label: {
                            Text(l10n.clearCookie)
                        }
                    }
                }
            } footer: {
                Text(l10n.settingsCookieHint)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catAccount)
        .navigationBarTitleDisplayMode(.inline)
        .sheet(isPresented: $showGoogleSignIn) {
            GoogleSignInSheet()
                .environmentObject(player)
        }
    }
}

private struct ConnectionsSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var tokenInput = ""
    @State private var verifying = false
    @State private var message: String?

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                if !player.listenBrainzUser.isEmpty {
                    HStack {
                        Text("\(l10n.connectedAsLabel) \(player.listenBrainzUser)")
                            .font(.subheadline.weight(.semibold))
                        Spacer()
                        Image(systemName: "checkmark.circle.fill")
                            .foregroundStyle(player.accent)
                    }
                    Button(role: .destructive) {
                        player.disconnectListenBrainz()
                        tokenInput = ""
                    } label: {
                        Text(l10n.disconnectLabel)
                    }
                } else {
                    SecureField(l10n.listenBrainzTokenLabel, text: $tokenInput)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    Button {
                        Task { await verify() }
                    } label: {
                        HStack {
                            Text(l10n.verifyAndSaveLabel)
                            if verifying { Spacer(); ProgressView() }
                        }
                    }
                    .disabled(tokenInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || verifying)
                }
                if let message {
                    Text(message)
                        .font(.caption)
                        .foregroundStyle(player.accent)
                }
            } header: {
                Text("ListenBrainz")
            } footer: {
                Text(l10n.listenBrainzHint)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catConnections)
        .navigationBarTitleDisplayMode(.inline)
    }

    private func verify() async {
        verifying = true
        message = nil
        defer { verifying = false }
        do {
            let user = try await player.validateListenBrainz(token: tokenInput)
            message = "\(player.l10n.connectedAsLabel) \(user)"
        } catch {
            message = error.localizedDescription
        }
    }
}

private struct GeneralSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                Picker(l10n.uiLanguageLabel, selection: $player.language) {
                    ForEach(AppLanguage.allCases) { lang in
                        Text(lang.displayName).tag(lang)
                    }
                }
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catGeneral)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct DownloadsSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var streamCacheBytes: UInt64 = 0

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                HStack {
                    Text(l10n.offlineFilesLabel)
                    Spacer()
                    Text("\(player.downloads.count) • \(ByteCountFormatter.string(fromByteCount: Int64(player.totalDownloadBytes), countStyle: .file))")
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }
                HStack {
                    Text(l10n.streamCacheLabel)
                    Spacer()
                    Text(ByteCountFormatter.string(fromByteCount: Int64(streamCacheBytes), countStyle: .file))
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }
                Button {
                    player.clearStreamCache()
                    streamCacheBytes = player.streamCacheSizeBytes()
                } label: {
                    Text(l10n.clearStreamCacheLabel)
                }
                if !player.downloads.isEmpty {
                    Button(role: .destructive) {
                        player.clearAllDownloads()
                    } label: {
                        Text(l10n.clearAllDownloadsLabel)
                    }
                }
            }

            if !player.keptCollections.isEmpty {
                Section(l10n.keptPlaylistsSection) {
                    ForEach(player.keptCollections) { col in
                        HStack {
                            Text(col.title)
                            Spacer()
                            Button(role: .destructive) {
                                player.toggleKeepCollection(browseId: col.browseId, title: col.title, currentItems: [])
                            } label: {
                                Image(systemName: "trash")
                                    .foregroundStyle(player.accent)
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catDownloads)
        .navigationBarTitleDisplayMode(.inline)
        .onAppear {
            streamCacheBytes = player.streamCacheSizeBytes()
        }
    }
}

private struct UpdatesSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.openURL) private var openURL
    @ObservedObject var updater: UpdateChecker

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                HStack {
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Cobham Music v\(updater.currentVersion) (build \(updater.currentBuild))")
                            .font(.subheadline.weight(.semibold))
                        if updater.hasUpdate, let latest = updater.latest {
                            Text("\(l10n.updateAvailableTitle): v\(latest.version) (build \(latest.buildVersion ?? "?"))")
                                .font(.caption)
                                .foregroundStyle(player.accent)
                        } else if updater.latest != nil {
                            Text(l10n.upToDate)
                                .font(.caption)
                                .foregroundStyle(AppTheme.textSecondary)
                        } else if let err = updater.errorMessage {
                            Text(err)
                                .font(.caption)
                                .foregroundStyle(player.accent)
                        }
                    }
                    Spacer()
                    if updater.checking { ProgressView() }
                }

                Button { Task { await updater.check() } } label: {
                    Label(
                        updater.checking ? l10n.checkingUpdates : l10n.checkForUpdates,
                        systemImage: "arrow.triangle.2.circlepath"
                    )
                }
                .disabled(updater.checking)

                if let sideStoreURL = UpdateChecker.sideStoreAddSourceURL {
                    Button { openURL(sideStoreURL) } label: {
                        Label(
                            updater.hasUpdate ? l10n.updateViaSideStore : l10n.addSourceToSideStore,
                            systemImage: "square.and.arrow.down.on.square"
                        )
                        .foregroundStyle(updater.hasUpdate ? player.accent : AppTheme.textPrimary)
                    }
                }

                if let dlStr = updater.latest?.downloadURL, let dlURL = URL(string: dlStr) {
                    Button { openURL(dlURL) } label: {
                        Label(l10n.downloadIpaDirectly, systemImage: "safari")
                    }
                }
            } footer: {
                Text(l10n.updatesHint)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catUpdates)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct AboutSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.openURL) private var openURL
    @ObservedObject var updater: UpdateChecker

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                HStack {
                    Text("Cobham Music")
                    Spacer()
                    Text("v\(updater.currentVersion) (build \(updater.currentBuild))")
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }
                HStack {
                    Text("Engine")
                    Spacer()
                    Text("SwiftUI + Rust FFI (cobham-core)")
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }
                if let repoURL = URL(string: "https://github.com/cobhamdev91/cobham-music") {
                    Button { openURL(repoURL) } label: {
                        Label("GitHub Repository", systemImage: "link")
                    }
                }
            }

            Section(l10n.settingsPrivacySection) {
                Text(l10n.privacySummary)
                    .font(.footnote)
                    .foregroundStyle(AppTheme.textSecondary)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catAbout)
        .navigationBarTitleDisplayMode(.inline)
    }
}
