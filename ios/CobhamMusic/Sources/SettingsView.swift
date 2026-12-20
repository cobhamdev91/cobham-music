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
        case account, spotify, connections
        case general, downloads, updates, about
        var id: String { rawValue }
    }

    var body: some View {
        let l10n = player.l10n
        NavigationView {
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
                        NavigationLink {
                            destinationView(for: .account, l10n: l10n)
                        } label: {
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
                        categoryRow(.spotify, l10n: l10n)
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
            .compatHiddenScrollBackground()
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.tabSettings)
            .searchable(text: $searchQuery, prompt: l10n.settingsSearchPrompt)
            .task {
                if updater.latest == nil {
                    await updater.check()
                }
            }
        }
        .navigationViewStyle(.stack)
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
            let badge: String? = {
                if player.spaceConfig.isActive { return l10n.spacePresetName(player.spaceConfig.spaceId) }
                if player.eqConfig.enabled { return l10n.eqPresetName(player.eqConfig.presetId) }
                if player.pitchSemitones != 0 { return String(format: "%+d st", player.pitchSemitones) }
                return nil
            }()
            return (l10n.catEqualizer, "slider.horizontal.3", badge, "equalizer eq bass boost preset pitch transpose reverb studio hall cathedral karaoke echo space")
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
        case .spotify:
            let spName = (UserDefaults.standard.string(forKey: "spotify_profile_name") ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
            return ("Spotify Sync", "arrow.triangle.2.circlepath.circle.fill", spName.isEmpty ? nil : spName, "spotify sync import playlist music transfer")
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
        return NavigationLink {
            destinationView(for: cat, l10n: l10n)
        } label: {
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
        case .spotify:
            SpotifySyncView()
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
        .compatHiddenScrollBackground()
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
        .compatHiddenScrollBackground()
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catSound)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct EqualizerSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        EqualizerAndToneContent()
            .navigationTitle(player.l10n.catEqualizer)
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
        .compatHiddenScrollBackground()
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
        .compatHiddenScrollBackground()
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
        .compatHiddenScrollBackground()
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
        let presets = player.themeCatalog?.presets ?? [ThemePresetSpec.fallbackDefault]
        let occasions = player.occasionCatalog
        let birthdayEnabledBinding = Binding<Bool>(
            get: { player.birthdayMonth > 0 && player.birthdayDay > 0 },
            set: { enabled in
                if enabled {
                    if player.birthdayMonth == 0 { player.birthdayMonth = 1 }
                    if player.birthdayDay == 0 { player.birthdayDay = 1 }
                } else {
                    player.birthdayMonth = 0
                    player.birthdayDay = 0
                }
            }
        )

        Form {
            // 1. Curated 14 Theme Presets visual carousel
            Section(l10n.themePresetsSection) {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 12) {
                        ForEach(presets) { preset in
                            let selected = player.themePresetId == preset.id
                            Button {
                                withAnimation(.easeInOut(duration: 0.25)) {
                                    player.applyThemePreset(preset)
                                }
                            } label: {
                                ThemePresetCardView(
                                    preset: preset,
                                    selected: selected,
                                    locale: l10n.locale
                                )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.vertical, 6)
                }
                .listRowInsets(EdgeInsets(top: 6, leading: 12, bottom: 6, trailing: 12))
            }

            // 2. Appearance, Dynamic Cover Accent, Swatches & Now Playing Style
            Section {
                Picker(l10n.appearanceModeLabel, selection: $player.appearanceMode) {
                    ForEach(AppearanceMode.allCases) { mode in
                        Text(l10n.appearanceModeName(mode)).tag(mode)
                    }
                }
                .pickerStyle(.segmented)

                Toggle(l10n.dynamicCoverAccentLabel, isOn: $player.dynamicCoverAccent)
                    .tint(player.accent)

                HStack {
                    Text(l10n.accentColorLabel)
                    Spacer()
                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack(spacing: 10) {
                            ForEach(AccentPreset.allCases) { preset in
                                let isChosen = !player.dynamicCoverAccent && player.accentPreset == preset
                                Button {
                                    player.dynamicCoverAccent = false
                                    player.accentPreset = preset
                                } label: {
                                    Circle()
                                        .fill(preset.color)
                                        .frame(width: 24, height: 24)
                                        .overlay(
                                            Circle().stroke(AppTheme.textPrimary, lineWidth: isChosen ? 2.2 : 0)
                                        )
                                }
                                .buttonStyle(.plain)
                            }
                        }
                        .padding(.vertical, 2)
                    }
                    .frame(maxWidth: 210)
                }

                Picker(l10n.nowPlayingStyleLabel, selection: $player.nowPlayingStyle) {
                    ForEach(NowPlayingStyleOption.allCases) { style in
                        Text(l10n.nowPlayingStyleName(style)).tag(style)
                    }
                }
            }

            // 3. Seasonal, Holiday & Birthday Atmosphere Engine
            Section {
                Picker(l10n.seasonalModeLabel, selection: $player.seasonalMode) {
                    ForEach(SeasonalModeOption.allCases) { mode in
                        Text(l10n.seasonalModeName(mode)).tag(mode)
                    }
                }
                .pickerStyle(.segmented)

                if let lunar = player.activeOccasionResult?.lunar {
                    HStack {
                        Label(l10n.lunarTodayLabel, systemImage: "moon.stars.fill")
                            .foregroundStyle(AppTheme.textPrimary)
                        Spacer()
                        Text("\(lunar.day)/\(lunar.month)\(lunar.isLeap ? "*" : "") ÂL")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(player.accent)
                    }
                }

                if player.seasonalMode != .off && !occasions.isEmpty {
                    VStack(alignment: .leading, spacing: 8) {
                        Text(l10n.seasonalPreviewLabel)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(AppTheme.textSecondary)
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: 8) {
                                ForEach(occasions) { occ in
                                    let isActive = player.activeOccasion?.id == occ.id
                                    let tint = Color(hex: occ.accentTintHex)
                                    Button {
                                        player.seasonalMode = .manual
                                        player.seasonalManualId = occ.id
                                    } label: {
                                        HStack(spacing: 5) {
                                            Text(occ.emoji)
                                            Text(occ.name.localized(for: l10n.locale))
                                                .font(.caption.weight(.semibold))
                                                .lineLimit(1)
                                        }
                                        .foregroundStyle(isActive ? .white : AppTheme.textPrimary)
                                        .padding(.horizontal, 10)
                                        .padding(.vertical, 7)
                                        .background(
                                            Capsule().fill(isActive ? tint : AppTheme.card)
                                        )
                                        .overlay(
                                            Capsule().stroke(isActive ? tint : AppTheme.subtleBorder, lineWidth: 1)
                                        )
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                            .padding(.vertical, 2)
                        }
                    }

                    Picker(l10n.seasonalIntensityLabel, selection: $player.effectIntensity) {
                        ForEach(EffectIntensityOption.allCases) { level in
                            Text(l10n.effectIntensityName(level)).tag(level)
                        }
                    }
                    .pickerStyle(.segmented)
                }

                Toggle(l10n.birthdayToggleLabel, isOn: birthdayEnabledBinding)
                    .tint(player.accent)

                if birthdayEnabledBinding.wrappedValue {
                    HStack(spacing: 12) {
                        Picker(l10n.birthdayDayLabel, selection: $player.birthdayDay) {
                            ForEach(1...31, id: \.self) { day in
                                Text("\(day)").tag(day)
                            }
                        }
                        .pickerStyle(.menu)
                        Picker(l10n.birthdayMonthLabel, selection: $player.birthdayMonth) {
                            ForEach(1...12, id: \.self) { month in
                                Text("\(month)").tag(month)
                            }
                        }
                        .pickerStyle(.menu)
                    }
                }
            } header: {
                Text(l10n.seasonalSectionTitle)
            } footer: {
                Text(l10n.birthdayPrivacyHint)
            }

            // 4. Visual Polish Toggles
            Section {
                Toggle(l10n.miniPlayerLyricsLabel, isOn: $player.miniPlayerLyrics)
                    .tint(player.accent)
                Toggle(l10n.ambientGlowLabel, isOn: $player.ambientGlowEnabled)
                    .tint(player.accent)
            }

            AppIconPickerSection()
        }
        .compatHiddenScrollBackground()
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catThemes)
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct ThemePresetCardView: View {
    let preset: ThemePresetSpec
    let selected: Bool
    let locale: ResolvedLocale

    var body: some View {
        let bg = Color(hex: preset.bgHex)
        let surface = Color(hex: preset.surfaceHex)
        let accent = Color(hex: preset.accentHex)
        let gradStart = Color(hex: preset.gradientStartHex)
        let gradEnd = Color(hex: preset.gradientEndHex)
        let textCol: Color = preset.isLight ? Color(red: 0.10, green: 0.10, blue: 0.14) : .white

        VStack(alignment: .leading, spacing: 6) {
            ZStack(alignment: .topTrailing) {
                LinearGradient(colors: [gradStart, gradEnd], startPoint: .topLeading, endPoint: .bottomTrailing)
                    .overlay(
                        VStack(spacing: 6) {
                            HStack(spacing: 6) {
                                Circle().fill(accent).frame(width: 14, height: 14)
                                RoundedRectangle(cornerRadius: 4).fill(surface).frame(height: 10)
                            }
                            RoundedRectangle(cornerRadius: 6)
                                .fill(surface.opacity(0.92))
                                .frame(height: 24)
                                .overlay(
                                    HStack(spacing: 5) {
                                        if preset.nowPlayingStyle == "vinyl" {
                                            Image(systemName: "record.circle.fill")
                                                .font(.caption2)
                                                .foregroundStyle(accent)
                                        } else if preset.lyricGlow {
                                            Image(systemName: "sparkles")
                                                .font(.caption2)
                                                .foregroundStyle(accent)
                                        } else if preset.isLight {
                                            Image(systemName: "sun.max.fill")
                                                .font(.caption2)
                                                .foregroundStyle(accent)
                                        } else {
                                            Image(systemName: "music.note")
                                                .font(.caption2)
                                                .foregroundStyle(accent)
                                        }
                                        RoundedRectangle(cornerRadius: 2)
                                            .fill(textCol.opacity(0.35))
                                            .frame(height: 4)
                                    }
                                    .padding(.horizontal, 8)
                                )
                        }
                        .padding(10)
                    )
                    .frame(height: 68)
                    .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))

                if selected {
                    Image(systemName: "checkmark.circle.fill")
                        .font(.system(size: 16))
                        .foregroundStyle(accent)
                        .background(Circle().fill(bg).padding(2))
                        .padding(6)
                }
            }

            Text(preset.name.localized(for: locale))
                .font(.caption.weight(.bold))
                .foregroundStyle(AppTheme.textPrimary)
                .lineLimit(1)

            Text(preset.blurb.localized(for: locale))
                .font(.caption2)
                .foregroundStyle(AppTheme.textSecondary)
                .lineLimit(2)
                .frame(height: 28, alignment: .topLeading)
        }
        .padding(8)
        .frame(width: 146)
        .background(AppTheme.card, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(selected ? accent : AppTheme.subtleBorder, lineWidth: selected ? 2 : 1)
        )
    }
}

private struct AccountSettingsPage: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var showGoogleSignIn = false
    @State private var signInFreshSession = false
    @State private var showManualCookie = false
    @State private var manualCookieInput = ""

    var body: some View {
        let l10n = player.l10n
        Form {
            Section {
                if player.isSignedIn {
                    HStack(spacing: 12) {
                        if let avatar = player.account?.avatar, !avatar.isEmpty {
                            CoverArtwork(urlString: avatar, size: 42, cornerRadius: 21, isCircle: true)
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
                    Button {
                        signInFreshSession = false
                        showGoogleSignIn = true
                    } label: {
                        Label(l10n.signInWithGoogle, systemImage: "person.crop.circle.badge.plus")
                            .foregroundStyle(player.accent)
                            .font(.body.weight(.semibold))
                    }
                }
            }

            if player.isSignedIn || !player.savedAccounts.isEmpty {
                Section {
                    ForEach(player.savedAccounts) { saved in
                        let isActive = player.isSignedIn && player.activeAccountId == saved.id
                        let displayName: String = {
                            if isActive, let live = player.account?.name, !live.isEmpty { return live }
                            return saved.name.isEmpty ? "YouTube Music" : saved.name
                        }()
                        let displayHandle: String = {
                            if isActive, let live = player.account?.handle, !live.isEmpty { return live }
                            return saved.handle
                        }()
                        let displayAvatar: String = {
                            if isActive, let live = player.account?.avatar, !live.isEmpty { return live }
                            return saved.avatar
                        }()
                        HStack(spacing: 12) {
                            if !displayAvatar.isEmpty {
                                CoverArtwork(urlString: displayAvatar, size: 36, cornerRadius: 18, isCircle: true)
                            } else {
                                ZStack {
                                    Circle().fill(player.accent.opacity(0.28)).frame(width: 36, height: 36)
                                    Text(String(displayName.prefix(1)).uppercased())
                                        .font(.subheadline.bold())
                                        .foregroundStyle(.white)
                                }
                            }
                            VStack(alignment: .leading, spacing: 2) {
                                Text(displayName)
                                    .font(.subheadline.weight(.semibold))
                                    .lineLimit(1)
                                if isActive {
                                    Text(l10n.activeAccountBadge)
                                        .font(.caption2.weight(.semibold))
                                        .foregroundStyle(player.accent)
                                } else if !displayHandle.isEmpty {
                                    Text(displayHandle)
                                        .font(.caption2)
                                        .foregroundStyle(AppTheme.textSecondary)
                                        .lineLimit(1)
                                }
                            }
                            Spacer()
                            if isActive {
                                Image(systemName: "checkmark.circle.fill")
                                    .foregroundStyle(player.accent)
                            } else {
                                Button {
                                    player.switchAccount(id: saved.id)
                                } label: {
                                    Text(l10n.switchAccountBtn)
                                        .font(.caption.weight(.semibold))
                                        .foregroundStyle(.white)
                                        .padding(.horizontal, 12)
                                        .padding(.vertical, 6)
                                        .background(Capsule().fill(player.accent))
                                }
                                .buttonStyle(.plain)
                            }
                            Button(role: .destructive) {
                                player.removeAccount(id: saved.id)
                            } label: {
                                Image(systemName: "trash")
                                    .font(.subheadline)
                                    .foregroundStyle(.red.opacity(0.85))
                                    .padding(.leading, 4)
                            }
                            .buttonStyle(.plain)
                            .accessibilityLabel(l10n.removeAccountLabel)
                        }
                        .padding(.vertical, 2)
                    }

                    Button {
                        signInFreshSession = true
                        showGoogleSignIn = true
                    } label: {
                        Label(l10n.addAccountLabel, systemImage: "person.crop.circle.badge.plus")
                            .foregroundStyle(player.accent)
                            .font(.body.weight(.semibold))
                    }
                } header: {
                    Text(l10n.switchAccountTitle)
                } footer: {
                    Text(l10n.switchAccountDesc)
                }
            }

            Section {
                DisclosureGroup(l10n.manualCookieLabel, isExpanded: $showManualCookie) {
                    SecureField(l10n.settingsCookiePlaceholder, text: $manualCookieInput)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    Button {
                        let trimmed = manualCookieInput.trimmingCharacters(in: .whitespacesAndNewlines)
                        guard !trimmed.isEmpty else { return }
                        player.applySignedInCookie(trimmed)
                        manualCookieInput = ""
                        showManualCookie = false
                    } label: {
                        Text(l10n.pasteCookiesBtn)
                            .fontWeight(.semibold)
                            .foregroundStyle(player.accent)
                    }
                    .disabled(manualCookieInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            } footer: {
                Text(l10n.settingsCookieHint)
            }
        }
        .compatHiddenScrollBackground()
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catAccount)
        .navigationBarTitleDisplayMode(.inline)
        .sheet(isPresented: $showGoogleSignIn) {
            GoogleSignInSheet(freshSession: signInFreshSession)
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
        .compatHiddenScrollBackground()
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
        .compatHiddenScrollBackground()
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
        .compatHiddenScrollBackground()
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
        .compatHiddenScrollBackground()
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
                VStack(spacing: 10) {
                    CobhamBrandLogo(
                        option: player.selectedAppIcon,
                        occasionId: player.activeLogoOccasionId,
                        size: 72,
                        cornerRadius: 17
                    )
                    .padding(.top, 8)
                    Text("Cobham Music")
                        .font(.title3.bold())
                        .foregroundStyle(AppTheme.textPrimary)
                    Text("v\(updater.currentVersion) (build \(updater.currentBuild))")
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 6)
            }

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
        .compatHiddenScrollBackground()
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.catAbout)
        .navigationBarTitleDisplayMode(.inline)
    }
}
