import SwiftUI

/// Personal YouTube Music Library tab: Liked Songs, Playlists (+ creation), Albums, Artists, Podcasts, Uploads & History.
struct LibraryView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    var isSelected: Bool = true

    enum SectionTab: Hashable, CaseIterable {
        case playlists, albums, artists, podcasts, uploads, history
    }

    @State private var section: SectionTab = .playlists
    @State private var needsRefresh = false
    @State private var showSignIn = false
    @State private var showCreatePlaylist = false
    @State private var newPlaylistTitle = ""
    @State private var creatingPlaylist = false

    @State private var playlists: [MusicItem] = []
    @State private var albums: [MusicItem] = []
    @State private var artists: [MusicItem] = []
    @State private var podcasts: [MusicItem] = []
    @State private var uploads: [MusicItem] = []
    @State private var history: [MusicItem] = []
    @State private var loading = false
    @State private var error: String?

    var body: some View {
        let l10n = player.l10n
        NavigationView {
            Group {
                if !player.isSignedIn {
                    signedOutState(l10n: l10n)
                } else {
                    signedInBody(l10n: l10n)
                }
            }
            .background(AmbientBackdrop(palette: player.ambientPalette, immersive: false, showGlow: player.ambientGlowEnabled))
            .navigationTitle(l10n.tabLibrary)
            .navigationBarTitleDisplayMode(.large)
            .toolbar {
                if player.isSignedIn {
                    ToolbarItem(placement: .primaryAction) {
                        Button {
                            newPlaylistTitle = ""
                            showCreatePlaylist = true
                        } label: {
                            Image(systemName: "plus")
                                .foregroundStyle(player.accent)
                        }
                    }
                }
            }
            .sheet(isPresented: $showCreatePlaylist) {
                NavigationView {
                    Form {
                        Section {
                            TextField(l10n.playlistTitleLabel, text: $newPlaylistTitle)
                        }
                        .listRowBackground(AppTheme.surface)
                    }
                    .compatHiddenScrollBackground()
                    .background(AppTheme.obsidian.ignoresSafeArea())
                    .navigationTitle(l10n.newPlaylistLabel)
                    .navigationBarTitleDisplayMode(.inline)
                    .toolbar {
                        ToolbarItem(placement: .cancellationAction) {
                            Button(l10n.cancel) { showCreatePlaylist = false }
                        }
                        ToolbarItem(placement: .confirmationAction) {
                            Button(l10n.saveLabel) {
                                showCreatePlaylist = false
                                Task { await createPlaylist() }
                            }
                            .disabled(newPlaylistTitle.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        }
                    }
                }
                .navigationViewStyle(.stack)
            }
            .sheet(isPresented: $showSignIn) {
                GoogleSignInSheet()
                    .environmentObject(player)
            }
        }
        .navigationViewStyle(.stack)
        .task {
            if player.isSignedIn {
                await loadLibrary(force: false)
            }
        }
        .onChange(of: player.libraryRevision) { _ in
            guard player.isSignedIn else { return }
            needsRefresh = true
            Task { await loadLibrary(force: true, quiet: !currentItemsEmpty) }
        }
        .onChange(of: isSelected) { selected in
            guard selected, player.isSignedIn else { return }
            if needsRefresh || playlists.isEmpty {
                Task { await loadLibrary(force: true, quiet: !currentItemsEmpty) }
            }
        }
        .onChange(of: player.cookie) { _ in
            if player.isSignedIn {
                Task { await loadLibrary(force: true) }
            } else {
                needsRefresh = false
                playlists = []
                albums = []
                artists = []
                podcasts = []
                uploads = []
                history = []
            }
        }
    }

    private func signedOutState(l10n: L10n) -> some View {
        ScrollView {
            VStack(spacing: 18) {
                downloadsEntryCard(l10n: l10n)
                    .padding(.horizontal, 16)
                    .padding(.top, 8)

                VStack(spacing: 14) {
                    Image(systemName: "person.crop.circle.badge.plus")
                        .font(.system(size: 50))
                        .foregroundStyle(player.accent)
                    Text(l10n.librarySignedOutTitle)
                        .font(.title3.bold())
                        .multilineTextAlignment(.center)
                    Text(l10n.librarySignedOutBody)
                        .font(.subheadline)
                        .foregroundStyle(AppTheme.textSecondary)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 28)
                    Button {
                        showSignIn = true
                    } label: {
                        HStack(spacing: 8) {
                            Image(systemName: "person.fill.checkmark")
                            Text(l10n.signInWithGoogle).fontWeight(.semibold)
                        }
                        .foregroundStyle(.white)
                        .padding(.horizontal, 24)
                        .padding(.vertical, 12)
                        .background(player.accent, in: Capsule())
                    }
                    .buttonStyle(.plain)
                    .padding(.top, 4)
                }
                .padding(.top, 28)
            }
            .padding(.bottom, 28)
        }
    }

    private func downloadsEntryCard(l10n: L10n) -> some View {
        NavigationLink {
            DownloadsView()
        } label: {
            HStack(spacing: 12) {
                ZStack {
                    RoundedRectangle(cornerRadius: 10, style: .continuous)
                        .fill(
                            LinearGradient(
                                colors: [Color(red: 0.16, green: 0.78, blue: 0.56), Color(red: 0.12, green: 0.48, blue: 0.85)],
                                startPoint: .topLeading,
                                endPoint: .bottomTrailing
                            )
                        )
                        .frame(width: 48, height: 48)
                    Image(systemName: "arrow.down.circle.fill")
                        .font(.title3)
                        .foregroundStyle(.white)
                }
                VStack(alignment: .leading, spacing: 2) {
                    Text(l10n.tabDownloads)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(AppTheme.textPrimary)
                    Text("\(player.downloads.count) • \(ByteCountFormatter.string(fromByteCount: Int64(player.totalDownloadBytes), countStyle: .file))")
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                Image(systemName: "chevron.right")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(AppTheme.textMuted)
            }
            .padding(10)
            .background(AppTheme.card, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
        }
        .buttonStyle(.plain)
    }

    private func sectionLabel(_ tab: SectionTab, l10n: L10n) -> String {
        switch tab {
        case .playlists: return l10n.filterPlaylists
        case .albums: return l10n.filterAlbums
        case .artists: return l10n.filterArtists
        case .podcasts: return l10n.filterPodcasts
        case .uploads: return l10n.filterUploads
        case .history: return l10n.libraryHistory
        }
    }

    private func signedInBody(l10n: L10n) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                VStack(spacing: 10) {
                    if let acc = player.account {
                        HStack(spacing: 12) {
                            CoverArtwork(urlString: acc.avatar, size: 44, cornerRadius: 22, isCircle: true)
                            VStack(alignment: .leading, spacing: 2) {
                                Text(acc.name)
                                    .font(.headline)
                                    .lineLimit(1)
                                if !acc.handle.isEmpty {
                                    Text(acc.handle)
                                        .font(.caption)
                                        .foregroundStyle(AppTheme.textSecondary)
                                        .lineLimit(1)
                                }
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                        }
                        .padding(12)
                        .background(AppTheme.card, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                    }

                    NavigationLink {
                        BrowsePageView(seed: MusicItem(
                            kind: "Playlist",
                            title: l10n.likedSongsTitle,
                            artists: "",
                            artistId: "",
                            album: "",
                            duration: "",
                            subtitle: "",
                            thumbnail: "",
                            videoId: "",
                            browseId: "VLLM"
                        ))
                    } label: {
                        HStack(spacing: 12) {
                            ZStack {
                                RoundedRectangle(cornerRadius: 10, style: .continuous)
                                    .fill(
                                        LinearGradient(
                                            colors: [player.accent, Color.purple.opacity(0.85)],
                                            startPoint: .topLeading,
                                            endPoint: .bottomTrailing
                                        )
                                    )
                                    .frame(width: 48, height: 48)
                                Image(systemName: "heart.fill")
                                    .font(.title3)
                                    .foregroundStyle(.white)
                            }
                            VStack(alignment: .leading, spacing: 2) {
                                Text(l10n.likedSongsTitle)
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(AppTheme.textPrimary)
                                Text(l10n.likedSongsSubtitle)
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.textSecondary)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                            Image(systemName: "chevron.right")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(AppTheme.textMuted)
                        }
                        .padding(10)
                        .background(AppTheme.card, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                    }
                    .buttonStyle(.plain)

                    downloadsEntryCard(l10n: l10n)
                }
                .padding(.horizontal, 16)

                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        ForEach(SectionTab.allCases, id: \.self) { tab in
                            let selected = section == tab
                            Button {
                                section = tab
                            } label: {
                                Text(sectionLabel(tab, l10n: l10n))
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(selected ? .black : .white)
                                    .padding(.horizontal, 14)
                                    .padding(.vertical, 8)
                                    .background(
                                        RoundedRectangle(cornerRadius: 10, style: .continuous)
                                            .fill(selected ? Color.white : Color.white.opacity(0.12))
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.horizontal, 16)
                }

                if loading && currentItemsEmpty {
                    HStack {
                        Spacer()
                        ProgressView().padding(.top, 50)
                        Spacer()
                    }
                } else if let error, currentItemsEmpty {
                    VStack(spacing: 10) {
                        Text(error)
                            .font(.footnote)
                            .foregroundStyle(player.accent)
                            .multilineTextAlignment(.center)
                        Button(l10n.retry) { Task { await loadLibrary(force: true) } }
                            .buttonStyle(.bordered)
                    }
                    .frame(maxWidth: .infinity)
                    .padding(24)
                } else {
                    switch section {
                    case .playlists:
                        browseList(playlists, emptyMsg: l10n.noResults)
                    case .albums:
                        browseList(albums, emptyMsg: l10n.noResults)
                    case .artists:
                        browseList(artists, emptyMsg: l10n.noResults)
                    case .podcasts:
                        browseList(podcasts, emptyMsg: l10n.noResults)
                    case .uploads:
                        trackList(uploads, context: l10n.filterUploads, emptyMsg: l10n.noResults)
                    case .history:
                        trackList(history, context: l10n.libraryHistory, emptyMsg: l10n.noResults)
                    }
                }
            }
            .padding(.top, 6)
            .padding(.bottom, 24)
        }
        .refreshable { await loadLibrary(force: true) }
    }

    @ViewBuilder
    private func browseList(_ items: [MusicItem], emptyMsg: String) -> some View {
        if items.isEmpty {
            emptyHint(emptyMsg)
        } else {
            LazyVStack(spacing: 4) {
                ForEach(Array(items.enumerated()), id: \.offset) { _, it in
                    NavigationLink {
                        BrowsePageView(seed: it)
                    } label: {
                        MobileBrowseRow(item: it)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.horizontal, 12)
        }
    }

    @ViewBuilder
    private func trackList(_ tracks: [MusicItem], context: String, emptyMsg: String) -> some View {
        if tracks.isEmpty {
            emptyHint(emptyMsg)
        } else {
            LazyVStack(spacing: 4) {
                ForEach(Array(tracks.enumerated()), id: \.offset) { idx, item in
                    MobileTrackRow(
                        item: item,
                        isCurrent: player.current?.videoId == item.videoId,
                        isDownloaded: player.isDownloaded(item.videoId),
                        onTap: { player.playList(tracks, startAt: idx, context: context) }
                    )
                }
            }
            .padding(.horizontal, 12)
        }
    }

    private var currentItemsEmpty: Bool {
        switch section {
        case .playlists: return playlists.isEmpty
        case .albums: return albums.isEmpty
        case .artists: return artists.isEmpty
        case .podcasts: return podcasts.isEmpty
        case .uploads: return uploads.isEmpty
        case .history: return history.isEmpty
        }
    }

    private func emptyHint(_ text: String) -> some View {
        Text(text)
            .font(.subheadline)
            .foregroundStyle(AppTheme.textSecondary)
            .frame(maxWidth: .infinity)
            .padding(.top, 40)
    }

    private func createPlaylist() async {
        let title = newPlaylistTitle.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !title.isEmpty, !creatingPlaylist else { return }
        creatingPlaylist = true
        defer { creatingPlaylist = false }
        if let newId = try? await CoreBridge.createPlaylist(title: title, cookie: player.cookie, lang: player.language.hlCode) {
            player.notifyLibraryChanged()
            await loadLibrary(force: true, quiet: true)
            let bareNew = newId.hasPrefix("VL") ? String(newId.dropFirst(2)) : newId
            if !bareNew.isEmpty && !playlists.contains(where: {
                let b = $0.browseId.hasPrefix("VL") ? String($0.browseId.dropFirst(2)) : $0.browseId
                return b == bareNew
            }) {
                let browse = newId.hasPrefix("VL") ? newId : "VL" + newId
                playlists.insert(MusicItem(
                    kind: "Playlist",
                    title: title,
                    artists: "",
                    artistId: "",
                    album: "",
                    duration: "",
                    subtitle: "",
                    thumbnail: "",
                    videoId: "",
                    browseId: browse
                ), at: 0)
            }
        }
    }

    private func loadLibrary(force: Bool, quiet: Bool = false) async {
        guard player.isSignedIn else { return }
        if !force && (!playlists.isEmpty || !albums.isEmpty || !artists.isEmpty || !podcasts.isEmpty || !uploads.isEmpty || !history.isEmpty) { return }
        if !quiet {
            loading = true
        }
        error = nil
        let c = player.cookie
        let l = player.language.hlCode
        async let pls = try? CoreBridge.libraryPlaylists(cookie: c, lang: l)
        async let albs = try? CoreBridge.libraryAlbums(cookie: c, lang: l)
        async let arts = try? CoreBridge.libraryArtists(cookie: c, lang: l)
        async let pods = try? CoreBridge.libraryPodcasts(cookie: c, lang: l)
        async let ups = try? CoreBridge.uploads(cookie: c, lang: l)
        async let hist = try? CoreBridge.history(cookie: c, lang: l)
        let (p, a, ar, po, up, h) = await (pls, albs, arts, pods, ups, hist)
        if let p { playlists = p }
        if let a { albums = a }
        if let ar { artists = ar }
        if let po { podcasts = po }
        if let up { uploads = up }
        if let h { history = h }
        if p != nil || a != nil || ar != nil || po != nil || up != nil || h != nil {
            needsRefresh = false
        } else {
            error = player.l10n.libraryLoadFailed
        }
        loading = false
    }
}
