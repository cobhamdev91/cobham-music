import SwiftUI

/// Album, Artist, or Playlist detail page pushed from Home, Explore, or Search.
struct BrowsePageView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let seed: MusicItem

    @State private var page: BrowsePage?
    @State private var loading = false
    @State private var error: String?

    var body: some View {
        let l10n = player.l10n
        ScrollView {
            VStack(spacing: 18) {
                // Hero header
                VStack(spacing: 12) {
                    CoverArtwork(
                        urlString: seed.thumbnail,
                        size: 196,
                        cornerRadius: seed.kind == "Artist" ? 98 : 14,
                        isCircle: seed.kind == "Artist"
                    )
                    .shadow(color: .black.opacity(0.45), radius: 18, y: 10)

                    Text(page?.title.isEmpty == false ? page!.title : seed.title)
                        .font(.title2.bold())
                        .multilineTextAlignment(.center)
                        .lineLimit(3)
                        .padding(.horizontal, 20)

                    if !seed.artists.isEmpty {
                        Text(seed.artists)
                            .font(.subheadline)
                            .foregroundStyle(AppTheme.textSecondary)
                            .lineLimit(2)
                            .multilineTextAlignment(.center)
                            .padding(.horizontal, 24)
                    }

                    if let items = page?.items, items.contains(where: \.playable) {
                        HStack(spacing: 10) {
                            Button {
                                player.playList(items, startAt: 0, context: page?.title ?? seed.title)
                            } label: {
                                HStack(spacing: 8) {
                                    Image(systemName: "play.fill")
                                    Text(l10n.playAll).fontWeight(.semibold)
                                }
                                .foregroundStyle(.black)
                                .padding(.horizontal, 22)
                                .padding(.vertical, 11)
                                .background(Color.white, in: Capsule())
                            }
                            .buttonStyle(.plain)

                            Button {
                                player.downloadAll(items)
                            } label: {
                                HStack(spacing: 6) {
                                    Image(systemName: "arrow.down.circle")
                                    Text(l10n.downloadAll).fontWeight(.semibold)
                                }
                                .font(.subheadline)
                                .foregroundStyle(.white)
                                .padding(.horizontal, 16)
                                .padding(.vertical, 11)
                                .background(Color.white.opacity(0.14), in: Capsule())
                            }
                            .buttonStyle(.plain)
                        }
                        .padding(.top, 4)
                    }
                }
                .padding(.top, 8)
                .frame(maxWidth: .infinity)

                if loading && page == nil {
                    ProgressView().padding(.top, 40)
                } else if let error {
                    VStack(spacing: 10) {
                        Text(error)
                            .font(.footnote)
                            .foregroundStyle(AppTheme.accent)
                            .multilineTextAlignment(.center)
                        Button(l10n.retry) { Task { await load() } }
                            .buttonStyle(.bordered)
                    }
                    .padding()
                } else if let items = page?.items {
                    LazyVStack(spacing: 4) {
                        ForEach(Array(items.enumerated()), id: \.offset) { idx, item in
                            if item.playable {
                                MobileTrackRow(
                                    item: item,
                                    isCurrent: player.current?.videoId == item.videoId,
                                    isDownloaded: player.isDownloaded(item.videoId),
                                    onTap: {
                                        player.playList(items, startAt: idx, context: page?.title ?? seed.title)
                                    }
                                )
                            } else if !item.browseId.isEmpty {
                                NavigationLink(value: item) {
                                    MobileBrowseRow(item: item)
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                    .padding(.horizontal, 12)
                }
            }
            .padding(.bottom, 24)
        }
        .background(AmbientBackdrop(palette: player.ambientPalette, immersive: false))
        .navigationBarTitleDisplayMode(.inline)
        .task { await load() }
    }

    private func load() async {
        guard !seed.browseId.isEmpty else { return }
        loading = true
        error = nil
        do {
            page = try await CoreBridge.browse(
                browseId: seed.browseId,
                cookie: player.cookie,
                lang: player.language.hlCode
            )
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }
}

/// Reusable overflow-safe playable song row with trailing context menu.
struct MobileTrackRow: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let item: MusicItem
    let isCurrent: Bool
    let isDownloaded: Bool
    let onTap: () -> Void

    var body: some View {
        let l10n = player.l10n
        HStack(spacing: 12) {
            Button(action: onTap) {
                HStack(spacing: 12) {
                    CoverArtwork(urlString: item.thumbnail, size: 48, cornerRadius: 8)
                    VStack(alignment: .leading, spacing: 3) {
                        Text(item.title)
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(isCurrent ? AppTheme.accent : AppTheme.textPrimary)
                            .lineLimit(1)
                            .truncationMode(.tail)
                        HStack(spacing: 5) {
                            if isDownloaded {
                                Image(systemName: "arrow.down.circle.fill")
                                    .font(.caption2)
                                    .foregroundStyle(AppTheme.accent)
                            }
                            Text(item.artists.isEmpty ? item.subtitle : item.artists)
                                .font(.caption)
                                .foregroundStyle(AppTheme.textSecondary)
                                .lineLimit(1)
                                .truncationMode(.tail)
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .layoutPriority(1)
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)

            if !item.duration.isEmpty {
                Text(item.duration)
                    .font(.caption)
                    .foregroundStyle(AppTheme.textMuted)
                    .fixedSize(horizontal: true, vertical: false)
            }

            Menu {
                Button { player.playNext(item) } label: {
                    Label(l10n.playNext, systemImage: "text.line.first.and.arrowtriangle.forward")
                }
                Button { player.enqueue(item) } label: {
                    Label(l10n.addToQueue, systemImage: "text.append")
                }
                Button { player.toggleDownload(for: item) } label: {
                    Label(
                        isDownloaded ? l10n.removeDownload : l10n.downloadOffline,
                        systemImage: isDownloaded ? "trash" : "arrow.down.circle"
                    )
                }
            } label: {
                Image(systemName: "ellipsis")
                    .font(.subheadline)
                    .foregroundStyle(AppTheme.textSecondary)
                    .frame(width: 32, height: 36)
                    .contentShape(Rectangle())
            }
            .fixedSize(horizontal: true, vertical: false)
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(isCurrent ? Color.white.opacity(0.08) : Color.clear)
        )
    }
}

/// Reusable overflow-safe row for non-playable items (Album / Artist / Playlist).
struct MobileBrowseRow: View {
    let item: MusicItem

    var body: some View {
        HStack(spacing: 12) {
            CoverArtwork(
                urlString: item.thumbnail,
                size: 48,
                cornerRadius: item.kind == "Artist" ? 24 : 8,
                isCircle: item.kind == "Artist"
            )
            VStack(alignment: .leading, spacing: 3) {
                Text(item.title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(AppTheme.textPrimary)
                    .lineLimit(1)
                    .truncationMode(.tail)
                Text(item.artists.isEmpty ? item.subtitle : item.artists)
                    .font(.caption)
                    .foregroundStyle(AppTheme.textSecondary)
                    .lineLimit(1)
                    .truncationMode(.tail)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .layoutPriority(1)

            Image(systemName: "chevron.right")
                .font(.caption.weight(.semibold))
                .foregroundStyle(AppTheme.textMuted)
                .fixedSize(horizontal: true, vertical: false)
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .contentShape(Rectangle())
    }
}
