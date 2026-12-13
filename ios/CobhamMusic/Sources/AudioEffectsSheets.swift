import SwiftUI

/// Equalizer (6 bands + presets), Pitch Transpose (-12..+12 semitones), and Speed control sheet.
struct EqualizerAndToneSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    private var presets: [EqPresetInfo] {
        player.eqPayload?.presets ?? EqConfig.fallbackPresets
    }

    private var bandLabels: [String] {
        player.eqPayload?.bandLabels ?? EqConfig.fallbackLabels
    }

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 20) {
                    // Equalizer section
                    VStack(alignment: .leading, spacing: 14) {
                        HStack {
                            Toggle(isOn: Binding(
                                get: { player.eqConfig.enabled },
                                set: { enabled in
                                    var cfg = player.eqConfig
                                    cfg.enabled = enabled
                                    player.eqConfig = cfg
                                }
                            )) {
                                Text(l10n.equalizerLabel)
                                    .font(.headline)
                            }
                            .tint(player.accent)

                            Button(l10n.resetLabel) {
                                player.resetEq()
                            }
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(player.accent)
                            .padding(.leading, 8)
                        }

                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: 8) {
                                ForEach(presets) { preset in
                                    let active = player.eqConfig.presetId == preset.id
                                    Button {
                                        player.selectEqPreset(preset.id)
                                    } label: {
                                        Text(l10n.eqPresetName(preset.id))
                                            .font(.caption.weight(.semibold))
                                            .foregroundStyle(active ? .black : .white)
                                            .padding(.horizontal, 12)
                                            .padding(.vertical, 7)
                                            .background(
                                                Capsule().fill(active ? Color.white : Color.white.opacity(0.12))
                                            )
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
                                        value: Binding(
                                            get: { Double(val) },
                                            set: { player.setEqBand(index: idx, db: Float($0)) }
                                        ),
                                        in: -12...12,
                                        step: 0.5
                                    )
                                    .tint(player.accent)

                                    Text(String(format: "%+.1f dB", val))
                                        .font(.caption2.monospacedDigit())
                                        .foregroundStyle(AppTheme.textPrimary)
                                        .frame(width: 54, alignment: .trailing)
                                }
                            }
                        }
                        .padding(14)
                        .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }

                    // Pitch & Speed section
                    VStack(alignment: .leading, spacing: 14) {
                        HStack {
                            Text(l10n.pitchTransposeLabel)
                                .font(.headline)
                            Spacer()
                            if player.pitchSemitones != 0 {
                                Button(l10n.resetLabel) {
                                    player.pitchSemitones = 0
                                }
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(player.accent)
                            }
                        }

                        HStack {
                            Button {
                                player.pitchSemitones = max(-12, player.pitchSemitones - 1)
                            } label: {
                                Image(systemName: "minus.circle.fill")
                                    .font(.title2)
                                    .foregroundStyle(.white)
                            }
                            .buttonStyle(.plain)

                            Spacer()
                            Text(player.pitchSemitones == 0 ? "0 st" : String(format: "%+d st", player.pitchSemitones))
                                .font(.title3.bold().monospacedDigit())
                                .foregroundStyle(player.pitchSemitones == 0 ? AppTheme.textSecondary : player.accent)
                            Spacer()

                            Button {
                                player.pitchSemitones = min(12, player.pitchSemitones + 1)
                            } label: {
                                Image(systemName: "plus.circle.fill")
                                    .font(.title2)
                                    .foregroundStyle(.white)
                            }
                            .buttonStyle(.plain)
                        }
                        .padding(14)
                        .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))

                        Text(l10n.playbackSpeedTitle)
                            .font(.headline)

                        HStack(spacing: 8) {
                            ForEach([Float(0.75), 1.0, 1.25, 1.5, 2.0], id: \.self) { sp in
                                let active = abs(player.playbackSpeed - sp) < 0.01
                                Button {
                                    player.playbackSpeed = sp
                                } label: {
                                    Text(sp == 1.0 ? "1×" : String(format: "%.2g×", sp))
                                        .font(.caption.weight(.semibold).monospacedDigit())
                                        .foregroundStyle(active ? .black : .white)
                                        .frame(maxWidth: .infinity)
                                        .padding(.vertical, 9)
                                        .background(
                                            RoundedRectangle(cornerRadius: 10, style: .continuous)
                                                .fill(active ? Color.white : Color.white.opacity(0.12))
                                        )
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                }
                .padding(16)
            }
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.equalizerLabel)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button(l10n.doneLabel) { dismiss() }
                }
            }
        }
    }
}

/// Playlist picker & quick playlist creator for adding/removing a song from YouTube Music playlists.
struct AddToPlaylistSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss
    let item: MusicItem

    @State private var playlists: [MusicItem] = []
    @State private var holding: Set<String> = []
    @State private var newTitle = ""
    @State private var loading = true
    @State private var busyId: String?
    @State private var error: String?

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            List {
                if player.isSignedIn {
                    Section {
                        HStack(spacing: 10) {
                            TextField(l10n.playlistTitleLabel, text: $newTitle)
                            Button {
                                Task { await createAndAdd() }
                            } label: {
                                Text(l10n.newPlaylistLabel)
                                    .font(.caption.weight(.semibold))
                            }
                            .disabled(newTitle.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || busyId != nil)
                        }
                    }
                    .listRowBackground(AppTheme.surface)
                }

                if loading {
                    ProgressView()
                        .frame(maxWidth: .infinity)
                        .listRowBackground(Color.clear)
                } else if let error {
                    Text(error)
                        .font(.caption)
                        .foregroundStyle(player.accent)
                        .listRowBackground(Color.clear)
                } else if playlists.isEmpty {
                    Text(l10n.noResults)
                        .font(.subheadline)
                        .foregroundStyle(AppTheme.textSecondary)
                        .listRowBackground(Color.clear)
                } else {
                    Section {
                        ForEach(playlists) { pl in
                            let bare = pl.browseId.hasPrefix("VL") ? String(pl.browseId.dropFirst(2)) : pl.browseId
                            let checked = holding.contains(bare)
                            Button {
                                Task { await togglePlaylist(browseId: pl.browseId, bareId: bare, currentlyIn: checked) }
                            } label: {
                                HStack(spacing: 12) {
                                    CoverArtwork(urlString: pl.thumbnail, size: 40, cornerRadius: 6)
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(pl.title)
                                            .font(.subheadline.weight(.semibold))
                                            .foregroundStyle(AppTheme.textPrimary)
                                        if !pl.subtitle.isEmpty {
                                            Text(pl.subtitle)
                                                .font(.caption)
                                                .foregroundStyle(AppTheme.textSecondary)
                                        }
                                    }
                                    Spacer()
                                    if busyId == bare {
                                        ProgressView()
                                    } else {
                                        Image(systemName: checked ? "checkmark.circle.fill" : "circle")
                                            .foregroundStyle(checked ? player.accent : AppTheme.textMuted)
                                    }
                                }
                            }
                            .buttonStyle(.plain)
                            .listRowBackground(AppTheme.surface)
                        }
                    }
                }
            }
            .scrollContentBackground(.hidden)
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.addToPlaylistLabel)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(l10n.closeLabel) { dismiss() }
                }
            }
            .task { await loadPlaylists() }
        }
    }

    private func loadPlaylists() async {
        guard player.isSignedIn else {
            error = player.l10n.likeRequiresSignIn
            loading = false
            return
        }
        loading = true
        error = nil
        do {
            async let pls = CoreBridge.libraryPlaylists(cookie: player.cookie, lang: player.language.hlCode)
            async let held = try? CoreBridge.playlistsWithVideo(videoId: item.videoId, cookie: player.cookie, lang: player.language.hlCode)
            playlists = try await pls
            holding = Set(await held ?? [])
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }

    private func createAndAdd() async {
        let title = newTitle.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !title.isEmpty else { return }
        busyId = "new"
        defer { busyId = nil }
        do {
            let newId = try await CoreBridge.createPlaylist(
                title: title,
                seedVideoId: item.videoId,
                cookie: player.cookie,
                lang: player.language.hlCode
            )
            newTitle = ""
            await loadPlaylists()
            let bareNew = newId.hasPrefix("VL") ? String(newId.dropFirst(2)) : newId
            if !bareNew.isEmpty && !playlists.contains(where: {
                let b = $0.browseId.hasPrefix("VL") ? String($0.browseId.dropFirst(2)) : $0.browseId
                return b == bareNew
            }) {
                let browse = newId.hasPrefix("VL") ? newId : "VL" + newId
                playlists.insert(MusicItem(
                    kind: "Playlist",
                    title: title,
                    artists: "",
                    artistId: "",
                    album: "",
                    duration: "",
                    subtitle: "",
                    thumbnail: item.thumbnail,
                    videoId: "",
                    browseId: browse
                ), at: 0)
                holding.insert(bareNew)
            }
            player.notifyLibraryChanged()
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func togglePlaylist(browseId: String, bareId: String, currentlyIn: Bool) async {
        busyId = bareId
        defer { busyId = nil }
        do {
            if currentlyIn {
                _ = try await CoreBridge.removeFromPlaylist(
                    playlistId: browseId,
                    videoId: item.videoId,
                    setVideoId: item.setVideoId,
                    cookie: player.cookie,
                    lang: player.language.hlCode
                )
                holding.remove(bareId)
                player.notifyLibraryChanged()
            } else {
                _ = try await CoreBridge.addToPlaylist(
                    playlistId: browseId,
                    videoId: item.videoId,
                    cookie: player.cookie,
                    lang: player.language.hlCode
                )
                holding.insert(bareId)
                player.notifyLibraryChanged()
            }
        } catch {
            self.error = error.localizedDescription
        }
    }
}

/// Lyrics customization popup (font scale, alignment, translation & romanization toggles).
struct LyricsLookSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            Form {
                Section(l10n.lyricsFontSizeLabel) {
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
            .navigationTitle(l10n.lyricsLookLabel)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button(l10n.doneLabel) { dismiss() }
                }
            }
        }
    }
}

/// Moods & Genres discovery grid backed by `cobham_moods`.
struct MoodsBrowserView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var groups: [MoodGroup] = []
    @State private var loading = true
    @State private var error: String?

    var body: some View {
        let l10n = player.l10n
        ScrollView {
            if loading {
                ProgressView().padding(.top, 60)
            } else if let error {
                VStack(spacing: 12) {
                    Text(error).font(.footnote).foregroundStyle(player.accent)
                    Button(l10n.retry) { Task { await load() } }.buttonStyle(.bordered)
                }
                .padding()
            } else {
                LazyVStack(alignment: .leading, spacing: 20) {
                    ForEach(groups) { grp in
                        VStack(alignment: .leading, spacing: 10) {
                            Text(grp.title)
                                .font(.title3.bold())
                            LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 10) {
                                ForEach(grp.moods) { tile in
                                    NavigationLink(value: tile) {
                                        HStack(spacing: 8) {
                                            RoundedRectangle(cornerRadius: 2)
                                                .fill(stripeColor(tile.color))
                                                .frame(width: 5, height: 32)
                                            Text(tile.title)
                                                .font(.subheadline.weight(.semibold))
                                                .foregroundStyle(.white)
                                                .lineLimit(2)
                                                .multilineTextAlignment(.leading)
                                            Spacer()
                                        }
                                        .padding(.horizontal, 10)
                                        .padding(.vertical, 10)
                                        .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                        }
                    }
                }
                .padding(16)
            }
        }
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.moodsGenresTitle)
        .navigationBarTitleDisplayMode(.inline)
        .navigationDestination(for: MoodTile.self) { tile in
            MoodCategoryView(tile: tile)
        }
        .task { await load() }
    }

    private func stripeColor(_ argb: UInt32) -> Color {
        guard argb != 0 else { return player.accent }
        let r = Double((argb >> 16) & 0xFF) / 255.0
        let g = Double((argb >> 8) & 0xFF) / 255.0
        let b = Double(argb & 0xFF) / 255.0
        return Color(red: r, green: g, blue: b)
    }

    private func load() async {
        loading = true
        error = nil
        do {
            groups = try await CoreBridge.moods(cookie: player.cookie, lang: player.language.hlCode, gl: player.glCode)
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }
}

struct MoodCategoryView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let tile: MoodTile
    @State private var feed: MusicFeed?
    @State private var loading = true
    @State private var error: String?

    var body: some View {
        ScrollView {
            if loading {
                ProgressView().padding(.top, 60)
            } else if let error {
                VStack(spacing: 12) {
                    Text(error).font(.footnote).foregroundStyle(player.accent)
                    Button(player.l10n.retry) { Task { await load() } }.buttonStyle(.bordered)
                }
                .padding()
            } else if let feed {
                LazyVStack(alignment: .leading, spacing: 20) {
                    ForEach(Array(feed.shelves.enumerated()), id: \.offset) { _, shelf in
                        VStack(alignment: .leading, spacing: 10) {
                            Text(shelf.title)
                                .font(.headline.bold())
                                .padding(.horizontal, 16)
                            if shelf.style == "Songs" {
                                ForEach(Array(shelf.items.enumerated()), id: \.offset) { idx, item in
                                    MobileTrackRow(
                                        item: item,
                                        isCurrent: player.current?.videoId == item.videoId,
                                        isDownloaded: player.isDownloaded(item.videoId),
                                        onTap: { player.playList(shelf.items, startAt: idx, context: tile.title) }
                                    )
                                    .padding(.horizontal, 12)
                                }
                            } else {
                                ScrollView(.horizontal, showsIndicators: false) {
                                    HStack(spacing: 14) {
                                        ForEach(shelf.items) { item in
                                            NavigationLink(value: item) {
                                                VStack(alignment: .leading, spacing: 6) {
                                                    CoverArtwork(urlString: item.thumbnail, size: 136, cornerRadius: 10)
                                                    Text(item.title)
                                                        .font(.caption.weight(.semibold))
                                                        .foregroundStyle(.white)
                                                        .lineLimit(1)
                                                }
                                                .frame(width: 136)
                                            }
                                            .buttonStyle(.plain)
                                        }
                                    }
                                    .padding(.horizontal, 16)
                                }
                            }
                        }
                    }
                }
                .padding(.vertical, 12)
            }
        }
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(tile.title)
        .navigationBarTitleDisplayMode(.inline)
        .task { await load() }
    }

    private func load() async {
        loading = true
        error = nil
        do {
            feed = try await CoreBridge.moodCategory(
                params: tile.params,
                cookie: player.cookie,
                lang: player.language.hlCode,
                gl: player.glCode
            )
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }
}

/// Searchable Country selector sheet matching Desktop's searchable long dropdown UX.
struct CountryPickerSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss
    @State private var filterText = ""

    private var filtered: [ContentCountry] {
        let q = filterText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if q.isEmpty { return ContentCountry.allCases }
        return ContentCountry.allCases.filter {
            $0.displayName.lowercased().contains(q) || $0.rawValue.lowercased().contains(q)
        }
    }

    var body: some View {
        NavigationStack {
            List(filtered) { c in
                Button {
                    player.contentCountry = c
                    dismiss()
                } label: {
                    HStack {
                        Text(c.displayName)
                            .foregroundStyle(.white)
                        Spacer()
                        if player.contentCountry == c {
                            Image(systemName: "checkmark")
                                .foregroundStyle(player.accent)
                        }
                    }
                }
                .listRowBackground(AppTheme.surface)
            }
            .scrollContentBackground(.hidden)
            .background(AppTheme.obsidian.ignoresSafeArea())
            .searchable(text: $filterText, placement: .navigationBarDrawer(displayMode: .always))
            .navigationTitle(player.l10n.contentCountryLabel)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(player.l10n.closeLabel) { dismiss() }
                }
            }
        }
    }
}
