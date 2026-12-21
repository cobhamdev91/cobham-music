import SwiftUI

/// Offline Downloads library tab with folder filtering, search, concurrent download progress, Play all, and deletion.
struct DownloadsView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        DownloadsContentView(progress: player.downloadProgress)
    }
}

private struct DownloadsContentView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @ObservedObject var progress: DownloadProgressStore
    @State private var selectedFolder: String? = nil
    @State private var filterText = ""

    private var folderNames: [String] {
        var seen = Set<String>()
        var out: [String] = []
        for d in player.downloads {
            if let f = d.folderName, !f.isEmpty, seen.insert(f).inserted {
                out.append(f)
            }
        }
        return out
    }

    private var visibleDownloads: [DownloadedItem] {
        let byFolder: [DownloadedItem]
        if let selectedFolder {
            byFolder = player.downloads.filter { $0.folderName == selectedFolder }
        } else {
            byFolder = player.downloads
        }
        let q = filterText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !q.isEmpty else { return byFolder }
        return byFolder.filter {
            $0.item.title.lowercased().contains(q) || $0.item.artists.lowercased().contains(q)
        }
    }

    var body: some View {
        let l10n = player.l10n
        Group {
            if progress.activeDownloads.isEmpty && player.downloads.isEmpty {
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
                        if !progress.activeDownloads.isEmpty {
                            Section(l10n.downloadingTitle) {
                                ForEach(progress.activeDownloads) { dl in
                                    VStack(alignment: .leading, spacing: 8) {
                                        HStack(spacing: 12) {
                                            CoverArtwork(urlString: dl.item.thumbnail, size: 44, cornerRadius: 8)
                                            VStack(alignment: .leading, spacing: 2) {
                                                Text(dl.item.title)
                                                    .font(.subheadline.weight(.semibold))
                                                    .foregroundStyle(AppTheme.textPrimary)
                                                    .lineLimit(1)
                                                Text(dl.item.artists)
                                                    .font(.caption)
                                                    .foregroundStyle(AppTheme.textSecondary)
                                                    .lineLimit(1)
                                            }
                                            .frame(maxWidth: .infinity, alignment: .leading)
                                            .layoutPriority(1)

                                            if dl.error != nil {
                                                Button {
                                                    player.retryDownload(item: dl.item, folderId: dl.folderId, folderName: dl.folderName)
                                                } label: {
                                                    Image(systemName: "arrow.clockwise")
                                                        .foregroundStyle(player.accent)
                                                }
                                                .buttonStyle(.plain)
                                            }
                                            Button {
                                                player.cancelDownload(videoId: dl.item.videoId)
                                            } label: {
                                                Image(systemName: "xmark.circle.fill")
                                                    .foregroundStyle(AppTheme.textMuted)
                                            }
                                            .buttonStyle(.plain)
                                        }

                                        if let err = dl.error {
                                            Text(err)
                                                .font(.caption2)
                                                .foregroundStyle(player.accent)
                                                .lineLimit(2)
                                        } else if let frac = dl.fraction, let total = dl.totalBytes {
                                            ProgressView(value: frac)
                                                .tint(player.accent)
                                            HStack {
                                                Text("\(Int(frac * 100))%")
                                                Spacer()
                                                Text(
                                                    "\(ByteCountFormatter.string(fromByteCount: Int64(dl.bytesReceived), countStyle: .file)) / \(ByteCountFormatter.string(fromByteCount: Int64(total), countStyle: .file))"
                                                )
                                            }
                                            .font(.caption2.monospacedDigit())
                                            .foregroundStyle(AppTheme.textMuted)
                                        } else {
                                            ProgressView()
                                                .progressViewStyle(.linear)
                                                .tint(player.accent)
                                        }
                                    }
                                    .padding(.vertical, 4)
                                    .listRowBackground(AppTheme.surface)
                                }
                            }
                        }

                        if !player.downloads.isEmpty {
                            if !folderNames.isEmpty {
                                Section {
                                    ScrollView(.horizontal, showsIndicators: false) {
                                        HStack(spacing: 8) {
                                            folderChip(title: l10n.allDownloadsFolder, selected: selectedFolder == nil) {
                                                selectedFolder = nil
                                            }
                                            ForEach(folderNames, id: \.self) { folder in
                                                folderChip(title: folder, selected: selectedFolder == folder) {
                                                    selectedFolder = folder
                                                }
                                            }
                                        }
                                        .padding(.vertical, 2)
                                    }
                                }
                                .listRowBackground(Color.clear)
                            }

                            Section {
                                let subsetBytes = visibleDownloads.reduce(0) { $0 + $1.sizeBytes }
                                HStack(spacing: 12) {
                                    VStack(alignment: .leading, spacing: 4) {
                                        Text(
                                            l10n.downloadsSummary(
                                                count: visibleDownloads.count,
                                                formattedSize: ByteCountFormatter.string(
                                                    fromByteCount: Int64(subsetBytes),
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

                                    if !visibleDownloads.isEmpty {
                                        Button {
                                            player.playList(
                                                visibleDownloads.map(\.item),
                                                startAt: 0,
                                                context: selectedFolder ?? l10n.downloadsTitle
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
                                }
                                .listRowBackground(AppTheme.surface)
                            }

                            Section {
                                ForEach(Array(visibleDownloads.enumerated()), id: \.element.id) { idx, entry in
                                    Button {
                                        player.playList(
                                            visibleDownloads.map(\.item),
                                            startAt: idx,
                                            context: selectedFolder ?? l10n.downloadsTitle
                                        )
                                    } label: {
                                        HStack(spacing: 12) {
                                            CoverArtwork(urlString: entry.item.thumbnail, size: 46, cornerRadius: 8)
                                            VStack(alignment: .leading, spacing: 3) {
                                                Text(entry.item.title)
                                                    .font(.subheadline.weight(.semibold))
                                                    .foregroundStyle(
                                                        player.current?.videoId == entry.item.videoId
                                                            ? player.accent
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

                                            Text(ByteCountFormatter.string(fromByteCount: Int64(entry.sizeBytes), countStyle: .file))
                                                .font(.caption2.monospacedDigit())
                                                .foregroundStyle(AppTheme.textMuted)
                                                .fixedSize(horizontal: true, vertical: false)
                                        }
                                    }
                                    .buttonStyle(.plain)
                                    .listRowBackground(AppTheme.surface)
                                }
                                .onDelete { offsets in
                                    let ids = offsets.map { visibleDownloads[$0].item.videoId }
                                    for id in ids {
                                        player.removeDownload(videoId: id)
                                    }
                                }
                            }
                        }
                    }
                    .listStyle(.insetGrouped)
                    .scrollContentBackground(.hidden)
                    .searchable(text: $filterText, prompt: l10n.searchDownloadsPrompt)
                }
            }
        .background(AppTheme.obsidian.ignoresSafeArea())
        .navigationTitle(l10n.downloadsTitle)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            if let selectedFolder {
                ToolbarItem(placement: .primaryAction) {
                    Button(role: .destructive) {
                        player.removeFolderDownloads(folderName: selectedFolder)
                        self.selectedFolder = nil
                    } label: {
                        Image(systemName: "trash")
                            .foregroundStyle(player.accent)
                    }
                }
            }
        }
    }

    private func folderChip(title: String, selected: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title)
                .font(.caption.weight(.semibold))
                .foregroundStyle(selected ? .black : .white)
                .lineLimit(1)
                .padding(.horizontal, 12)
                .padding(.vertical, 6)
                .background(Capsule().fill(selected ? Color.white : Color.white.opacity(0.12)))
        }
        .buttonStyle(.plain)
    }
}
