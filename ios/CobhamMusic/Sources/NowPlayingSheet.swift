import AVKit
import SwiftUI

/// Responsive full-screen Now Playing sheet with Audio/Video MV PiP mode, SponsorBlock toast,
/// EQ/Transpose sheet, Add-to-Playlist, synced Lyrics with appearance customization, Queue, and Artist/Related.
struct NowPlayingSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    enum StageTab: Hashable { case cover, lyrics, upNext, artist }
    @State private var tab: StageTab = .cover
    @State private var dragPosition: Double?
    @State private var showEQ = false
    @State private var showAddToPlaylist = false
    @State private var showLyricsLook = false

    var body: some View {
        let l10n = player.l10n
        GeometryReader { geo in
            let isLandscape = geo.size.width > geo.size.height
            ZStack {
                AmbientBackdrop(palette: player.ambientPalette, immersive: true, showGlow: player.ambientGlowEnabled)

                if let item = player.current {
                    if isLandscape {
                        landscapeLayout(item: item, size: geo.size, l10n: l10n)
                    } else {
                        portraitLayout(item: item, size: geo.size, l10n: l10n)
                    }
                }
            }
        }
        .sheet(isPresented: $showEQ) {
            EqualizerAndToneSheet()
                .environmentObject(player)
        }
        .sheet(isPresented: $showLyricsLook) {
            LyricsLookSheet()
                .environmentObject(player)
        }
        .sheet(isPresented: $showAddToPlaylist) {
            if let cur = player.current {
                AddToPlaylistSheet(item: cur)
                    .environmentObject(player)
            }
        }
    }

    // MARK: - Portrait Layout

    private func portraitLayout(item: MusicItem, size: CGSize, l10n: L10n) -> some View {
        let compactHeight = size.height < 700
        let artSize = min(size.width - 56, size.height * (compactHeight ? 0.28 : 0.34), 310)

        return VStack(spacing: compactHeight ? 8 : 12) {
            topChrome(item: item, l10n: l10n)
            tabPicker(l10n: l10n)

            Group {
                switch tab {
                case .cover:
                    VStack(spacing: compactHeight ? 10 : 14) {
                        if player.canPlayVideo {
                            audioVideoToggle(l10n: l10n)
                        }
                        Spacer(minLength: 2)
                        if player.videoMode, player.canPlayVideo {
                            InlineVideoPlayer(player: player.avPlayer)
                                .frame(width: min(size.width - 36, 360), height: min((size.width - 36) * 9 / 16, artSize))
                                .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
                                .shadow(color: .black.opacity(0.5), radius: 22, y: 12)
                        } else {
                            CoverArtwork(urlString: item.thumbnail, size: artSize, cornerRadius: 16)
                                .shadow(color: .black.opacity(0.5), radius: 22, y: 12)
                        }

                        if let toast = player.sponsorToast {
                            Text(toast)
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(.white)
                                .padding(.horizontal, 10)
                                .padding(.vertical, 5)
                                .background(player.accent.opacity(0.85), in: Capsule())
                        }

                        let offsetMs = player.lyricOffset(for: item.videoId)
                        if !player.videoMode,
                           let lyrics = player.details?.lyrics,
                           lyrics.isSynced,
                           let idx = lyrics.activeIndex(at: player.position, offsetMs: offsetMs),
                           !lyrics.lines[idx].text.isEmpty {
                            Button { tab = .lyrics } label: {
                                Text(lyrics.lines[idx].text)
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(.white.opacity(0.92))
                                    .lineLimit(2)
                                    .multilineTextAlignment(.center)
                                    .padding(.horizontal, 14)
                                    .padding(.vertical, 8)
                                    .background(Color.white.opacity(0.10), in: RoundedRectangle(cornerRadius: 12))
                            }
                            .buttonStyle(.plain)
                            .padding(.horizontal, 20)
                        }
                        Spacer(minLength: 2)
                    }
                case .lyrics:
                    lyricsStage(item: item, l10n: l10n)
                case .upNext:
                    queueStage(l10n: l10n)
                case .artist:
                    artistAndRelatedStage(l10n: l10n)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)

            trackHeader(item: item)
            if let err = player.errorMessage {
                HStack(spacing: 8) {
                    Text(err)
                        .font(.caption)
                        .foregroundStyle(player.accent)
                        .lineLimit(2)
                        .multilineTextAlignment(.center)
                    Button(l10n.retry) { player.retryCurrent() }
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.white)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 4)
                        .background(player.accent, in: Capsule())
                }
                .padding(.horizontal, 24)
            }
            scrubberBlock
            transportBlock(compact: compactHeight)
            utilityStrip(l10n: l10n)
                .padding(.bottom, compactHeight ? 8 : 14)
        }
    }

    // MARK: - Landscape Layout

    private func landscapeLayout(item: MusicItem, size: CGSize, l10n: L10n) -> some View {
        let artSize = min(size.height * 0.26, size.width * 0.20, 150)
        return VStack(spacing: 6) {
            topChrome(item: item, l10n: l10n)
            HStack(spacing: 18) {
                VStack(spacing: 6) {
                    if player.canPlayVideo {
                        audioVideoToggle(l10n: l10n)
                    }
                    if player.videoMode, player.canPlayVideo {
                        InlineVideoPlayer(player: player.avPlayer)
                            .frame(width: min(size.width * 0.36, 260), height: artSize)
                            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                    } else {
                        CoverArtwork(urlString: item.thumbnail, size: artSize, cornerRadius: 12)
                            .shadow(color: .black.opacity(0.45), radius: 12, y: 6)
                    }
                    trackHeader(item: item)
                    scrubberBlock
                    transportBlock(compact: true)
                }
                .frame(width: size.width * 0.45)

                VStack(spacing: 10) {
                    Picker("", selection: $tab) {
                        Text(l10n.tabLyrics).tag(StageTab.lyrics)
                        Text(l10n.tabUpNext).tag(StageTab.upNext)
                        Text(l10n.tabArtist).tag(StageTab.artist)
                    }
                    .pickerStyle(.segmented)
                    .padding(.horizontal, 16)
                    .onAppear {
                        if tab == .cover { tab = .lyrics }
                    }

                    if tab == .upNext {
                        queueStage(l10n: l10n)
                    } else if tab == .artist {
                        artistAndRelatedStage(l10n: l10n)
                    } else {
                        lyricsStage(item: item, l10n: l10n)
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 12)
        }
    }

    private func audioVideoToggle(l10n: L10n) -> some View {
        HStack(spacing: 4) {
            Button {
                player.setVideoMode(false)
            } label: {
                Text(l10n.audioModeLabel)
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(!player.videoMode ? .black : .white)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 5)
                    .background(Capsule().fill(!player.videoMode ? Color.white : Color.clear))
            }
            .buttonStyle(.plain)

            Button {
                player.setVideoMode(true)
            } label: {
                Text(l10n.videoModeLabel)
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(player.videoMode ? .black : .white)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 5)
                    .background(Capsule().fill(player.videoMode ? Color.white : Color.clear))
            }
            .buttonStyle(.plain)
        }
        .padding(3)
        .background(Capsule().fill(Color.white.opacity(0.12)))
    }

    // MARK: - Subcomponents

    private func topChrome(item: MusicItem, l10n: L10n) -> some View {
        HStack(spacing: 8) {
            Button { dismiss() } label: {
                Image(systemName: "chevron.down")
                    .font(.body.weight(.semibold))
                    .foregroundStyle(.white)
                    .frame(width: 36, height: 36)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .fixedSize(horizontal: true, vertical: false)

            VStack(spacing: 1) {
                Text(player.contextTitle.isEmpty ? l10n.tabCover : "\(l10n.playingFrom) \(player.contextTitle)")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.white.opacity(0.76))
                    .lineLimit(1)
                    .truncationMode(.tail)
            }
            .frame(maxWidth: .infinity)
            .layoutPriority(1)

            if player.isSignedIn {
                Button { showAddToPlaylist = true } label: {
                    Image(systemName: "text.badge.plus")
                        .font(.body.weight(.semibold))
                        .foregroundStyle(.white)
                        .frame(width: 34, height: 36)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .fixedSize(horizontal: true, vertical: false)
            }

            Button { player.toggleDownload(for: item) } label: {
                Group {
                    if player.downloadingIDs.contains(item.videoId) {
                        ProgressView().tint(.white)
                    } else {
                        Image(systemName: player.isDownloaded(item.videoId) ? "checkmark.circle.fill" : "arrow.down.circle")
                            .font(.title3)
                            .foregroundStyle(player.isDownloaded(item.videoId) ? player.accent : .white)
                    }
                }
                .frame(width: 36, height: 36)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .fixedSize(horizontal: true, vertical: false)
        }
        .padding(.horizontal, 16)
        .padding(.top, 10)
    }

    private func tabPicker(l10n: L10n) -> some View {
        Picker("", selection: $tab) {
            Text(l10n.tabCover).tag(StageTab.cover)
            Text(l10n.tabLyrics).tag(StageTab.lyrics)
            Text(l10n.tabUpNext).tag(StageTab.upNext)
            Text(l10n.tabArtist).tag(StageTab.artist)
        }
        .pickerStyle(.segmented)
        .padding(.horizontal, 24)
    }

    private func trackHeader(item: MusicItem) -> some View {
        let liked = player.isLiked(item.videoId)
        return HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 3) {
                Text(item.title)
                    .font(.title3.bold())
                    .foregroundStyle(.white)
                    .lineLimit(1)
                    .truncationMode(.tail)
                Button {
                    if !item.artistId.isEmpty {
                        tab = .artist
                    }
                } label: {
                    Text(item.artists)
                        .font(.subheadline)
                        .foregroundStyle(.white.opacity(0.72))
                        .lineLimit(1)
                        .truncationMode(.tail)
                }
                .buttonStyle(.plain)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .layoutPriority(1)

            Button { player.toggleLikeCurrent() } label: {
                Image(systemName: liked ? "heart.fill" : "heart")
                    .font(.title3)
                    .foregroundStyle(liked ? player.accent : .white.opacity(0.85))
                    .frame(width: 36, height: 36)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .fixedSize(horizontal: true, vertical: false)
        }
        .padding(.horizontal, 24)
    }

    private var scrubberBlock: some View {
        let shownPos = dragPosition ?? player.position
        let maxDur = max(player.duration, 1)
        return VStack(spacing: 4) {
            Slider(
                value: Binding(
                    get: { min(shownPos, maxDur) },
                    set: { dragPosition = $0 }
                ),
                in: 0...maxDur,
                onEditingChanged: { editing in
                    if !editing, let target = dragPosition {
                        player.seek(to: target)
                        dragPosition = nil
                    }
                }
            )
            .tint(.white)

            HStack {
                Text(AppTheme.formatDuration(shownPos))
                Spacer()
                Text(AppTheme.formatDuration(player.duration))
            }
            .font(.caption2.monospacedDigit())
            .foregroundStyle(.white.opacity(0.62))
        }
        .padding(.horizontal, 24)
    }

    private func transportBlock(compact: Bool) -> some View {
        HStack {
            Button { player.toggleShuffle() } label: {
                VStack(spacing: 3) {
                    Image(systemName: "shuffle")
                        .font(.body.weight(.semibold))
                        .foregroundStyle(player.shuffle ? player.accent : .white.opacity(0.65))
                    Circle()
                        .fill(player.shuffle ? player.accent : .clear)
                        .frame(width: 4, height: 4)
                }
                .frame(width: 40, height: 40)
            }
            .buttonStyle(.plain)

            Spacer()

            Button { player.previous() } label: {
                Image(systemName: "backward.fill")
                    .font(.title2)
                    .foregroundStyle(.white)
                    .frame(width: 44, height: 44)
            }
            .buttonStyle(.plain)

            Spacer()

            Button { player.togglePlayPause() } label: {
                ZStack {
                    Circle().fill(.white).frame(width: compact ? 52 : 62, height: compact ? 52 : 62)
                    if player.isLoading {
                        ProgressView().tint(.black)
                    } else {
                        Image(systemName: player.isPlaying ? "pause.fill" : "play.fill")
                            .font(.system(size: compact ? 21 : 25, weight: .bold))
                            .foregroundStyle(.black)
                            .offset(x: player.isPlaying ? 0 : 2)
                    }
                }
            }
            .buttonStyle(.plain)

            Spacer()

            Button { player.next(automatic: false) } label: {
                Image(systemName: "forward.fill")
                    .font(.title2)
                    .foregroundStyle(.white)
                    .frame(width: 44, height: 44)
            }
            .buttonStyle(.plain)

            Spacer()

            Button { player.cycleRepeat() } label: {
                VStack(spacing: 3) {
                    Image(systemName: player.repeatMode.systemImage)
                        .font(.body.weight(.semibold))
                        .foregroundStyle(player.repeatMode == .off ? .white.opacity(0.65) : player.accent)
                    Circle()
                        .fill(player.repeatMode == .off ? .clear : player.accent)
                        .frame(width: 4, height: 4)
                }
                .frame(width: 40, height: 40)
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 24)
    }

    private func utilityStrip(l10n: L10n) -> some View {
        let dspActive = player.eqConfig.enabled || player.pitchSemitones != 0
        return HStack(spacing: 12) {
            AirPlayRouteButton()
                .frame(width: 32, height: 32)

            Button { showEQ = true } label: {
                HStack(spacing: 4) {
                    Image(systemName: "slider.horizontal.3")
                    if player.pitchSemitones != 0 {
                        Text(String(format: "%+d", player.pitchSemitones))
                    } else if player.eqConfig.enabled {
                        Text("EQ")
                    }
                }
                .font(.caption.weight(.semibold).monospacedDigit())
                .foregroundStyle(dspActive ? player.accent : .white.opacity(0.75))
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .background(Color.white.opacity(0.10), in: Capsule())
            }
            .buttonStyle(.plain)

            Spacer()

            Menu {
                Button(l10n.sleepOff) { player.setSleepTimer(.off) }
                ForEach([15, 30, 45, 60], id: \.self) { mins in
                    Button(l10n.sleepMinutesLabel(mins)) { player.setSleepTimer(.minutes(mins)) }
                }
                Button(l10n.sleepEndOfTrack) { player.setSleepTimer(.endOfTrack) }
            } label: {
                HStack(spacing: 5) {
                    Image(systemName: "moon.zzz.fill")
                    if let mins = player.sleepRemainingMinutes {
                        Text("\(mins)m")
                    } else if player.sleepEndOfTrack {
                        Text("1♪")
                    }
                }
                .font(.caption.weight(.semibold))
                .foregroundStyle(player.isSleepActive ? player.accent : .white.opacity(0.75))
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .background(Color.white.opacity(0.10), in: Capsule())
            }

            Menu {
                ForEach([Float(0.75), 1.0, 1.25, 1.5, 2.0], id: \.self) { sp in
                    Button(speedLabel(sp)) { player.playbackSpeed = sp }
                }
            } label: {
                Text(speedLabel(player.playbackSpeed))
                    .font(.caption.weight(.semibold).monospacedDigit())
                    .foregroundStyle(abs(player.playbackSpeed - 1.0) > 0.01 ? player.accent : .white.opacity(0.75))
                    .padding(.horizontal, 10)
                    .padding(.vertical, 6)
                    .background(Color.white.opacity(0.10), in: Capsule())
            }
        }
        .padding(.horizontal, 24)
    }

    private func speedLabel(_ sp: Float) -> String {
        if abs(sp - 1.0) < 0.01 { return "1×" }
        if abs(sp - 1.5) < 0.01 { return "1.5×" }
        if abs(sp - 2.0) < 0.01 { return "2×" }
        return String(format: "%.2g×", sp)
    }

    private func lyricsStage(item: MusicItem, l10n: L10n) -> some View {
        let offsetMs = player.lyricOffset(for: item.videoId)
        let align: HorizontalAlignment = player.lyricsCentered ? .center : .leading
        let textAlign: TextAlignment = player.lyricsCentered ? .center : .leading
        return Group {
            if let lyrics = player.details?.lyrics {
                ScrollViewReader { proxy in
                    ScrollView {
                        LazyVStack(alignment: align, spacing: 16) {
                            HStack(spacing: 8) {
                                Button {
                                    player.showLyricsTranslation.toggle()
                                } label: {
                                    Text(l10n.translateLyrics)
                                        .font(.caption.weight(.semibold))
                                        .foregroundStyle(player.showLyricsTranslation ? .black : .white)
                                        .padding(.horizontal, 12)
                                        .padding(.vertical, 6)
                                        .background(
                                            player.showLyricsTranslation ? Color.white : Color.white.opacity(0.14),
                                            in: Capsule()
                                        )
                                }
                                .buttonStyle(.plain)

                                Button {
                                    player.showLyricsRomanization.toggle()
                                } label: {
                                    Text(l10n.romanizeLyrics)
                                        .font(.caption.weight(.semibold))
                                        .foregroundStyle(player.showLyricsRomanization ? .black : .white)
                                        .padding(.horizontal, 12)
                                        .padding(.vertical, 6)
                                        .background(
                                            player.showLyricsRomanization ? Color.white : Color.white.opacity(0.14),
                                            in: Capsule()
                                        )
                                }
                                .buttonStyle(.plain)

                                Spacer()

                                Button {
                                    showLyricsLook = true
                                } label: {
                                    Image(systemName: "textformat.size")
                                        .font(.caption.weight(.semibold))
                                        .foregroundStyle(.white)
                                        .padding(.horizontal, 10)
                                        .padding(.vertical, 6)
                                        .background(Color.white.opacity(0.14), in: Capsule())
                                }
                                .buttonStyle(.plain)
                            }

                            if lyrics.isSynced {
                                HStack(spacing: 8) {
                                    Text(l10n.syncedBadge)
                                        .font(.caption2.weight(.semibold))
                                        .foregroundStyle(.white)
                                        .padding(.horizontal, 8)
                                        .padding(.vertical, 3)
                                        .background(Color.white.opacity(0.16), in: Capsule())

                                    Spacer()

                                    HStack(spacing: 6) {
                                        Button("-0.2s") { player.adjustCurrentLyricOffset(by: -200) }
                                        Button(offsetMs == 0 ? "0.0s" : String(format: "%+.1fs", Double(offsetMs) / 1000.0)) {
                                            player.resetCurrentLyricOffset()
                                        }
                                        Button("+0.2s") { player.adjustCurrentLyricOffset(by: 200) }
                                    }
                                    .font(.caption2.weight(.semibold).monospacedDigit())
                                    .foregroundStyle(.white.opacity(0.85))
                                    .padding(.horizontal, 8)
                                    .padding(.vertical, 4)
                                    .background(Color.white.opacity(0.12), in: Capsule())
                                }
                                let active = lyrics.activeIndex(at: player.position, offsetMs: offsetMs)
                                ForEach(Array(lyrics.lines.enumerated()), id: \.offset) { idx, line in
                                    let isActive = idx == active
                                    Button {
                                        player.seek(to: line.timeSecs)
                                    } label: {
                                        VStack(alignment: align, spacing: 4) {
                                            Text(line.text)
                                                .font(.system(
                                                    size: isActive ? player.lyricsFontScale.activeFontSize : player.lyricsFontScale.inactiveFontSize,
                                                    weight: isActive ? .bold : .semibold
                                                ))
                                                .foregroundStyle(isActive ? .white : .white.opacity(0.45))
                                                .multilineTextAlignment(textAlign)
                                                .frame(maxWidth: .infinity, alignment: player.lyricsCentered ? .center : .leading)
                                            if player.showLyricsRomanization,
                                               let roman = player.lyricsExtras?.roman[safe: idx] ?? nil,
                                               !roman.isEmpty {
                                                Text(roman)
                                                    .font(.caption.weight(.semibold))
                                                    .foregroundStyle(.white.opacity(isActive ? 0.85 : 0.45))
                                                    .padding(.horizontal, 8)
                                                    .padding(.vertical, 2)
                                                    .background(Color.white.opacity(isActive ? 0.14 : 0.08), in: Capsule())
                                            }
                                            if player.showLyricsTranslation,
                                               let trans = player.lyricsExtras?.trans[safe: idx] ?? nil,
                                               !trans.isEmpty {
                                                Text(trans)
                                                    .font(.subheadline)
                                                    .foregroundStyle(.white.opacity(isActive ? 0.82 : 0.42))
                                                    .multilineTextAlignment(textAlign)
                                                    .frame(maxWidth: .infinity, alignment: player.lyricsCentered ? .center : .leading)
                                            }
                                        }
                                    }
                                    .buttonStyle(.plain)
                                    .id(idx)
                                }
                            } else {
                                Text(lyrics.plain)
                                    .font(.system(size: player.lyricsFontScale.inactiveFontSize))
                                    .foregroundStyle(.white.opacity(0.88))
                                    .multilineTextAlignment(textAlign)
                                    .frame(maxWidth: .infinity, alignment: player.lyricsCentered ? .center : .leading)
                            }
                        }
                        .padding(.horizontal, 24)
                        .padding(.vertical, 14)
                    }
                    .onChange(of: lyrics.activeIndex(at: player.position, offsetMs: offsetMs)) { newIdx in
                        if let idx = newIdx {
                            withAnimation(.easeInOut(duration: 0.25)) {
                                proxy.scrollTo(idx, anchor: .center)
                            }
                        }
                    }
                }
            } else {
                VStack(spacing: 10) {
                    Image(systemName: "quote.bubble")
                        .font(.largeTitle)
                        .foregroundStyle(.white.opacity(0.35))
                    Text(l10n.noLyrics)
                        .font(.subheadline)
                        .foregroundStyle(.white.opacity(0.65))
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
    }

    private func queueStage(l10n: L10n) -> some View {
        Group {
            if player.queue.isEmpty {
                Text(l10n.queueEmpty)
                    .font(.subheadline)
                    .foregroundStyle(.white.opacity(0.65))
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                List {
                    ForEach(Array(player.queue.enumerated()), id: \.offset) { idx, item in
                        let isActive = idx == player.currentIndex
                        Button {
                            player.jump(to: idx)
                        } label: {
                            HStack(spacing: 12) {
                                CoverArtwork(urlString: item.thumbnail, size: 42, cornerRadius: 6)
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(item.title)
                                        .font(.subheadline.weight(.semibold))
                                        .foregroundStyle(isActive ? player.accent : .white)
                                        .lineLimit(1)
                                        .truncationMode(.tail)
                                    Text(item.artists)
                                        .font(.caption)
                                        .foregroundStyle(.white.opacity(0.65))
                                        .lineLimit(1)
                                        .truncationMode(.tail)
                                }
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .layoutPriority(1)

                                if isActive {
                                    Image(systemName: "waveform")
                                        .font(.caption)
                                        .foregroundStyle(player.accent)
                                        .fixedSize(horizontal: true, vertical: false)
                                }
                            }
                        }
                        .listRowBackground(isActive ? Color.white.opacity(0.08) : Color.clear)
                    }
                    .onDelete { offsets in
                        player.removeFromQueue(at: offsets)
                    }
                    .onMove { from, to in
                        player.moveInQueue(from: from, to: to)
                    }
                }
                .listStyle(.plain)
                .scrollContentBackground(.hidden)
            }
        }
    }

    private func artistAndRelatedStage(l10n: L10n) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                if let art = player.details?.artist {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack(spacing: 12) {
                            CoverArtwork(urlString: art.banner, size: 64, cornerRadius: 32, isCircle: true)
                            VStack(alignment: .leading, spacing: 3) {
                                Text(art.name)
                                    .font(.headline.bold())
                                    .foregroundStyle(.white)
                                let stats = [art.monthlyAudience, art.subscribers.isEmpty ? "" : "\(art.subscribers) \(l10n.subscribersLabel)"]
                                    .filter { !$0.isEmpty }
                                    .joined(separator: " · ")
                                if !stats.isEmpty {
                                    Text(stats)
                                        .font(.caption)
                                        .foregroundStyle(.white.opacity(0.7))
                                }
                            }
                        }
                        if !art.description.isEmpty {
                            Text(art.description)
                                .font(.subheadline)
                                .foregroundStyle(.white.opacity(0.82))
                        }
                    }
                    .padding(14)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(Color.white.opacity(0.08), in: RoundedRectangle(cornerRadius: 14))
                }

                if !player.relatedShelves.isEmpty {
                    ForEach(player.relatedShelves) { shelf in
                        if !shelf.items.isEmpty {
                            VStack(alignment: .leading, spacing: 8) {
                                Text(shelf.title.isEmpty ? l10n.relatedTitle : shelf.title)
                                    .font(.headline.bold())
                                    .foregroundStyle(.white)
                                ForEach(shelf.items.prefix(8)) { rel in
                                    if rel.playable {
                                        Button {
                                            player.playList([rel], startAt: 0, context: rel.title)
                                        } label: {
                                            HStack(spacing: 12) {
                                                CoverArtwork(urlString: rel.thumbnail, size: 42, cornerRadius: 6)
                                                VStack(alignment: .leading, spacing: 2) {
                                                    Text(rel.title)
                                                        .font(.subheadline.weight(.semibold))
                                                        .foregroundStyle(.white)
                                                        .lineLimit(1)
                                                    Text(rel.artists)
                                                        .font(.caption)
                                                        .foregroundStyle(.white.opacity(0.68))
                                                        .lineLimit(1)
                                                }
                                                .frame(maxWidth: .infinity, alignment: .leading)
                                            }
                                        }
                                        .buttonStyle(.plain)
                                    }
                                }
                            }
                        }
                    }
                }
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 12)
        }
        .task {
            player.loadRelatedIfNeeded()
        }
    }
}

private extension Array {
    subscript(safe index: Int) -> Element? {
        indices.contains(index) ? self[index] : nil
    }
}

private struct AirPlayRouteButton: UIViewRepresentable {
    func makeUIView(context: Context) -> AVRoutePickerView {
        let picker = AVRoutePickerView()
        picker.tintColor = UIColor.white.withAlphaComponent(0.8)
        picker.activeTintColor = UIColor(AppTheme.accent)
        picker.prioritizesVideoDevices = false
        return picker
    }

    func updateUIView(_ uiView: AVRoutePickerView, context: Context) {
        uiView.activeTintColor = UIColor(AppTheme.accent)
    }
}
