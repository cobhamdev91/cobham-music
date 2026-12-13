import SwiftUI
import UIKit

/// Docked floating Mini Player sitting cleanly above the mobile tab bar with zero overlap,
/// supporting horizontal left/right swipe gestures for next/previous track in the queue.
struct MiniPlayerBar: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let item: MusicItem
    let onExpand: () -> Void

    @State private var dragX: CGFloat = 0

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

            ZStack {
                if abs(dragX) > 16 {
                    HStack(spacing: 6) {
                        if dragX > 16 {
                            Image(systemName: "backward.fill")
                                .font(.caption.weight(.bold))
                                .foregroundStyle(.white.opacity(0.9))
                            if let peek = peekTrackLabel {
                                Text(peek)
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(.white.opacity(0.8))
                                    .lineLimit(1)
                            }
                            Spacer()
                        } else {
                            Spacer()
                            if let peek = peekTrackLabel {
                                Text(peek)
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(.white.opacity(0.8))
                                    .lineLimit(1)
                            }
                            Image(systemName: "forward.fill")
                                .font(.caption.weight(.bold))
                                .foregroundStyle(.white.opacity(0.9))
                        }
                    }
                    .padding(.horizontal, 14)
                    .transition(.opacity)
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
                .offset(x: dragX)
                .opacity(max(0.35, 1.0 - Double(abs(dragX)) / 170.0))
                .contentShape(Rectangle())
                .onTapGesture(perform: onExpand)
            }
            .clipped()
            .simultaneousGesture(
                DragGesture(minimumDistance: 18, coordinateSpace: .local)
                    .onChanged { value in
                        let dx = value.translation.width
                        let dy = value.translation.height
                        guard abs(dx) > abs(dy) * 1.15 else { return }
                        // Subtle damping on edge pulls
                        dragX = max(-96, min(96, dx * 0.65))
                    }
                    .onEnded { value in
                        let dx = value.translation.width
                        let dy = value.translation.height
                        let predicted = value.predictedEndTranslation.width
                        let horizontal = abs(dx) > abs(dy) * 1.1
                        if horizontal && (dx < -54 || predicted < -120) {
                            UIImpactFeedbackGenerator(style: .light).impactOccurred()
                            withAnimation(.easeOut(duration: 0.16)) { dragX = -110 }
                            player.next(automatic: false)
                            DispatchQueue.main.asyncAfter(deadline: .now() + 0.16) {
                                dragX = 0
                            }
                        } else if horizontal && (dx > 54 || predicted > 120) {
                            UIImpactFeedbackGenerator(style: .light).impactOccurred()
                            withAnimation(.easeOut(duration: 0.16)) { dragX = 110 }
                            player.previous(forceTrack: true)
                            DispatchQueue.main.asyncAfter(deadline: .now() + 0.16) {
                                dragX = 0
                            }
                        } else {
                            withAnimation(.spring(response: 0.28, dampingFraction: 0.8)) {
                                dragX = 0
                            }
                        }
                    }
            )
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
