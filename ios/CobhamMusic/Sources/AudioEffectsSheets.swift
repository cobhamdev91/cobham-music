import SwiftUI

/// Studio DSP control sheet: Live Engine status, Acoustic Spaces (Studio, Hall, Cathedral,
/// Stadium, Karaoke + Reverb & Echo sliders), 10-band Equalizer with live curve preview &
/// categorized presets, Pitch Transpose (-12..+12 st), and Playback Speed.
struct EqualizerAndToneSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        let l10n = player.l10n
        NavigationView {
            EqualizerAndToneContent()
                .navigationTitle(l10n.equalizerLabel)
                .navigationBarTitleDisplayMode(.inline)
                .toolbar {
                    ToolbarItem(placement: .confirmationAction) {
                        Button(l10n.doneLabel) { dismiss() }
                    }
                }
        }
        .navigationViewStyle(.stack)
    }
}

/// Reusable Studio DSP console shared by both Now Playing's modal sheet and Settings.
struct EqualizerAndToneContent: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var selectedEqCategory: String = "all"

    private var allPresets: [EqPresetInfo] {
        player.eqPayload?.presets ?? EqConfig.fallbackPresets
    }

    private var filteredPresets: [EqPresetInfo] {
        if selectedEqCategory == "all" { return allPresets }
        return allPresets.filter { $0.category == selectedEqCategory || $0.id == "flat" }
    }

    private var spaces: [SpacePresetInfo] {
        player.eqPayload?.spaces ?? AcousticSpaceConfig.fallbackSpaces
    }

    private var bandLabels: [String] {
        let labels = player.eqPayload?.bandLabels ?? EqConfig.fallbackLabels
        return labels.count == 10 ? labels : EqConfig.fallbackLabels
    }

    private var normalizedBands: [Float] {
        EqConfig.normalizedBands(player.eqConfig.bands)
    }

    var body: some View {
        let l10n = player.l10n
        ScrollView {
            VStack(alignment: .leading, spacing: 22) {
                    dspStatusBanner(l10n: l10n)

                    // 1. Acoustic Spaces (Studio, Concert Hall, Cathedral, Stadium, Karaoke, etc.)
                    VStack(alignment: .leading, spacing: 12) {
                        HStack {
                            Label(l10n.acousticSpaceTitle, systemImage: "waveform.circle.fill")
                                .font(.headline)
                                .foregroundStyle(.white)
                            Spacer()
                            if player.spaceConfig.isActive {
                                Button(l10n.resetLabel) {
                                    player.resetSpace()
                                }
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(player.accent)
                            }
                        }

                        LazyVGrid(columns: [GridItem(.flexible(), spacing: 8), GridItem(.flexible(), spacing: 8)], spacing: 8) {
                            ForEach(spaces) { sp in
                                let active = player.spaceConfig.spaceId == sp.id
                                Button {
                                    player.selectSpace(sp.id)
                                } label: {
                                    HStack(spacing: 8) {
                                        Image(systemName: l10n.spacePresetIcon(sp.id))
                                            .font(.subheadline.weight(.semibold))
                                            .foregroundStyle(active ? .black : player.accent)
                                            .frame(width: 22)
                                        Text(l10n.spacePresetName(sp.id))
                                            .font(.caption.weight(.semibold))
                                            .foregroundStyle(active ? .black : .white)
                                            .lineLimit(1)
                                            .minimumScaleFactor(0.85)
                                        Spacer(minLength: 0)
                                    }
                                    .padding(.horizontal, 11)
                                    .padding(.vertical, 10)
                                    .background(
                                        RoundedRectangle(cornerRadius: 12, style: .continuous)
                                            .fill(active ? Color.white : AppTheme.surface)
                                    )
                                    .overlay(
                                        RoundedRectangle(cornerRadius: 12, style: .continuous)
                                            .stroke(active ? Color.white : Color.white.opacity(0.08), lineWidth: 1)
                                    )
                                }
                                .buttonStyle(.plain)
                            }
                        }

                        VStack(spacing: 12) {
                            HStack(spacing: 10) {
                                Text(l10n.reverbDepthLabel)
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(AppTheme.textSecondary)
                                    .frame(width: 112, alignment: .leading)
                                Slider(
                                    value: Binding(
                                        get: { Double(player.spaceConfig.reverbMix) },
                                        set: { player.setReverbMix(Float($0)) }
                                    ),
                                    in: 0...100,
                                    step: 2
                                )
                                .tint(player.accent)
                                Text("\(Int(player.spaceConfig.reverbMix.rounded()))%")
                                    .font(.caption2.monospacedDigit())
                                    .foregroundStyle(.white)
                                    .frame(width: 38, alignment: .trailing)
                            }

                            HStack(spacing: 10) {
                                Text(l10n.echoDelayLabel)
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(AppTheme.textSecondary)
                                    .frame(width: 112, alignment: .leading)
                                Slider(
                                    value: Binding(
                                        get: { Double(player.spaceConfig.echoMix) },
                                        set: { player.setEchoMix(Float($0)) }
                                    ),
                                    in: 0...60,
                                    step: 2
                                )
                                .tint(player.accent)
                                Text("\(Int(player.spaceConfig.echoMix.rounded()))%")
                                    .font(.caption2.monospacedDigit())
                                    .foregroundStyle(.white)
                                    .frame(width: 38, alignment: .trailing)
                            }
                        }
                        .padding(14)
                        .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }

                    // 2. 10-Band Equalizer
                    VStack(alignment: .leading, spacing: 12) {
                        HStack {
                            Toggle(isOn: Binding(
                                get: { player.eqConfig.enabled },
                                set: { enabled in
                                    var cfg = player.eqConfig
                                    cfg.enabled = enabled
                                    player.eqConfig = cfg
                                }
                            )) {
                                Text(l10n.eqSectionTitle)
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

                        // Live 10-band EQ curve visualization
                        EqResponseCurveView(
                            bands: normalizedBands,
                            enabled: player.eqConfig.enabled,
                            accent: player.accent
                        )
                        .frame(height: 82)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 8)
                        .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))

                        // Category tabs (All / Genres / Studio & Singing / Headphones)
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: 6) {
                                categoryPill("all", title: l10n.eqCategoryAll)
                                categoryPill("genre", title: l10n.eqCategoryGenre)
                                categoryPill("studio", title: l10n.eqCategoryStudio)
                                categoryPill("headphone", title: l10n.eqCategoryHeadphone)
                            }
                        }

                        // Curated EQ Presets
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: 8) {
                                ForEach(filteredPresets) { preset in
                                    let active = player.eqConfig.presetId == preset.id && (preset.id == "flat" ? !player.eqConfig.enabled : player.eqConfig.enabled)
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

                        Toggle(isOn: Binding(
                            get: { player.eqConfig.preventClipping },
                            set: { on in
                                var cfg = player.eqConfig
                                cfg.preventClipping = on
                                player.eqConfig = cfg
                            }
                        )) {
                            Text(l10n.preventClippingLabel)
                                .font(.caption.weight(.medium))
                                .foregroundStyle(AppTheme.textSecondary)
                        }
                        .tint(player.accent)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 10)
                        .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))

                        // 10-band sliders
                        VStack(spacing: 10) {
                            ForEach(0..<10, id: \.self) { idx in
                                let val = normalizedBands[idx]
                                HStack(spacing: 10) {
                                    Text("\(bandLabels[idx]) Hz")
                                        .font(.caption.monospacedDigit())
                                        .foregroundStyle(AppTheme.textSecondary)
                                        .frame(width: 54, alignment: .leading)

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
                                        .frame(width: 52, alignment: .trailing)
                                }
                            }
                        }
                        .padding(14)
                        .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                    }

                    // 3. Pitch & Speed section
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
        }

    private func categoryPill(_ id: String, title: String) -> some View {
        let active = selectedEqCategory == id
        return Button {
            selectedEqCategory = id
        } label: {
            Text(title)
                .font(.caption2.weight(.semibold))
                .foregroundStyle(active ? player.accent : AppTheme.textSecondary)
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(
                    Capsule().fill(active ? player.accent.opacity(0.18) : Color.white.opacity(0.06))
                )
        }
        .buttonStyle(.plain)
    }

    private func dspStatusBanner(l10n: L10n) -> some View {
        let (text, icon, tint): (String, String, Color) = {
            switch player.dspEngineMode {
            case .streaming:
                return (l10n.dspStatusStreaming, "bolt.horizontal.circle.fill", .green)
            case .offline:
                return (l10n.dspStatusOffline, "checkmark.seal.fill", .green)
            case .videoBypass:
                return (l10n.dspStatusVideoBypass, "video.fill", .orange)
            case .inactive:
                return (l10n.dspStatusInactive, "waveform", AppTheme.textSecondary)
            }
        }()
        return HStack(spacing: 8) {
            Image(systemName: icon)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(tint)
            Text(text)
                .font(.caption.weight(.semibold))
                .foregroundStyle(.white.opacity(0.9))
            Spacer()
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 9)
        .background(tint.opacity(0.14), in: RoundedRectangle(cornerRadius: 12, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .stroke(tint.opacity(0.32), lineWidth: 1)
        )
    }
}

private struct EqResponseCurveView: View {
    let bands: [Float]
    let enabled: Bool
    let accent: Color

    var body: some View {
        Canvas { ctx, size in
            let w = size.width
            let h = size.height
            let midY = h * 0.5

            // Center 0 dB guide line
            var zeroLine = Path()
            zeroLine.move(to: CGPoint(x: 0, y: midY))
            zeroLine.addLine(to: CGPoint(x: w, y: midY))
            ctx.stroke(zeroLine, with: .color(.white.opacity(0.14)), style: StrokeStyle(lineWidth: 1, dash: [4, 4]))

            guard bands.count >= 2 else { return }
            let pts: [CGPoint] = bands.enumerated().map { idx, db in
                let x = w * CGFloat(idx) / CGFloat(bands.count - 1)
                let clamped = enabled ? min(max(db, -12), 12) : 0
                let y = midY - CGFloat(clamped / 12.0) * (h * 0.42)
                return CGPoint(x: x, y: y)
            }

            var curve = Path()
            curve.move(to: pts[0])
            for i in 1..<pts.count {
                let prev = pts[i - 1]
                let cur = pts[i]
                let midX = (prev.x + cur.x) * 0.5
                curve.addCurve(
                    to: cur,
                    control1: CGPoint(x: midX, y: prev.y),
                    control2: CGPoint(x: midX, y: cur.y)
                )
            }

            var fill = curve
            fill.addLine(to: CGPoint(x: w, y: midY))
            fill.addLine(to: CGPoint(x: 0, y: midY))
            fill.closeSubpath()

            let strokeColor = enabled ? accent : Color.white.opacity(0.35)
            ctx.fill(fill, with: .color(strokeColor.opacity(enabled ? 0.22 : 0.08)))
            ctx.stroke(curve, with: .color(strokeColor), style: StrokeStyle(lineWidth: 2.2, lineCap: .round, lineJoin: .round))

            for pt in pts {
                let dot = CGRect(x: pt.x - 3, y: pt.y - 3, width: 6, height: 6)
                ctx.fill(Path(ellipseIn: dot), with: .color(enabled ? .white : .white.opacity(0.4)))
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
        NavigationView {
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
            .compatHiddenScrollBackground()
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
        .navigationViewStyle(.stack)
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
        NavigationView {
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
            .compatHiddenScrollBackground()
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.lyricsLookLabel)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button(l10n.doneLabel) { dismiss() }
                }
            }
        }
        .navigationViewStyle(.stack)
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
                                    NavigationLink {
                                        MoodCategoryView(tile: tile)
                                    } label: {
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
                                            NavigationLink {
                                                BrowsePageView(seed: item)
                                            } label: {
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
        NavigationView {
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
            .compatHiddenScrollBackground()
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
        .navigationViewStyle(.stack)
    }
}
