import SwiftUI

/// Responsive full-screen Now Playing sheet adapting cleanly to iPhone SE, Pro Max, and landscape.
struct NowPlayingSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    enum StageTab: Hashable { case cover, lyrics, upNext }
    @State private var tab: StageTab = .cover
    @State private var dragPosition: Double?

    var body: some View {
        let l10n = player.l10n
        GeometryReader { geo in
            let isLandscape = geo.size.width > geo.size.height
            ZStack {
                AmbientBackdrop(palette: player.ambientPalette, immersive: true)

                if let item = player.current {
                    if isLandscape {
                        landscapeLayout(item: item, size: geo.size, l10n: l10n)
                    } else {
                        portraitLayout(item: item, size: geo.size, l10n: l10n)
                    }
                }
            }
        }
    }

    // MARK: - Portrait Layout

    private func portraitLayout(item: MusicItem, size: CGSize, l10n: L10n) -> some View {
        let compactHeight = size.height < 700
        let artSize = min(size.width - 56, size.height * (compactHeight ? 0.30 : 0.35), 320)

        return VStack(spacing: compactHeight ? 10 : 14) {
            topChrome(item: item, l10n: l10n)
            tabPicker(l10n: l10n)

            // Flexible center stage: never overflows transport controls below.
            Group {
                switch tab {
                case .cover:
                    VStack(spacing: compactHeight ? 12 : 18) {
                        Spacer(minLength: 4)
                        CoverArtwork(urlString: item.thumbnail, size: artSize, cornerRadius: 16)
                            .shadow(color: .black.opacity(0.5), radius: 22, y: 12)

                        // Live 1-line synced lyric preview pill under cover
                        if let lyrics = player.details?.lyrics,
                           lyrics.isSynced,
                           let idx = lyrics.activeIndex(at: player.position),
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
                        Spacer(minLength: 4)
                    }
                case .lyrics:
                    lyricsStage(l10n: l10n)
                case .upNext:
                    queueStage(l10n: l10n)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)

            // Track title + actions + scrubber + transport (always visible)
            trackHeader(item: item)
            if let err = player.errorMessage {
                Text(err)
                    .font(.caption)
                    .foregroundStyle(AppTheme.accent)
                    .lineLimit(2)
                    .multilineTextAlignment(.center)
                    .padding(.horizontal, 24)
            }
            scrubberBlock
            transportBlock(compact: compactHeight)
                .padding(.bottom, compactHeight ? 10 : 18)
        }
    }

    // MARK: - Landscape Layout (Side-by-Side, Zero Vertical Clipping)

    private func landscapeLayout(item: MusicItem, size: CGSize, l10n: L10n) -> some View {
        let artSize = min(size.height * 0.28, size.width * 0.22, 160)
        return VStack(spacing: 6) {
            topChrome(item: item, l10n: l10n)
            HStack(spacing: 18) {
                VStack(spacing: 6) {
                    CoverArtwork(urlString: item.thumbnail, size: artSize, cornerRadius: 12)
                        .shadow(color: .black.opacity(0.45), radius: 12, y: 6)
                    trackHeader(item: item)
                    scrubberBlock
                    transportBlock(compact: true)
                }
                .frame(width: size.width * 0.45)

                VStack(spacing: 10) {
                    Picker("", selection: $tab) {
                        Text(l10n.tabLyrics).tag(StageTab.lyrics)
                        Text(l10n.tabUpNext).tag(StageTab.upNext)
                    }
                    .pickerStyle(.segmented)
                    .padding(.horizontal, 16)
                    .onAppear {
                        if tab == .cover { tab = .lyrics }
                    }

                    if tab == .upNext {
                        queueStage(l10n: l10n)
                    } else {
                        lyricsStage(l10n: l10n)
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 12)
        }
    }

    // MARK: - Subcomponents

    private func topChrome(item: MusicItem, l10n: L10n) -> some View {
        HStack(spacing: 12) {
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

            Button { player.toggleDownload(for: item) } label: {
                Group {
                    if player.downloadingIDs.contains(item.videoId) {
                        ProgressView().tint(.white)
                    } else {
                        Image(systemName: player.isDownloaded(item.videoId) ? "checkmark.circle.fill" : "arrow.down.circle")
                            .font(.title3)
                            .foregroundStyle(player.isDownloaded(item.videoId) ? AppTheme.accent : .white)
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
        }
        .pickerStyle(.segmented)
        .padding(.horizontal, 24)
    }

    private func trackHeader(item: MusicItem) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(item.title)
                .font(.title3.bold())
                .foregroundStyle(.white)
                .lineLimit(1)
                .truncationMode(.tail)
            Text(item.artists)
                .font(.subheadline)
                .foregroundStyle(.white.opacity(0.72))
                .lineLimit(1)
                .truncationMode(.tail)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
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
                        .foregroundStyle(player.shuffle ? AppTheme.accent : .white.opacity(0.65))
                    Circle()
                        .fill(player.shuffle ? AppTheme.accent : .clear)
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
                    Circle().fill(.white).frame(width: compact ? 54 : 64, height: compact ? 54 : 64)
                    if player.isLoading {
                        ProgressView().tint(.black)
                    } else {
                        Image(systemName: player.isPlaying ? "pause.fill" : "play.fill")
                            .font(.system(size: compact ? 22 : 26, weight: .bold))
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
                        .foregroundStyle(player.repeatMode == .off ? .white.opacity(0.65) : AppTheme.accent)
                    Circle()
                        .fill(player.repeatMode == .off ? .clear : AppTheme.accent)
                        .frame(width: 4, height: 4)
                }
                .frame(width: 40, height: 40)
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 24)
    }

    private func lyricsStage(l10n: L10n) -> some View {
        Group {
            if let lyrics = player.details?.lyrics {
                ScrollViewReader { proxy in
                    ScrollView {
                        LazyVStack(alignment: .leading, spacing: 16) {
                            if lyrics.isSynced {
                                HStack(spacing: 6) {
                                    Text(l10n.syncedBadge)
                                        .font(.caption2.weight(.semibold))
                                        .foregroundStyle(.white)
                                        .padding(.horizontal, 8)
                                        .padding(.vertical, 3)
                                        .background(Color.white.opacity(0.16), in: Capsule())
                                }
                                let active = lyrics.activeIndex(at: player.position)
                                ForEach(Array(lyrics.lines.enumerated()), id: \.offset) { idx, line in
                                    let isActive = idx == active
                                    Button {
                                        player.seek(to: line.timeSecs)
                                    } label: {
                                        Text(line.text)
                                            .font(isActive ? .title3.bold() : .body.weight(.semibold))
                                            .foregroundStyle(isActive ? .white : .white.opacity(0.45))
                                            .multilineTextAlignment(.leading)
                                            .frame(maxWidth: .infinity, alignment: .leading)
                                    }
                                    .buttonStyle(.plain)
                                    .id(idx)
                                }
                            } else {
                                Text(lyrics.plain)
                                    .font(.body)
                                    .foregroundStyle(.white.opacity(0.88))
                                    .frame(maxWidth: .infinity, alignment: .leading)
                            }
                        }
                        .padding(.horizontal, 24)
                        .padding(.vertical, 14)
                    }
                    .onChange(of: lyrics.activeIndex(at: player.position)) { newIdx in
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
                                        .foregroundStyle(isActive ? AppTheme.accent : .white)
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
                                        .foregroundStyle(AppTheme.accent)
                                        .fixedSize(horizontal: true, vertical: false)
                                }
                            }
                        }
                        .listRowBackground(isActive ? Color.white.opacity(0.08) : Color.clear)
                    }
                    .onDelete { offsets in
                        player.removeFromQueue(at: offsets)
                    }
                }
                .listStyle(.plain)
                .scrollContentBackground(.hidden)
            }
        }
    }
}
