import SwiftUI
import UIKit

/// Docked floating Mini Player sitting cleanly above the mobile tab bar with zero overlap,
/// supporting horizontal left/right swipe gestures for next/previous track in the queue.
struct MiniPlayerBar: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let item: MusicItem
    let onExpand: () -> Void

    private enum MiniDragAxis { case undecided, horizontal, vertical }

    @State private var dragX: CGFloat = 0
    @State private var dragAxis: MiniDragAxis = .undecided
    @State private var isAnimatingSwipe = false

    private var liveSubtitle: String {
        if let err = player.errorMessage, !err.isEmpty {
            return err
        }
        if player.miniPlayerLyrics,
           let lyrics = player.details?.lyrics,
           lyrics.isSynced,
           let idx = lyrics.activeIndex(at: player.position, offsetMs: player.lyricOffset(for: item.videoId)),
           !lyrics.lines[idx].text.isEmpty {
            return lyrics.lines[idx].text
        }
        return item.artists
    }

    private var progress: Double {
        guard player.duration > 0 else { return 0 }
        return min(max(player.position / player.duration, 0), 1)
    }

    private var peekTrackLabel: String? {
        if dragX < -16, let nextItem = player.peekNextItem {
            return nextItem.title
        }
        if dragX > 16, let prevItem = player.peekPreviousItem {
            return prevItem.title
        }
        return nil
    }

    var body: some View {
        VStack(spacing: 0) {
            // Razor-thin top progress line
            GeometryReader { geo in
                ZStack(alignment: .leading) {
                    Rectangle().fill(Color.white.opacity(0.12))
                    Rectangle()
                        .fill(player.accent)
                        .frame(width: geo.size.width * progress)
                }
            }
            .frame(height: 2.5)

            HStack(spacing: 11) {
                // Swipeable artwork + title/artist strip (playback buttons stay cleanly anchored)
                ZStack {
                    if abs(dragX) > 14, let peek = peekTrackLabel {
                        HStack(spacing: 6) {
                            if dragX > 14 {
                                Image(systemName: "backward.fill")
                                    .font(.caption.weight(.bold))
                                    .foregroundStyle(.white.opacity(0.85))
                                Text(peek)
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(.white.opacity(0.75))
                                    .lineLimit(1)
                                Spacer()
                            } else {
                                Spacer()
                                Text(peek)
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(.white.opacity(0.75))
                                    .lineLimit(1)
                                Image(systemName: "forward.fill")
                                    .font(.caption.weight(.bold))
                                    .foregroundStyle(.white.opacity(0.85))
                            }
                        }
                        .opacity(min(1.0, Double(abs(dragX) - 14) / 48.0))
                    }

                    HStack(spacing: 11) {
                        CoverArtwork(urlString: item.thumbnail, size: 42, cornerRadius: 8)

                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.title)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(.white)
                                .lineLimit(1)
                                .truncationMode(.tail)
                            Text(liveSubtitle)
                                .font(.caption)
                                .foregroundStyle(player.errorMessage == nil ? AppTheme.textSecondary : player.accent)
                                .lineLimit(1)
                                .truncationMode(.tail)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .layoutPriority(1)
                    }
                    .offset(x: dragX)
                    .opacity(max(0.15, 1.0 - Double(abs(dragX)) / 135.0))
                }
                .clipped()
                .contentShape(Rectangle())
                .onTapGesture(perform: onExpand)
                .simultaneousGesture(
                    DragGesture(minimumDistance: 12, coordinateSpace: .local)
                        .onChanged { value in
                            guard !isAnimatingSwipe else { return }
                            let dx = value.translation.width
                            let dy = value.translation.height
                            if dragAxis == .undecided {
                                if max(abs(dx), abs(dy)) < 8 { return }
                                dragAxis = abs(dx) > abs(dy) * 1.2 ? .horizontal : .vertical
                            }
                            guard dragAxis == .horizontal else { return }
                            let hasTarget = (dx < 0 && player.peekNextItem != nil) || (dx > 0 && player.peekPreviousItem != nil)
                            dragX = hasTarget
                                ? max(-110, min(110, dx * 0.78))
                                : max(-42, min(42, dx * 0.25))
                        }
                        .onEnded { value in
                            let lockedHorizontal = dragAxis == .horizontal
                            dragAxis = .undecided
                            guard !isAnimatingSwipe, lockedHorizontal else {
                                if !isAnimatingSwipe && dragX != 0 {
                                    withAnimation(.spring(response: 0.28, dampingFraction: 0.84)) { dragX = 0 }
                                }
                                return
                            }
                            let dx = value.translation.width
                            let predicted = value.predictedEndTranslation.width
                            if player.peekNextItem != nil && (dx < -48 || predicted < -110) {
                                isAnimatingSwipe = true
                                UIImpactFeedbackGenerator(style: .light).impactOccurred()
                                withAnimation(.easeOut(duration: 0.14)) { dragX = -140 }
                                DispatchQueue.main.asyncAfter(deadline: .now() + 0.14) {
                                    var tx = Transaction(animation: nil)
                                    tx.disablesAnimations = true
                                    withTransaction(tx) {
                                        player.next(automatic: false)
                                        dragX = 92
                                    }
                                    withAnimation(.spring(response: 0.28, dampingFraction: 0.86)) {
                                        dragX = 0
                                    }
                                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.22) {
                                        isAnimatingSwipe = false
                                    }
                                }
                            } else if player.peekPreviousItem != nil && (dx > 48 || predicted > 110) {
                                isAnimatingSwipe = true
                                UIImpactFeedbackGenerator(style: .light).impactOccurred()
                                withAnimation(.easeOut(duration: 0.14)) { dragX = 140 }
                                DispatchQueue.main.asyncAfter(deadline: .now() + 0.14) {
                                    var tx = Transaction(animation: nil)
                                    tx.disablesAnimations = true
                                    withTransaction(tx) {
                                        player.previous(forceTrack: true)
                                        dragX = -92
                                    }
                                    withAnimation(.spring(response: 0.28, dampingFraction: 0.86)) {
                                        dragX = 0
                                    }
                                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.22) {
                                        isAnimatingSwipe = false
                                    }
                                }
                            } else {
                                withAnimation(.spring(response: 0.28, dampingFraction: 0.82)) {
                                    dragX = 0
                                }
                            }
                        }
                )

                HStack(spacing: 6) {
                    if player.errorMessage != nil && !player.isLoading {
                        Button { player.retryCurrent() } label: {
                            Image(systemName: "arrow.clockwise")
                                .font(.body.weight(.semibold))
                                .foregroundStyle(player.accent)
                                .frame(width: 34, height: 34)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                    } else if player.isLoading {
                        ProgressView()
                            .tint(.white)
                            .frame(width: 34, height: 34)
                    } else {
                        Button { player.togglePlayPause() } label: {
                            Image(systemName: player.isPlaying ? "pause.fill" : "play.fill")
                                .font(.title3)
                                .foregroundStyle(.white)
                                .frame(width: 34, height: 34)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                    }

                    Button { player.next(automatic: false) } label: {
                        Image(systemName: "forward.fill")
                            .font(.body)
                            .foregroundStyle(.white.opacity(0.9))
                            .frame(width: 32, height: 34)
                            .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
                .fixedSize(horizontal: true, vertical: false)
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
        }
        .background(
            ZStack {
                AppTheme.surface
                player.ambientPalette.primary.opacity(0.45)
            }
        )
        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(AppTheme.subtleBorder, lineWidth: 1)
        )
        .padding(.horizontal, 10)
        .padding(.vertical, 6)
    }
}
