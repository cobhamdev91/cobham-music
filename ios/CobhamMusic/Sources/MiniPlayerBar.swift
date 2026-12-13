import SwiftUI

/// Docked floating Mini Player sitting cleanly above the mobile tab bar with zero overlap.
struct MiniPlayerBar: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let item: MusicItem
    let onExpand: () -> Void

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
            .contentShape(Rectangle())
            .onTapGesture(perform: onExpand)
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
