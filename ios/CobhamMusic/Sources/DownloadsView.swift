import SwiftUI

/// Offline Downloads library tab with storage summary, Play all, and swipe-to-delete.
struct DownloadsView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            Group {
                if player.downloads.isEmpty {
                    VStack(spacing: 14) {
                        Image(systemName: "arrow.down.circle")
                            .font(.system(size: 46))
                            .foregroundStyle(AppTheme.textMuted)
                        Text(l10n.downloadsEmptyTitle)
                            .font(.headline)
                        Text(l10n.downloadsEmptyBody)
                            .font(.subheadline)
                            .foregroundStyle(AppTheme.textSecondary)
                            .multilineTextAlignment(.center)
                            .padding(.horizontal, 36)
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else {
                    List {
                        // Summary + Play All header
                        Section {
                            HStack(spacing: 12) {
                                VStack(alignment: .leading, spacing: 4) {
                                    Text(
                                        l10n.downloadsSummary(
                                            count: player.downloads.count,
                                            formattedSize: ByteCountFormatter.string(
                                                fromByteCount: Int64(player.totalDownloadBytes),
                                                countStyle: .file
                                            )
                                        )
                                    )
                                    .font(.subheadline.weight(.medium))
                                    .foregroundStyle(AppTheme.textSecondary)
                                    .lineLimit(2)
                                }
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .layoutPriority(1)

                                Button {
                                    player.playList(
                                        player.downloads.map(\.item),
                                        startAt: 0,
                                        context: l10n.downloadsTitle
                                    )
                                } label: {
                                    HStack(spacing: 6) {
                                        Image(systemName: "play.fill")
                                        Text(l10n.playAll).fontWeight(.semibold)
                                    }
                                    .font(.caption)
                                    .foregroundStyle(.black)
                                    .padding(.horizontal, 14)
                                    .padding(.vertical, 8)
                                    .background(Color.white, in: Capsule())
                                }
                                .buttonStyle(.plain)
                                .fixedSize(horizontal: true, vertical: false)
                            }
                            .listRowBackground(AppTheme.surface)
                        }

                        Section {
                            ForEach(Array(player.downloads.enumerated()), id: \.element.id) { idx, entry in
                                Button {
                                    player.playList(
                                        player.downloads.map(\.item),
                                        startAt: idx,
                                        context: l10n.downloadsTitle
                                    )
                                } label: {
                                    HStack(spacing: 12) {
                                        CoverArtwork(urlString: entry.item.thumbnail, size: 46, cornerRadius: 8)
                                        VStack(alignment: .leading, spacing: 3) {
                                            Text(entry.item.title)
                                                .font(.subheadline.weight(.semibold))
                                                .foregroundStyle(
                                                    player.current?.videoId == entry.item.videoId
                                                        ? AppTheme.accent
                                                        : AppTheme.textPrimary
                                                )
                                                .lineLimit(1)
                                                .truncationMode(.tail)
                                            Text(entry.item.artists)
                                                .font(.caption)
                                                .foregroundStyle(AppTheme.textSecondary)
                                                .lineLimit(1)
                                                .truncationMode(.tail)
                                        }
                                        .frame(maxWidth: .infinity, alignment: .leading)
                                        .layoutPriority(1)

                                        Text(
                                            ByteCountFormatter.string(
                                                fromByteCount: Int64(entry.sizeBytes),
                                                countStyle: .file
                                            )
                                        )
                                        .font(.caption2)
                                        .foregroundStyle(AppTheme.textMuted)
                                        .fixedSize(horizontal: true, vertical: false)
                                    }
                                }
                                .listRowBackground(Color.clear)
                            }
                            .onDelete { offsets in
                                for idx in offsets {
                                    player.removeDownload(videoId: player.downloads[idx].item.videoId)
                                }
                            }
                        }
                    }
                    .listStyle(.insetGrouped)
                    .scrollContentBackground(.hidden)
                }
            }
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.downloadsTitle)
        }
    }
}
