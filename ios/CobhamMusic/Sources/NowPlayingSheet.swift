import AVKit
import SwiftUI
import UIKit

/// Responsive full-screen Now Playing sheet featuring:
/// - Clean top header with Queue button on the left of a unified Actions button
/// - Vertical scroll flow: Audio/Video swipeable stage + player -> Lyrics -> Artist & Related
/// - Directional horizontal swipe across Audio artwork / MV video for previous & next track
struct NowPlayingSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    private enum MediaDragAxis {
        case undecided, horizontal, vertical
    }

    @State private var dragPosition: Double?
    @State private var mediaDragX: CGFloat = 0
    @State private var mediaDragAxis: MediaDragAxis = .undecided
    @State private var mediaSwipeAnimating = false
    @State private var showActions = false
    @State private var showQueue = false
    @State private var showEQ = false
    @State private var showAddToPlaylist = false
    @State private var showLyricsLook = false
    @State private var showFullscreenLyrics = false

    private enum ScrollAnchor {
        static let player = "playerSection"
        static let lyrics = "lyricsSection"
        static let artist = "artistSection"
    }

    var body: some View {
        let l10n = player.l10n
        GeometryReader { geo in
            let isLandscape = geo.size.width > geo.size.height
            ZStack {
                if player.nowPlayingStyle == .fullbleed, let item = player.current, !item.thumbnail.isEmpty {
                    let fullUrl = ImageURL.sized(item.thumbnail, width: 900, height: 900)
                    if let url = URL(string: fullUrl) {
                        AsyncImage(url: url) { phase in
                            if case .success(let img) = phase {
                                img.resizable()
                                    .scaledToFill()
                                    .frame(width: geo.size.width, height: geo.size.height)
                                    .blur(radius: 26)
                                    .overlay(Color.black.opacity(0.54))
                            } else {
                                AmbientBackdrop(palette: player.ambientPalette, immersive: true, showGlow: player.ambientGlowEnabled)
                            }
                        }
                        .ignoresSafeArea()
                    } else {
                        AmbientBackdrop(palette: player.ambientPalette, immersive: true, showGlow: player.ambientGlowEnabled)
                    }
                } else {
                    AmbientBackdrop(palette: player.ambientPalette, immersive: true, showGlow: player.ambientGlowEnabled)
                }

                SeasonalAtmosphereOverlay(
                    occasion: player.activeOccasion,
                    intensity: player.effectIntensity,
                    subtleScale: 0.72
                )

                if let item = player.current {
                    if isLandscape {
                        landscapeLayout(item: item, size: geo.size, l10n: l10n)
                    } else {
                        portraitLayout(item: item, size: geo.size, l10n: l10n)
                    }
                }
            }
        }
        .sheet(isPresented: $showQueue) {
            QueueSheet(l10n: player.l10n)
                .environmentObject(player)
        }
        .sheet(isPresented: $showActions) {
            if let cur = player.current {
                NowPlayingActionsSheet(
                    item: cur,
                    l10n: player.l10n,
                    onOpenPlaylist: { showAddToPlaylist = true },
                    onOpenEQ: { showEQ = true }
                )
                .environmentObject(player)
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
        .fullScreenCover(isPresented: $showFullscreenLyrics) {
            FullscreenLyricsSheet()
                .environmentObject(player)
        }
        .sheet(isPresented: $showAddToPlaylist) {
            if let cur = player.current {
                AddToPlaylistSheet(item: cur)
                    .environmentObject(player)
            }
        }
        .task(id: player.current?.videoId ?? "") {
            player.loadRelatedIfNeeded()
        }
    }

    // MARK: - Portrait Layout (Scrollable Player -> Lyrics -> Artist)

    private func portraitLayout(item: MusicItem, size: CGSize, l10n: L10n) -> some View {
        let compactHeight = size.height < 700
        let focusLyrics = player.nowPlayingStyle == .lyricsFocus
        let artFactor: CGFloat = focusLyrics ? 0.26 : (compactHeight ? 0.34 : 0.40)
        let artSize = min(size.width - 52, size.height * artFactor, focusLyrics ? 220 : 336)

        return VStack(spacing: 0) {
            topChrome(item: item, l10n: l10n)

            ScrollViewReader { scrollProxy in
                ScrollView(.vertical, showsIndicators: false) {
                    VStack(spacing: compactHeight ? 14 : 18) {
                        // Hero Player Block
                        VStack(spacing: compactHeight ? 10 : 14) {
                            if player.canPlayVideo {
                                audioVideoToggle(l10n: l10n)
                                    .padding(.top, 4)
                            }

                            swipeableMediaStage(
                                item: item,
                                artWidth: artSize,
                                videoWidth: min(size.width - 36, 370),
                                videoHeight: min((size.width - 36) * 9 / 16, artSize),
                                cornerRadius: 18
                            )
                            .padding(.vertical, compactHeight ? 2 : 6)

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
                                Button {
                                    showFullscreenLyrics = true
                                } label: {
                                    HStack(spacing: 6) {
                                        Text(lyrics.lines[idx].text)
                                            .font(.subheadline.weight(.semibold))
                                            .foregroundStyle(.white.opacity(0.92))
                                            .lineLimit(2)
                                            .multilineTextAlignment(.center)
                                        Image(systemName: "arrow.up.left.and.arrow.down.right")
                                            .font(.caption2.weight(.bold))
                                            .foregroundStyle(.white.opacity(0.65))
                                    }
                                    .padding(.horizontal, 14)
                                    .padding(.vertical, 7)
                                    .background(Color.white.opacity(0.10), in: RoundedRectangle(cornerRadius: 12))
                                }
                                .buttonStyle(.plain)
                                .padding(.horizontal, 20)
                            }

                            trackHeader(item: item) {
                                withAnimation(.easeInOut(duration: 0.35)) {
                                    scrollProxy.scrollTo(ScrollAnchor.artist, anchor: .top)
                                }
                            }
                            .padding(.top, 2)

                            if let err = player.errorMessage {
                                errorBanner(err: err, l10n: l10n)
                            }

                            scrubberBlock
                            transportBlock(compact: compactHeight)
                                .padding(.bottom, compactHeight ? 4 : 8)
                        }
                        .padding(.top, 6)
                        .id(ScrollAnchor.player)

                        // Inline Lyrics Card below Now Playing
                        lyricsSectionCard(item: item, l10n: l10n)
                            .id(ScrollAnchor.lyrics)

                        // Inline Artist Bio & Related Shelves below Lyrics
                        artistSectionCard(l10n: l10n)
                            .id(ScrollAnchor.artist)
                    }
                    .padding(.bottom, 32)
                }
            }
        }
    }

    // MARK: - Landscape Layout

    private func landscapeLayout(item: MusicItem, size: CGSize, l10n: L10n) -> some View {
        let artSize = min(size.height * 0.32, size.width * 0.24, 170)
        return VStack(spacing: 6) {
            topChrome(item: item, l10n: l10n)
            HStack(spacing: 18) {
                VStack(spacing: 8) {
                    if player.canPlayVideo {
                        audioVideoToggle(l10n: l10n)
                    }
                    swipeableMediaStage(
                        item: item,
                        artWidth: artSize,
                        videoWidth: min(size.width * 0.38, 280),
                        videoHeight: artSize,
                        cornerRadius: 14
                    )
                    trackHeader(item: item, onTapArtist: nil)
                    scrubberBlock
                    transportBlock(compact: true)
                }
                .frame(width: size.width * 0.44)

                ScrollView(.vertical, showsIndicators: false) {
                    VStack(spacing: 16) {
                        lyricsSectionCard(item: item, l10n: l10n)
                        artistSectionCard(l10n: l10n)
                    }
                    .padding(.vertical, 6)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 10)
        }
    }

    // MARK: - Swipeable Artwork / Video Media Stage

    private func swipeableMediaStage(
        item: MusicItem,
        artWidth: CGFloat,
        videoWidth: CGFloat,
        videoHeight: CGFloat,
        cornerRadius: CGFloat
    ) -> some View {
        let isVideo = player.videoMode && player.canPlayVideo
        let boxWidth = isVideo ? videoWidth : artWidth
        let boxHeight = isVideo ? videoHeight : artWidth
        let stride = boxWidth + 24
        let progress = min(1.0, abs(mediaDragX) / max(stride, 1))
        let peekNext = player.peekNextItem
        let peekPrev = player.peekPreviousItem

        return ZStack {
            // Peeking previous artwork smoothly gliding in from the left
            if mediaDragX > 1, let prev = peekPrev {
                CoverArtwork(urlString: prev.thumbnail, size: artWidth, cornerRadius: cornerRadius)
                    .frame(width: boxWidth, height: boxHeight)
                    .shadow(color: .black.opacity(0.35), radius: 18, y: 10)
                    .scaleEffect(0.90 + 0.10 * progress)
                    .opacity(0.45 + 0.55 * progress)
                    .offset(x: mediaDragX - stride)
                    .allowsHitTesting(false)
            }

            // Peeking next artwork smoothly gliding in from the right
            if mediaDragX < -1, let next = peekNext {
                CoverArtwork(urlString: next.thumbnail, size: artWidth, cornerRadius: cornerRadius)
                    .frame(width: boxWidth, height: boxHeight)
                    .shadow(color: .black.opacity(0.35), radius: 18, y: 10)
                    .scaleEffect(0.90 + 0.10 * progress)
                    .opacity(0.45 + 0.55 * progress)
                    .offset(x: mediaDragX + stride)
                    .allowsHitTesting(false)
            }

            // Active media card (Audio artwork or Video stage)
            Group {
                if isVideo {
                    ZStack {
                        InlineVideoPlayer(player: player.avPlayer)
                        // Catch directional horizontal swipe cleanly over AVPlayerViewController
                        Color.white.opacity(0.001)
                            .contentShape(Rectangle())
                    }
                    .frame(width: videoWidth, height: videoHeight)
                    .clipShape(RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
                    .shadow(color: .black.opacity(0.5), radius: 22, y: 12)
                } else if player.nowPlayingStyle == .vinyl {
                    SpinningVinylDisc(
                        urlString: item.thumbnail,
                        size: artWidth,
                        isPlaying: player.isPlaying,
                        accent: player.accent
                    )
                    .shadow(color: .black.opacity(0.55), radius: 24, y: 12)
                } else {
                    CoverArtwork(urlString: item.thumbnail, size: artWidth, cornerRadius: cornerRadius)
                        .shadow(color: .black.opacity(0.5), radius: 22, y: 12)
                }
            }
            .scaleEffect(1.0 - 0.07 * progress)
            .opacity(1.0 - 0.22 * progress)
            .offset(x: mediaDragX)
        }
        .frame(maxWidth: .infinity)
        .frame(height: boxHeight)
        .clipped()
        .contentShape(Rectangle())
        .simultaneousGesture(
            DragGesture(minimumDistance: 12, coordinateSpace: .local)
                .onChanged { value in
                    guard !mediaSwipeAnimating else { return }
                    let dx = value.translation.width
                    let dy = value.translation.height
                    if mediaDragAxis == .undecided {
                        if max(abs(dx), abs(dy)) < 10 { return }
                        mediaDragAxis = abs(dx) > abs(dy) * 1.25 ? .horizontal : .vertical
                    }
                    guard mediaDragAxis == .horizontal else { return }
                    if dx < 0 {
                        mediaDragX = peekNext != nil
                            ? max(-stride, dx)
                            : max(-60, dx * 0.28)
                    } else {
                        mediaDragX = peekPrev != nil
                            ? min(stride, dx)
                            : min(60, dx * 0.28)
                    }
                }
                .onEnded { value in
                    let lockedHorizontal = mediaDragAxis == .horizontal
                    mediaDragAxis = .undecided
                    guard !mediaSwipeAnimating, lockedHorizontal else {
                        if !mediaSwipeAnimating && mediaDragX != 0 {
                            withAnimation(.spring(response: 0.28, dampingFraction: 0.84)) {
                                mediaDragX = 0
                            }
                        }
                        return
                    }
                    let dx = value.translation.width
                    let predicted = value.predictedEndTranslation.width
                    let commitDist = boxWidth * 0.25
                    let commitPredict = boxWidth * 0.55

                    if peekNext != nil && (dx < -commitDist || predicted < -commitPredict) {
                        mediaSwipeAnimating = true
                        UIImpactFeedbackGenerator(style: .light).impactOccurred()
                        withAnimation(.easeOut(duration: 0.20)) {
                            mediaDragX = -stride
                        }
                        DispatchQueue.main.asyncAfter(deadline: .now() + 0.20) {
                            var tx = Transaction(animation: nil)
                            tx.disablesAnimations = true
                            withTransaction(tx) {
                                player.next(automatic: false)
                                mediaDragX = 0
                            }
                            mediaSwipeAnimating = false
                        }
                    } else if peekPrev != nil && (dx > commitDist || predicted > commitPredict) {
                        mediaSwipeAnimating = true
                        UIImpactFeedbackGenerator(style: .light).impactOccurred()
                        withAnimation(.easeOut(duration: 0.20)) {
                            mediaDragX = stride
                        }
                        DispatchQueue.main.asyncAfter(deadline: .now() + 0.20) {
                            var tx = Transaction(animation: nil)
                            tx.disablesAnimations = true
                            withTransaction(tx) {
                                player.previous(forceTrack: true)
                                mediaDragX = 0
                            }
                            mediaSwipeAnimating = false
                        }
                    } else {
                        withAnimation(.spring(response: 0.30, dampingFraction: 0.82)) {
                            mediaDragX = 0
                        }
                    }
                }
        )
    }

    // MARK: - Top Header & Audio/Video Mode Switch

    private func audioVideoToggle(l10n: L10n) -> some View {
        let activeVideo = player.pendingVideoMode ?? player.videoMode
        return HStack(spacing: 4) {
            Button {
                player.setVideoMode(false)
            } label: {
                HStack(spacing: 5) {
                    Text(l10n.audioModeLabel)
                    if player.isSwitchingVideoMode && player.pendingVideoMode == false {
                        ProgressView()
                            .scaleEffect(0.6)
                            .tint(.black)
                    }
                }
                .font(.caption.weight(.semibold))
                .foregroundStyle(!activeVideo ? .black : .white)
                .padding(.horizontal, 12)
                .padding(.vertical, 5)
                .background(Capsule().fill(!activeVideo ? Color.white : Color.clear))
            }
            .buttonStyle(.plain)

            Button {
                player.setVideoMode(true)
            } label: {
                HStack(spacing: 5) {
                    Text(l10n.videoModeLabel)
                    if player.isSwitchingVideoMode && player.pendingVideoMode == true {
                        ProgressView()
                            .scaleEffect(0.6)
                            .tint(.black)
                    }
                }
                .font(.caption.weight(.semibold))
                .foregroundStyle(activeVideo ? .black : .white)
                .padding(.horizontal, 12)
                .padding(.vertical, 5)
                .background(Capsule().fill(activeVideo ? Color.white : Color.clear))
            }
            .buttonStyle(.plain)
        }
        .padding(3)
        .background(Capsule().fill(Color.white.opacity(0.12)))
    }

    private func topChrome(item: MusicItem, l10n: L10n) -> some View {
        let hasActiveUtility = player.eqConfig.enabled
            || player.spaceConfig.isActive
            || player.pitchSemitones != 0
            || player.isSleepActive
            || abs(player.playbackSpeed - 1.0) > 0.01
            || player.downloadingIDs.contains(item.videoId)

        return HStack(spacing: 8) {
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

            HStack(spacing: 6) {
                // Queue button placed immediately to the left of the unified Actions button
                Button { showQueue = true } label: {
                    Image(systemName: "list.bullet")
                        .font(.body.weight(.semibold))
                        .foregroundStyle(.white)
                        .frame(width: 36, height: 36)
                        .background(Color.white.opacity(0.10), in: Circle())
                        .contentShape(Circle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(l10n.queueTitle)

                // Unified Actions button (Add to Playlist, Download, Equalizer, Sleep, Speed, AirPlay)
                Button { showActions = true } label: {
                    ZStack(alignment: .topTrailing) {
                        Image(systemName: "ellipsis")
                            .font(.body.weight(.semibold))
                            .foregroundStyle(.white)
                            .frame(width: 36, height: 36)
                            .background(Color.white.opacity(0.10), in: Circle())
                        if hasActiveUtility {
                            Circle()
                                .fill(player.accent)
                                .frame(width: 8, height: 8)
                                .offset(x: 1, y: 1)
                        }
                    }
                    .contentShape(Circle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(l10n.actionsTitle)
            }
            .fixedSize(horizontal: true, vertical: false)
        }
        .padding(.horizontal, 16)
        .padding(.top, 10)
        .padding(.bottom, 4)
    }

    // MARK: - Track Header, Error, Scrubber, Transport

    private func trackHeader(item: MusicItem, onTapArtist: (() -> Void)?) -> some View {
        let liked = player.isLiked(item.videoId)
        return HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 3) {
                Text(item.title)
                    .font(.title3.bold())
                    .foregroundStyle(.white)
                    .lineLimit(1)
                    .truncationMode(.tail)
                Button {
                    onTapArtist?()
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

    private func errorBanner(err: String, l10n: L10n) -> some View {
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

    // MARK: - Inline Scrollable Sections (Lyrics & Artist)

    private func lyricsSectionCard(item: MusicItem, l10n: L10n) -> some View {
        let offsetMs = player.lyricOffset(for: item.videoId)
        let align: HorizontalAlignment = player.lyricsCentered ? .center : .leading
        let textAlign: TextAlignment = player.lyricsCentered ? .center : .leading

        return VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 8) {
                Label(l10n.tabLyrics, systemImage: "quote.bubble.fill")
                    .font(.headline.bold())
                    .foregroundStyle(.white)

                Spacer()

                if player.details?.lyrics != nil {
                    Button {
                        player.showLyricsTranslation.toggle()
                    } label: {
                        Text(l10n.translateLyrics)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(player.showLyricsTranslation ? .black : .white)
                            .padding(.horizontal, 10)
                            .padding(.vertical, 5)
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
                            .padding(.horizontal, 10)
                            .padding(.vertical, 5)
                            .background(
                                player.showLyricsRomanization ? Color.white : Color.white.opacity(0.14),
                                in: Capsule()
                            )
                    }
                    .buttonStyle(.plain)

                    Button {
                        showLyricsLook = true
                    } label: {
                        Image(systemName: "textformat.size")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.white)
                            .padding(.horizontal, 9)
                            .padding(.vertical, 5)
                            .background(Color.white.opacity(0.14), in: Capsule())
                    }
                    .buttonStyle(.plain)

                    Button {
                        showFullscreenLyrics = true
                    } label: {
                        Image(systemName: "arrow.up.left.and.arrow.down.right")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.white)
                            .padding(.horizontal, 9)
                            .padding(.vertical, 5)
                            .background(Color.white.opacity(0.14), in: Capsule())
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(l10n.fullscreenLyrics)
                }
            }

            if let lyrics = player.details?.lyrics {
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

                    // Self-contained ScrollView so active line auto-scroll doesn't hijack the outer page
                    ScrollViewReader { proxy in
                        ScrollView(.vertical, showsIndicators: true) {
                            LazyVStack(alignment: align, spacing: 14) {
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
                                                .shadow(
                                                    color: (isActive && player.activeThemePreset.lyricGlow) ? player.accent.opacity(0.75) : .clear,
                                                    radius: (isActive && player.activeThemePreset.lyricGlow) ? 10 : 0
                                                )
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
                            }
                            .padding(.vertical, 6)
                        }
                        .frame(height: 320)
                        .onChange(of: lyrics.activeIndex(at: player.position, offsetMs: offsetMs)) { newIdx in
                            if let idx = newIdx {
                                withAnimation(.easeInOut(duration: 0.25)) {
                                    proxy.scrollTo(idx, anchor: .center)
                                }
                            }
                        }
                    }
                } else {
                    Text(lyrics.plain)
                        .font(.system(size: player.lyricsFontScale.inactiveFontSize))
                        .foregroundStyle(.white.opacity(0.88))
                        .multilineTextAlignment(textAlign)
                        .frame(maxWidth: .infinity, alignment: player.lyricsCentered ? .center : .leading)
                        .padding(.vertical, 4)
                }
            } else {
                HStack(spacing: 10) {
                    Image(systemName: "quote.bubble")
                        .font(.title3)
                        .foregroundStyle(.white.opacity(0.4))
                    Text(l10n.noLyrics)
                        .font(.subheadline)
                        .foregroundStyle(.white.opacity(0.65))
                }
                .padding(.vertical, 10)
            }
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color.white.opacity(0.08), in: RoundedRectangle(cornerRadius: 20, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 20, style: .continuous)
                .stroke(Color.white.opacity(0.10), lineWidth: 1)
        )
        .padding(.horizontal, 16)
    }

    private func artistSectionCard(l10n: L10n) -> some View {
        VStack(alignment: .leading, spacing: 16) {
            if let art = player.details?.artist {
                VStack(alignment: .leading, spacing: 10) {
                    Label(l10n.aboutArtist, systemImage: "person.wave.2.fill")
                        .font(.headline.bold())
                        .foregroundStyle(.white)

                    HStack(spacing: 12) {
                        CoverArtwork(urlString: art.banner, size: 60, cornerRadius: 30, isCircle: true)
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
                                    .foregroundStyle(.white.opacity(0.72))
                            }
                        }
                    }
                    if !art.description.isEmpty {
                        Text(art.description)
                            .font(.subheadline)
                            .foregroundStyle(.white.opacity(0.84))
                    }
                }
                .padding(16)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(Color.white.opacity(0.08), in: RoundedRectangle(cornerRadius: 20, style: .continuous))
                .overlay(
                    RoundedRectangle(cornerRadius: 20, style: .continuous)
                        .stroke(Color.white.opacity(0.10), lineWidth: 1)
                )
            }

            if !player.relatedShelves.isEmpty {
                VStack(alignment: .leading, spacing: 14) {
                    ForEach(player.relatedShelves) { shelf in
                        if !shelf.items.isEmpty {
                            VStack(alignment: .leading, spacing: 10) {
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
                                            .contentShape(Rectangle())
                                        }
                                        .buttonStyle(.plain)
                                    }
                                }
                            }
                            .padding(16)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background(Color.white.opacity(0.06), in: RoundedRectangle(cornerRadius: 20, style: .continuous))
                        }
                    }
                }
            }
        }
        .padding(.horizontal, 16)
    }
}

// MARK: - Unified Header Actions Sheet

private struct NowPlayingActionsSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    let item: MusicItem
    let l10n: L10n
    let onOpenPlaylist: () -> Void
    let onOpenEQ: () -> Void

    @State private var showSignInNote = false

    private func speedLabel(_ sp: Float) -> String {
        if abs(sp - 1.0) < 0.01 { return "1×" }
        if abs(sp - 1.5) < 0.01 { return "1.5×" }
        if abs(sp - 2.0) < 0.01 { return "2×" }
        return String(format: "%.2g×", sp)
    }

    var body: some View {
        NavigationStack {
            List {
                // Track summary header
                Section {
                    HStack(spacing: 12) {
                        CoverArtwork(urlString: item.thumbnail, size: 48, cornerRadius: 8)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.title)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(.white)
                                .lineLimit(1)
                            Text(item.artists)
                                .font(.caption)
                                .foregroundStyle(AppTheme.textSecondary)
                                .lineLimit(1)
                        }
                    }
                    .listRowBackground(AppTheme.surface)
                }

                // 1. Add to playlist & 2. Download & 3. Equalizer
                Section {
                    Button {
                        if player.isSignedIn {
                            dismiss()
                            DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) {
                                onOpenPlaylist()
                            }
                        } else {
                            showSignInNote = true
                        }
                    } label: {
                        HStack {
                            Label(l10n.addToPlaylistLabel, systemImage: "text.badge.plus")
                                .foregroundStyle(.white)
                            Spacer()
                            if showSignInNote && !player.isSignedIn {
                                Text(l10n.signInRequiredShort)
                                    .font(.caption)
                                    .foregroundStyle(player.accent)
                            }
                        }
                    }
                    .listRowBackground(AppTheme.surface)

                    Button {
                        player.toggleDownload(for: item)
                    } label: {
                        HStack {
                            if player.downloadingIDs.contains(item.videoId) {
                                Label(l10n.downloadingTitle, systemImage: "arrow.down.circle")
                                    .foregroundStyle(.white)
                                Spacer()
                                ProgressView().tint(.white)
                            } else if player.isDownloaded(item.videoId) {
                                Label(l10n.downloadedRemoveLabel, systemImage: "checkmark.circle.fill")
                                    .foregroundStyle(player.accent)
                            } else {
                                Label(l10n.downloadTrackLabel, systemImage: "arrow.down.circle")
                                    .foregroundStyle(.white)
                            }
                        }
                    }
                    .listRowBackground(AppTheme.surface)

                    Button {
                        dismiss()
                        DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) {
                            onOpenEQ()
                        }
                    } label: {
                        HStack {
                            Label(l10n.equalizerLabel, systemImage: "slider.horizontal.3")
                                .foregroundStyle(.white)
                            Spacer()
                            if player.pitchSemitones != 0 {
                                Text(String(format: "%+d", player.pitchSemitones))
                                    .font(.caption.weight(.semibold).monospacedDigit())
                                    .foregroundStyle(player.accent)
                            } else if player.eqConfig.enabled {
                                Text("EQ")
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(player.accent)
                            }
                        }
                    }
                    .listRowBackground(AppTheme.surface)
                }

                // 4. Sleep Mode & 5. Playback Speed
                Section {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack {
                            Label(l10n.sleepModeLabel, systemImage: "moon.zzz.fill")
                                .foregroundStyle(.white)
                            Spacer()
                            if let mins = player.sleepRemainingMinutes {
                                Text("\(mins)m")
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(player.accent)
                            } else if player.sleepEndOfTrack {
                                Text(l10n.sleepEndOfTrack)
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(player.accent)
                            } else {
                                Text(l10n.sleepOff)
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.textSecondary)
                            }
                        }

                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: 8) {
                                sleepChip(title: l10n.sleepOff, active: !player.isSleepActive) {
                                    player.setSleepTimer(.off)
                                }
                                ForEach([15, 30, 45, 60], id: \.self) { mins in
                                    let isMatch = player.sleepRemainingMinutes != nil && abs((player.sleepRemainingMinutes ?? 0) - mins) <= 1
                                    sleepChip(title: "\(mins)m", active: isMatch) {
                                        player.setSleepTimer(.minutes(mins))
                                    }
                                }
                                sleepChip(title: l10n.sleepEndOfTrack, active: player.sleepEndOfTrack) {
                                    player.setSleepTimer(.endOfTrack)
                                }
                            }
                        }
                    }
                    .padding(.vertical, 4)
                    .listRowBackground(AppTheme.surface)

                    VStack(alignment: .leading, spacing: 10) {
                        HStack {
                            Label(l10n.playbackSpeedTitle, systemImage: "speedometer")
                                .foregroundStyle(.white)
                            Spacer()
                            Text(speedLabel(player.playbackSpeed))
                                .font(.caption.weight(.semibold).monospacedDigit())
                                .foregroundStyle(abs(player.playbackSpeed - 1.0) > 0.01 ? player.accent : AppTheme.textSecondary)
                        }

                        HStack(spacing: 8) {
                            ForEach([Float(0.75), 1.0, 1.25, 1.5, 2.0], id: \.self) { sp in
                                let active = abs(player.playbackSpeed - sp) < 0.01
                                Button {
                                    player.playbackSpeed = sp
                                } label: {
                                    Text(speedLabel(sp))
                                        .font(.caption.weight(.semibold).monospacedDigit())
                                        .foregroundStyle(active ? .black : .white)
                                        .frame(maxWidth: .infinity)
                                        .padding(.vertical, 6)
                                        .background(active ? Color.white : Color.white.opacity(0.12), in: Capsule())
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                    .padding(.vertical, 4)
                    .listRowBackground(AppTheme.surface)
                }

                // 6. AirPlay (full-row native AVRoutePickerView hit area)
                Section {
                    ZStack {
                        HStack {
                            Label(l10n.airplayLabel, systemImage: "airplayaudio")
                                .foregroundStyle(.white)
                            Spacer()
                            Image(systemName: "chevron.up.chevron.down")
                                .font(.caption)
                                .foregroundStyle(AppTheme.textSecondary)
                        }
                        AirPlayRowPicker()
                    }
                    .listRowBackground(AppTheme.surface)
                }
            }
            .scrollContentBackground(.hidden)
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.actionsTitle)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button(l10n.doneLabel) { dismiss() }
                }
            }
        }
        .presentationDetents([.medium, .large])
        .presentationDragIndicator(.visible)
    }

    private func sleepChip(title: String, active: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title)
                .font(.caption.weight(.semibold))
                .foregroundStyle(active ? .black : .white)
                .padding(.horizontal, 12)
                .padding(.vertical, 6)
                .background(active ? Color.white : Color.white.opacity(0.12), in: Capsule())
        }
        .buttonStyle(.plain)
    }
}

// MARK: - Queue Sheet (opened via header Queue button left of Actions)

private struct QueueSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss
    let l10n: L10n

    var body: some View {
        NavigationStack {
            Group {
                if player.queue.isEmpty {
                    VStack(spacing: 12) {
                        Image(systemName: "music.note.list")
                            .font(.largeTitle)
                            .foregroundStyle(.white.opacity(0.35))
                        Text(l10n.queueEmpty)
                            .font(.subheadline)
                            .foregroundStyle(.white.opacity(0.65))
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else {
                    List {
                        ForEach(Array(player.queue.enumerated()), id: \.offset) { idx, item in
                            let isActive = idx == player.currentIndex
                            Button {
                                player.jump(to: idx)
                            } label: {
                                HStack(spacing: 12) {
                                    CoverArtwork(urlString: item.thumbnail, size: 44, cornerRadius: 6)
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(item.title)
                                            .font(.subheadline.weight(.semibold))
                                            .foregroundStyle(isActive ? player.accent : .white)
                                            .lineLimit(1)
                                            .truncationMode(.tail)
                                        Text(item.artists)
                                            .font(.caption)
                                            .foregroundStyle(AppTheme.textSecondary)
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
                            .listRowBackground(isActive ? Color.white.opacity(0.08) : AppTheme.surface)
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
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.queueTitle)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button(l10n.doneLabel) { dismiss() }
                }
            }
        }
        .presentationDetents([.medium, .large])
        .presentationDragIndicator(.visible)
    }
}

/// Spotify-style immersive fullscreen lyrics view with dynamic cover backdrop, large synced
/// typography, tap-to-seek lines, inline translation/romanization/offset controls, and a
/// pinned minimal bottom transport dock.
private struct FullscreenLyricsSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    @State private var dragPosition: Double?
    @State private var showLyricsLook = false

    var body: some View {
        let l10n = player.l10n
        let align: HorizontalAlignment = player.lyricsCentered ? .center : .leading
        let textAlign: TextAlignment = player.lyricsCentered ? .center : .leading
        let activeSize = player.lyricsFontScale.activeFontSize + 7
        let inactiveSize = player.lyricsFontScale.inactiveFontSize + 5

        ZStack {
            AmbientBackdrop(palette: player.ambientPalette, immersive: true, showGlow: true)
            LinearGradient(
                colors: [
                    player.accent.opacity(0.28),
                    Color.black.opacity(0.22),
                    Color.black.opacity(0.55)
                ],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
            .ignoresSafeArea()

            if let item = player.current {
                let offsetMs = player.lyricOffset(for: item.videoId)
                VStack(spacing: 0) {
                    // Compact header: track thumb + title/artist + collapse fullscreen button
                    HStack(spacing: 12) {
                        if let url = URL(string: ImageURL.sized(item.thumbnail, width: 160, height: 160)) {
                            AsyncImage(url: url) { phase in
                                if case .success(let img) = phase {
                                    img.resizable().scaledToFill()
                                } else {
                                    Color.white.opacity(0.12)
                                }
                            }
                            .frame(width: 40, height: 40)
                            .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                        }

                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.title)
                                .font(.subheadline.bold())
                                .foregroundStyle(.white)
                                .lineLimit(1)
                            Text(item.artists)
                                .font(.caption)
                                .foregroundStyle(.white.opacity(0.72))
                                .lineLimit(1)
                        }

                        Spacer(minLength: 8)

                        Button {
                            dismiss()
                        } label: {
                            Image(systemName: "arrow.down.right.and.arrow.up.left")
                                .font(.subheadline.weight(.bold))
                                .foregroundStyle(.white)
                                .frame(width: 36, height: 36)
                                .background(Color.white.opacity(0.16), in: Circle())
                        }
                        .buttonStyle(.plain)
                    }
                    .padding(.horizontal, 20)
                    .padding(.top, 10)
                    .padding(.bottom, 10)

                    // Compact quick-controls bar (Translate, Romanize, AA, Sync offset)
                    if let lyrics = player.details?.lyrics {
                        ScrollView(.horizontal, showsIndicators: false) {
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
                                            player.showLyricsTranslation ? Color.white : Color.white.opacity(0.15),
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
                                            player.showLyricsRomanization ? Color.white : Color.white.opacity(0.15),
                                            in: Capsule()
                                        )
                                }
                                .buttonStyle(.plain)

                                Button {
                                    showLyricsLook = true
                                } label: {
                                    Image(systemName: "textformat.size")
                                        .font(.caption.weight(.semibold))
                                        .foregroundStyle(.white)
                                        .padding(.horizontal, 11)
                                        .padding(.vertical, 6)
                                        .background(Color.white.opacity(0.15), in: Capsule())
                                }
                                .buttonStyle(.plain)

                                if lyrics.isSynced {
                                    HStack(spacing: 8) {
                                        Button("-0.2s") { player.adjustCurrentLyricOffset(by: -200) }
                                        Button(offsetMs == 0 ? "0.0s" : String(format: "%+.1fs", Double(offsetMs) / 1000.0)) {
                                            player.resetCurrentLyricOffset()
                                        }
                                        Button("+0.2s") { player.adjustCurrentLyricOffset(by: 200) }
                                    }
                                    .font(.caption2.weight(.semibold).monospacedDigit())
                                    .foregroundStyle(.white.opacity(0.88))
                                    .padding(.horizontal, 10)
                                    .padding(.vertical, 6)
                                    .background(Color.white.opacity(0.14), in: Capsule())
                                }
                            }
                            .padding(.horizontal, 20)
                        }
                        .padding(.bottom, 6)

                        // Fullscreen Lyrics Stage with soft top/bottom edge fade mask
                        Group {
                            if lyrics.isSynced {
                                ScrollViewReader { proxy in
                                    ScrollView(.vertical, showsIndicators: false) {
                                        LazyVStack(alignment: align, spacing: 22) {
                                            let active = lyrics.activeIndex(at: player.position, offsetMs: offsetMs)
                                            ForEach(Array(lyrics.lines.enumerated()), id: \.offset) { idx, line in
                                                let isActive = idx == active
                                                let isPast = active.map { idx < $0 } ?? false
                                                Button {
                                                    UIImpactFeedbackGenerator(style: .light).impactOccurred()
                                                    player.seek(to: line.timeSecs)
                                                } label: {
                                                    VStack(alignment: align, spacing: 6) {
                                                        Text(line.text)
                                                            .font(.system(
                                                                size: isActive ? activeSize : inactiveSize,
                                                                weight: isActive ? .heavy : .bold
                                                            ))
                                                            .foregroundStyle(.white.opacity(isActive ? 1.0 : (isPast ? 0.38 : 0.62)))
                                                            .shadow(
                                                                color: (isActive && player.activeThemePreset.lyricGlow) ? player.accent.opacity(0.8) : .clear,
                                                                radius: (isActive && player.activeThemePreset.lyricGlow) ? 14 : 0
                                                            )
                                                            .multilineTextAlignment(textAlign)
                                                            .frame(maxWidth: .infinity, alignment: player.lyricsCentered ? .center : .leading)

                                                        if player.showLyricsRomanization,
                                                           let roman = player.lyricsExtras?.roman[safe: idx] ?? nil,
                                                           !roman.isEmpty {
                                                            Text(roman)
                                                                .font(.subheadline.weight(.semibold))
                                                                .foregroundStyle(.white.opacity(isActive ? 0.88 : 0.48))
                                                                .padding(.horizontal, 10)
                                                                .padding(.vertical, 3)
                                                                .background(Color.white.opacity(isActive ? 0.16 : 0.08), in: Capsule())
                                                        }

                                                        if player.showLyricsTranslation,
                                                           let trans = player.lyricsExtras?.trans[safe: idx] ?? nil,
                                                           !trans.isEmpty {
                                                            Text(trans)
                                                                .font(.body.weight(.medium))
                                                                .foregroundStyle(.white.opacity(isActive ? 0.86 : 0.45))
                                                                .multilineTextAlignment(textAlign)
                                                                .frame(maxWidth: .infinity, alignment: player.lyricsCentered ? .center : .leading)
                                                        }
                                                    }
                                                    .scaleEffect(isActive ? 1.02 : 1.0, anchor: player.lyricsCentered ? .center : .leading)
                                                    .animation(.easeOut(duration: 0.22), value: isActive)
                                                }
                                                .buttonStyle(.plain)
                                                .id(idx)
                                            }
                                        }
                                        .padding(.horizontal, 24)
                                        .padding(.vertical, 96)
                                    }
                                    .onAppear {
                                        if let idx = lyrics.activeIndex(at: player.position, offsetMs: offsetMs) {
                                            proxy.scrollTo(idx, anchor: .center)
                                        }
                                    }
                                    .onChange(of: lyrics.activeIndex(at: player.position, offsetMs: offsetMs)) { newIdx in
                                        if let idx = newIdx {
                                            withAnimation(.easeInOut(duration: 0.28)) {
                                                proxy.scrollTo(idx, anchor: .center)
                                            }
                                        }
                                    }
                                }
                            } else {
                                ScrollView(.vertical, showsIndicators: false) {
                                    Text(lyrics.plain)
                                        .font(.system(size: inactiveSize, weight: .bold))
                                        .foregroundStyle(.white.opacity(0.92))
                                        .multilineTextAlignment(textAlign)
                                        .frame(maxWidth: .infinity, alignment: player.lyricsCentered ? .center : .leading)
                                        .padding(.horizontal, 24)
                                        .padding(.vertical, 48)
                                }
                            }
                        }
                        .mask(
                            LinearGradient(
                                stops: [
                                    .init(color: .clear, location: 0.0),
                                    .init(color: .black, location: 0.08),
                                    .init(color: .black, location: 0.90),
                                    .init(color: .clear, location: 1.0)
                                ],
                                startPoint: .top,
                                endPoint: .bottom
                            )
                        )
                    } else {
                        Spacer()
                        VStack(spacing: 10) {
                            Image(systemName: "quote.bubble")
                                .font(.largeTitle)
                                .foregroundStyle(.white.opacity(0.45))
                            Text(l10n.noLyrics)
                                .font(.headline)
                                .foregroundStyle(.white.opacity(0.7))
                        }
                        Spacer()
                    }

                    // Pinned minimal bottom transport dock (Spotify-style)
                    let shownPos = dragPosition ?? player.position
                    let maxDur = max(player.duration, 1)
                    VStack(spacing: 8) {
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
                        .foregroundStyle(.white.opacity(0.65))

                        let liked = player.isLiked(item.videoId)
                        HStack {
                            Button { player.toggleLikeCurrent() } label: {
                                Image(systemName: liked ? "heart.fill" : "heart")
                                    .font(.title3)
                                    .foregroundStyle(liked ? player.accent : .white.opacity(0.75))
                                    .frame(width: 44, height: 44)
                            }
                            .buttonStyle(.plain)

                            Spacer()

                            Button { player.previous() } label: {
                                Image(systemName: "backward.fill")
                                    .font(.title3)
                                    .foregroundStyle(.white)
                                    .frame(width: 44, height: 44)
                            }
                            .buttonStyle(.plain)

                            Spacer()

                            Button { player.togglePlayPause() } label: {
                                ZStack {
                                    Circle().fill(.white).frame(width: 58, height: 58)
                                    if player.isLoading {
                                        ProgressView().tint(.black)
                                    } else {
                                        Image(systemName: player.isPlaying ? "pause.fill" : "play.fill")
                                            .font(.system(size: 24, weight: .bold))
                                            .foregroundStyle(.black)
                                            .offset(x: player.isPlaying ? 0 : 2)
                                    }
                                }
                            }
                            .buttonStyle(.plain)

                            Spacer()

                            Button { player.next(automatic: false) } label: {
                                Image(systemName: "forward.fill")
                                    .font(.title3)
                                    .foregroundStyle(.white)
                                    .frame(width: 44, height: 44)
                            }
                            .buttonStyle(.plain)

                            Spacer()

                            Button { dismiss() } label: {
                                Image(systemName: "chevron.down")
                                    .font(.title3.weight(.semibold))
                                    .foregroundStyle(.white.opacity(0.8))
                                    .frame(width: 44, height: 44)
                            }
                            .buttonStyle(.plain)
                        }
                        .padding(.top, 2)
                    }
                    .padding(.horizontal, 24)
                    .padding(.top, 8)
                    .padding(.bottom, 16)
                }
            }
        }
        .sheet(isPresented: $showLyricsLook) {
            LyricsLookSheet()
                .environmentObject(player)
        }
    }
}

private extension Array {
    subscript(safe index: Int) -> Element? {
        indices.contains(index) ? self[index] : nil
    }
}

/// Stretches native `AVRoutePickerView`'s internal button across the entire AirPlay row
/// (at minimum non-zero alpha `0.02` so UIKit hit-tests anywhere on the row cleanly).
private struct AirPlayRowPicker: UIViewRepresentable {
    func makeUIView(context: Context) -> StretchedRoutePickerHost {
        StretchedRoutePickerHost()
    }

    func updateUIView(_ uiView: StretchedRoutePickerHost, context: Context) {}

    final class StretchedRoutePickerHost: UIView {
        private let picker = AVRoutePickerView()

        override init(frame: CGRect) {
            super.init(frame: frame)
            backgroundColor = .clear
            picker.prioritizesVideoDevices = false
            picker.alpha = 0.02
            addSubview(picker)
        }

        required init?(coder: NSCoder) { fatalError() }

        override func layoutSubviews() {
            super.layoutSubviews()
            picker.frame = bounds
            for sub in picker.subviews {
                sub.frame = picker.bounds
            }
        }
    }
}
