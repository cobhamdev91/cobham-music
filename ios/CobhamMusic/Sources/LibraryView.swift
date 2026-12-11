import SwiftUI

/// Personal YouTube Music Library tab: Account status, Liked Songs, Playlists, Saved Albums, and History.
struct LibraryView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    enum SectionTab: Hashable { case playlists, albums, history }
    @State private var section: SectionTab = .playlists
    @State private var showSignIn = false
    @State private var playlists: [MusicItem] = []
    @State private var albums: [MusicItem] = []
    @State private var history: [MusicItem] = []
    @State private var loading = false
    @State private var error: String?

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            Group {
                if !player.isSignedIn {
                    signedOutState(l10n: l10n)
                } else {
                    signedInBody(l10n: l10n)
                }
            }
            .background(AmbientBackdrop(palette: player.ambientPalette, immersive: false))
            .navigationTitle(l10n.tabLibrary)
            .navigationBarTitleDisplayMode(.large)
            .navigationDestination(for: MusicItem.self) { item in
                BrowsePageView(seed: item)
            }
            .sheet(isPresented: $showSignIn) {
                GoogleSignInSheet()
                    .environmentObject(player)
            }
        }
        .task {
            if player.isSignedIn {
                await loadLibrary(force: false)
            }
        }
        .onChange(of: player.cookie) { _ in
            if player.isSignedIn {
                Task { await loadLibrary(force: true) }
            } else {
                playlists = []
                albums = []
                history = []
            }
        }
    }

    private func signedOutState(l10n: L10n) -> some View {
        VStack(spacing: 16) {
            Image(systemName: "person.crop.circle.badge.plus")
                .font(.system(size: 52))
                .foregroundStyle(AppTheme.accent)
            Text(l10n.librarySignedOutTitle)
                .font(.title3.bold())
                .multilineTextAlignment(.center)
            Text(l10n.librarySignedOutBody)
                .font(.subheadline)
                .foregroundStyle(AppTheme.textSecondary)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 32)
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
                .background(AppTheme.accent, in: Capsule())
            }
            .buttonStyle(.plain)
            .padding(.top, 4)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private func signedInBody(l10n: L10n) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                // Account card + Liked Songs shortcut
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

                    NavigationLink(value: MusicItem(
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
                    )) {
                        HStack(spacing: 12) {
                            ZStack {
                                RoundedRectangle(cornerRadius: 10, style: .continuous)
                                    .fill(
                                        LinearGradient(
                                            colors: [AppTheme.accent, Color.purple.opacity(0.85)],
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
                }
                .padding(.horizontal, 16)

                Picker("", selection: $section) {
                    Text(l10n.filterPlaylists).tag(SectionTab.playlists)
                    Text(l10n.filterAlbums).tag(SectionTab.albums)
                    Text(l10n.libraryHistory).tag(SectionTab.history)
                }
                .pickerStyle(.segmented)
                .padding(.horizontal, 16)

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
                            .foregroundStyle(AppTheme.accent)
                            .multilineTextAlignment(.center)
                        Button(l10n.retry) { Task { await loadLibrary(force: true) } }
                            .buttonStyle(.bordered)
                    }
                    .frame(maxWidth: .infinity)
                    .padding(24)
                } else {
                    switch section {
                    case .playlists:
                        if playlists.isEmpty {
                            emptyHint(l10n.noResults)
                        } else {
                            LazyVStack(spacing: 4) {
                                ForEach(Array(playlists.enumerated()), id: \.offset) { _, pl in
                                    NavigationLink(value: pl) {
                                        MobileBrowseRow(item: pl)
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                            .padding(.horizontal, 12)
                        }
                    case .albums:
                        if albums.isEmpty {
                            emptyHint(l10n.noResults)
                        } else {
                            LazyVStack(spacing: 4) {
                                ForEach(Array(albums.enumerated()), id: \.offset) { _, alb in
                                    NavigationLink(value: alb) {
                                        MobileBrowseRow(item: alb)
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                            .padding(.horizontal, 12)
                        }
                    case .history:
                        if history.isEmpty {
                            emptyHint(l10n.noResults)
                        } else {
                            LazyVStack(spacing: 4) {
                                ForEach(Array(history.enumerated()), id: \.offset) { idx, item in
                                    MobileTrackRow(
                                        item: item,
                                        isCurrent: player.current?.videoId == item.videoId,
                                        isDownloaded: player.isDownloaded(item.videoId),
                                        onTap: {
                                            player.playList(history, startAt: idx, context: l10n.libraryHistory)
                                        }
                                    )
                                }
                            }
                            .padding(.horizontal, 12)
                        }
                    }
                }
            }
            .padding(.top, 6)
            .padding(.bottom, 24)
        }
        .refreshable { await loadLibrary(force: true) }
    }

    private var currentItemsEmpty: Bool {
        switch section {
        case .playlists: return playlists.isEmpty
        case .albums: return albums.isEmpty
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

    private func loadLibrary(force: Bool) async {
        guard player.isSignedIn else { return }
        if !force && (!playlists.isEmpty || !albums.isEmpty || !history.isEmpty) { return }
        loading = true
        error = nil
        let c = player.cookie
        let l = player.language.hlCode
        async let pls = try? CoreBridge.libraryPlaylists(cookie: c, lang: l)
        async let albs = try? CoreBridge.libraryAlbums(cookie: c, lang: l)
        async let hist = try? CoreBridge.history(cookie: c, lang: l)
        let (p, a, h) = await (pls, albs, hist)
        if let p { playlists = p }
        if let a { albums = a }
        if let h { history = h }
        if p == nil && a == nil && h == nil {
            error = player.l10n.libraryLoadFailed
        }
        loading = false
    }
}
