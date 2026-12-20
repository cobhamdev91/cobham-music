import SwiftUI

/// Album, Artist, Podcast, or Playlist detail page with Save/Subscribe/Keep-Downloaded/Playlist management.
struct BrowsePageView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss
    let seed: MusicItem

    @State private var page: BrowsePage?
    @State private var artistPage: ArtistPage?
    @State private var subscribed: Bool = false
    @State private var collectionSaved: Bool = false
    @State private var showEditPlaylist = false
    @State private var showDeleteConfirm = false
    @State private var editTitle = ""
    @State private var editDesc = ""
    @State private var loading = false
    @State private var error: String?

    private var isArtist: Bool {
        seed.kind == "Artist" || seed.browseId.hasPrefix("UC")
    }

    private var isUserPlaylist: Bool {
        player.isSignedIn && (seed.browseId.hasPrefix("VLPL") || seed.browseId.hasPrefix("PL"))
    }

    var body: some View {
        let l10n = player.l10n
        ScrollView {
            if isArtist, let art = artistPage {
                artistBody(art, l10n: l10n)
            } else {
                collectionBody(l10n: l10n)
            }
        }
        .background(AmbientBackdrop(palette: player.ambientPalette, immersive: false, showGlow: player.ambientGlowEnabled))
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            if isUserPlaylist {
                ToolbarItem(placement: .primaryAction) {
                    Menu {
                        Button {
                            editTitle = page?.title ?? seed.title
                            editDesc = ""
                            showEditPlaylist = true
                        } label: {
                            Label(l10n.editPlaylistLabel, systemImage: "pencil")
                        }
                        Button(role: .destructive) {
                            showDeleteConfirm = true
                        } label: {
                            Label(l10n.deletePlaylistLabel, systemImage: "trash")
                        }
                    } label: {
                        Image(systemName: "ellipsis.circle")
                            .foregroundStyle(.white)
                    }
                }
            }
        }
        .sheet(isPresented: $showEditPlaylist) {
            NavigationView {
                Form {
                    Section {
                        TextField(l10n.playlistTitleLabel, text: $editTitle)
                        TextField(l10n.playlistDescLabel, text: $editDesc)
                    }
                    .listRowBackground(AppTheme.surface)
                }
                .compatHiddenScrollBackground()
                .background(AppTheme.obsidian.ignoresSafeArea())
                .navigationTitle(l10n.editPlaylistLabel)
                .navigationBarTitleDisplayMode(.inline)
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) {
                        Button(l10n.cancel) { showEditPlaylist = false }
                    }
                    ToolbarItem(placement: .confirmationAction) {
                        Button(l10n.saveLabel) {
                            showEditPlaylist = false
                            Task { await savePlaylistEdits() }
                        }
                        .disabled(editTitle.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    }
                }
            }
            .navigationViewStyle(.stack)
        }
        .alert(l10n.deletePlaylistLabel, isPresented: $showDeleteConfirm) {
            Button(l10n.cancel, role: .cancel) {}
            Button(l10n.deleteLabel, role: .destructive) { Task { await deleteThisPlaylist() } }
        } message: {
            Text(l10n.deletePlaylistConfirm)
        }
        .task { await load() }
    }

    @ViewBuilder
    private func collectionBody(l10n: L10n) -> some View {
        let title = page?.title.isEmpty == false ? page!.title : seed.title
        VStack(spacing: 18) {
            VStack(spacing: 12) {
                CoverArtwork(
                    urlString: seed.thumbnail,
                    size: 196,
                    cornerRadius: isArtist ? 98 : 14,
                    isCircle: isArtist
                )
                .shadow(color: .black.opacity(0.45), radius: 18, y: 10)

                Text(title)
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
                    VStack(spacing: 10) {
                        HStack(spacing: 10) {
                            Button {
                                player.playList(items, startAt: 0, context: title)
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
                                player.downloadAll(items, folderId: seed.browseId, folderName: title)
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

                        HStack(spacing: 10) {
                            if player.isSignedIn && seed.browseId != "VLLM" {
                                Button {
                                    Task { await toggleSaveCollection() }
                                } label: {
                                    HStack(spacing: 6) {
                                        Image(systemName: collectionSaved ? "bookmark.fill" : "bookmark")
                                        Text(collectionSaved ? l10n.savedInLibraryLabel : l10n.saveToLibraryLabel)
                                    }
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(collectionSaved ? .black : .white)
                                    .padding(.horizontal, 12)
                                    .padding(.vertical, 7)
                                    .background(collectionSaved ? Color.white : Color.white.opacity(0.12), in: Capsule())
                                }
                                .buttonStyle(.plain)
                            }

                            let kept = player.isKeptCollection(seed.browseId)
                            Button {
                                player.toggleKeepCollection(browseId: seed.browseId, title: title, currentItems: items)
                            } label: {
                                HStack(spacing: 6) {
                                    Image(systemName: kept ? "pin.fill" : "pin")
                                    Text(l10n.keepDownloadedLabel)
                                }
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(kept ? .black : .white)
                                .padding(.horizontal, 12)
                                .padding(.vertical, 7)
                                .background(kept ? Color.white : Color.white.opacity(0.12), in: Capsule())
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.top, 4)
                }
            }
            .padding(.top, 8)
            .frame(maxWidth: .infinity)

            if loading && page == nil && artistPage == nil {
                ProgressView().padding(.top, 40)
            } else if let error {
                VStack(spacing: 10) {
                    Text(error)
                        .font(.footnote)
                        .foregroundStyle(player.accent)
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
                                folderId: seed.browseId,
                                folderName: title,
                                onTap: {
                                    player.playList(items, startAt: idx, context: title)
                                },
                                onRemoveFromPlaylist: isUserPlaylist ? {
                                    Task { await removeTrack(item) }
                                } : nil
                            )
                        } else if !item.browseId.isEmpty {
                            NavigationLink {
                                BrowsePageView(seed: item)
                            } label: {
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

    private func artistBody(_ art: ArtistPage, l10n: L10n) -> some View {
        VStack(alignment: .leading, spacing: 18) {
            VStack(spacing: 10) {
                CoverArtwork(
                    urlString: art.banner.isEmpty ? seed.thumbnail : art.banner,
                    size: 180,
                    cornerRadius: 90,
                    isCircle: true
                )
                .shadow(color: .black.opacity(0.45), radius: 18, y: 10)

                Text(art.name.isEmpty ? seed.title : art.name)
                    .font(.title.bold())
                    .multilineTextAlignment(.center)

                let stats = [art.monthlyAudience, art.subscribers.isEmpty ? "" : "\(art.subscribers) \(l10n.subscribersLabel)"]
                    .filter { !$0.isEmpty }
                    .joined(separator: " · ")
                if !stats.isEmpty {
                    Text(stats)
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }

                HStack(spacing: 10) {
                    if !art.topSongs.isEmpty {
                        Button {
                            player.playList(art.topSongs, startAt: 0, context: art.name)
                        } label: {
                            HStack(spacing: 6) {
                                Image(systemName: "play.fill")
                                Text(l10n.playAll).fontWeight(.semibold)
                            }
                            .foregroundStyle(.black)
                            .padding(.horizontal, 20)
                            .padding(.vertical, 10)
                            .background(Color.white, in: Capsule())
                        }
                        .buttonStyle(.plain)

                        Button {
                            player.shuffle = true
                            player.playList(art.topSongs, startAt: 0, context: art.name)
                        } label: {
                            HStack(spacing: 6) {
                                Image(systemName: "shuffle")
                                Text(l10n.shuffleLabel).fontWeight(.semibold)
                            }
                            .font(.subheadline)
                            .foregroundStyle(.white)
                            .padding(.horizontal, 16)
                            .padding(.vertical, 10)
                            .background(Color.white.opacity(0.14), in: Capsule())
                        }
                        .buttonStyle(.plain)
                    }

                    if player.isSignedIn {
                        Button {
                            Task { await toggleSubscribe(channelId: art.artistId) }
                        } label: {
                            HStack(spacing: 6) {
                                Image(systemName: subscribed ? "checkmark" : "bell")
                                Text(subscribed ? l10n.subscribedLabel : l10n.subscribeLabel)
                                    .fontWeight(.semibold)
                            }
                            .font(.subheadline)
                            .foregroundStyle(subscribed ? .black : .white)
                            .padding(.horizontal, 16)
                            .padding(.vertical, 10)
                            .background(subscribed ? Color.white : player.accent, in: Capsule())
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.top, 4)
            }
            .frame(maxWidth: .infinity)
            .padding(.top, 8)

            if !art.topSongs.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Text(l10n.artistTopSongs)
                        .font(.headline.bold())
                        .padding(.horizontal, 16)
                    ForEach(Array(art.topSongs.prefix(10).enumerated()), id: \.offset) { idx, item in
                        MobileTrackRow(
                            item: item,
                            isCurrent: player.current?.videoId == item.videoId,
                            isDownloaded: player.isDownloaded(item.videoId),
                            onTap: {
                                player.playList(art.topSongs, startAt: idx, context: art.name)
                            }
                        )
                        .padding(.horizontal, 12)
                    }
                }
            }

            ForEach(art.shelves) { shelf in
                if !shelf.items.isEmpty {
                    VStack(alignment: .leading, spacing: 10) {
                        Text(shelf.title)
                            .font(.headline.bold())
                            .padding(.horizontal, 16)
                        ScrollView(.horizontal, showsIndicators: false) {
                            LazyHStack(spacing: 14) {
                                ForEach(shelf.items) { item in
                                    if item.playable {
                                        Button {
                                            player.playList([item], startAt: 0, context: item.title)
                                        } label: {
                                            artistShelfCard(item: item)
                                        }
                                        .buttonStyle(.plain)
                                    } else {
                                        NavigationLink {
                                            BrowsePageView(seed: item)
                                        } label: {
                                            artistShelfCard(item: item)
                                        }
                                        .buttonStyle(.plain)
                                    }
                                }
                            }
                            .padding(.horizontal, 16)
                        }
                    }
                }
            }

            if !art.description.isEmpty {
                VStack(alignment: .leading, spacing: 8) {
                    Text(l10n.aboutArtist)
                        .font(.headline.bold())
                    Text(art.description)
                        .font(.subheadline)
                        .foregroundStyle(AppTheme.textSecondary)
                }
                .padding(14)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(AppTheme.surface, in: RoundedRectangle(cornerRadius: 12))
                .padding(.horizontal, 16)
            }
        }
        .padding(.bottom, 24)
    }

    private func artistShelfCard(item: MusicItem) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            CoverArtwork(
                urlString: item.thumbnail,
                size: 136,
                cornerRadius: item.kind == "Artist" ? 68 : 10,
                isCircle: item.kind == "Artist"
            )
            Text(item.title)
                .font(.caption.weight(.semibold))
                .foregroundStyle(AppTheme.textPrimary)
                .lineLimit(1)
            Text(item.subtitle.isEmpty ? item.artists : item.subtitle)
                .font(.caption2)
                .foregroundStyle(AppTheme.textSecondary)
                .lineLimit(1)
        }
        .frame(width: 136)
    }

    private func load() async {
        guard !seed.browseId.isEmpty else { return }
        loading = true
        error = nil
        do {
            if isArtist {
                let res = try await CoreBridge.artistPage(
                    artistId: seed.browseId,
                    cookie: player.cookie,
                    lang: player.language.hlCode
                )
                artistPage = res
                subscribed = res.subscribed
            } else {
                let res = try await CoreBridge.browse(
                    browseId: seed.browseId,
                    cookie: player.cookie,
                    lang: player.language.hlCode
                )
                page = res
                if player.isKeptCollection(seed.browseId) {
                    player.downloadAll(res.items, folderId: seed.browseId, folderName: res.title.isEmpty ? seed.title : res.title)
                }
            }
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }

    private func toggleSubscribe(channelId: String) async {
        let next = !subscribed
        subscribed = next
        do {
            _ = try await CoreBridge.setSubscribed(channelId: channelId, subscribe: next, cookie: player.cookie, lang: player.language.hlCode)
            player.notifyLibraryChanged()
        } catch {
            subscribed = !next
        }
    }

    private func toggleSaveCollection() async {
        let targetId = page?.saveId.isEmpty == false ? page!.saveId : seed.browseId
        let next = !collectionSaved
        collectionSaved = next
        do {
            _ = try await CoreBridge.saveCollection(browseId: targetId, save: next, cookie: player.cookie, lang: player.language.hlCode)
            player.notifyLibraryChanged()
        } catch {
            collectionSaved = !next
        }
    }

    private func savePlaylistEdits() async {
        let trimmed = editTitle.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        if (try? await CoreBridge.editPlaylist(playlistId: seed.browseId, title: trimmed, description: editDesc, cookie: player.cookie, lang: player.language.hlCode)) != nil {
            player.notifyLibraryChanged()
            await load()
        }
    }

    private func deleteThisPlaylist() async {
        if (try? await CoreBridge.deletePlaylist(playlistId: seed.browseId, cookie: player.cookie, lang: player.language.hlCode)) != nil {
            player.notifyLibraryChanged()
            dismiss()
        }
    }

    private func removeTrack(_ item: MusicItem) async {
        if (try? await CoreBridge.removeFromPlaylist(playlistId: seed.browseId, videoId: item.videoId, setVideoId: item.setVideoId, cookie: player.cookie, lang: player.language.hlCode)) != nil {
            player.notifyLibraryChanged()
            await load()
        }
    }
}

/// Reusable overflow-safe playable song row with trailing context menu (Play next, Queue, Playlist, Download).
struct MobileTrackRow: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let item: MusicItem
    let isCurrent: Bool
    let isDownloaded: Bool
    var folderId: String? = nil
    var folderName: String? = nil
    let onTap: () -> Void
    var onRemoveFromPlaylist: (() -> Void)? = nil

    @State private var showAddToPlaylist = false

    var body: some View {
        let l10n = player.l10n
        HStack(spacing: 12) {
            Button(action: onTap) {
                HStack(spacing: 12) {
                    CoverArtwork(urlString: item.thumbnail, size: 48, cornerRadius: 8)
                    VStack(alignment: .leading, spacing: 3) {
                        Text(item.title)
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(isCurrent ? player.accent : AppTheme.textPrimary)
                            .lineLimit(1)
                            .truncationMode(.tail)
                        HStack(spacing: 5) {
                            if isDownloaded {
                                Image(systemName: "arrow.down.circle.fill")
                                    .font(.caption2)
                                    .foregroundStyle(player.accent)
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
                if player.isSignedIn {
                    Button { showAddToPlaylist = true } label: {
                        Label(l10n.addToPlaylistLabel, systemImage: "text.badge.plus")
                    }
                }
                Button {
                    player.toggleDownload(for: item, folderId: folderId, folderName: folderName)
                } label: {
                    Label(
                        isDownloaded ? l10n.removeDownload : l10n.downloadOffline,
                        systemImage: isDownloaded ? "trash" : "arrow.down.circle"
                    )
                }
                if let onRemoveFromPlaylist {
                    Button(role: .destructive, action: onRemoveFromPlaylist) {
                        Label(l10n.removeFromPlaylistLabel, systemImage: "minus.circle")
                    }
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
        .sheet(isPresented: $showAddToPlaylist) {
            AddToPlaylistSheet(item: item)
                .environmentObject(player)
        }
    }
}

/// Reusable overflow-safe row for non-playable items (Album / Artist / Playlist / Podcast).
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
