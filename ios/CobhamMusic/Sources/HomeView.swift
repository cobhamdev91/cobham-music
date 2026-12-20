import SwiftUI

/// Mobile Home & Explore discovery feed with mood chips, Moods & Genres hub, paged Quick Picks, and media carousels.
struct HomeView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    enum Mode { case home, explore }
    enum Route: Hashable { case moods }

    let mode: Mode
    @State private var homeFeed: MusicFeed?
    @State private var exploreFeed: MusicFeed?
    @State private var loading = false
    @State private var error: String?

    private var activeFeed: MusicFeed? {
        mode == .home ? homeFeed : exploreFeed
    }

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            GeometryReader { geo in
                ScrollView {
                    VStack(alignment: .leading, spacing: 18) {
                        HStack(spacing: 10) {
                            if mode == .home {
                                HStack(spacing: 10) {
                                    CobhamBrandLogo(
                                        option: player.selectedAppIcon,
                                        occasionId: player.activeLogoOccasionId,
                                        size: 32,
                                        cornerRadius: 8
                                    )
                                    Text(l10n.appTitle)
                                        .font(.title2.bold())
                                        .lineLimit(1)
                                }
                            } else {
                                Text(l10n.tabExplore)
                                    .font(.largeTitle.bold())
                                    .lineLimit(1)
                            }
                            Spacer()
                        }
                        .padding(.horizontal, 16)
                        .padding(.top, 8)

                        // Seasonal, holiday, or personal birthday greeting banner
                        if mode == .home,
                           player.shouldShowOccasionBanner,
                           let occ = player.activeOccasion {
                            SeasonalGreetingBanner(
                                occasion: occ,
                                lunar: player.activeOccasionResult?.lunar,
                                locale: l10n.locale,
                                onDismiss: { player.dismissOccasionBanner() }
                            )
                            .padding(.horizontal, 16)
                        }

                        // Mood filter chips (Home) + quick Moods & Genres link (Explore)
                        if mode == .home, let chips = activeFeed?.chips, !chips.isEmpty {
                            ScrollView(.horizontal, showsIndicators: false) {
                                HStack(spacing: 8) {
                                    ForEach(Array(chips.enumerated()), id: \.offset) { _, chip in
                                        Button {
                                            Task {
                                                await loadHome(moodParams: chip.selected ? "" : chip.params)
                                            }
                                        } label: {
                                            Text(chip.title)
                                                .font(.caption.weight(.semibold))
                                                .foregroundStyle(chip.selected ? .black : .white)
                                                .lineLimit(1)
                                                .padding(.horizontal, 14)
                                                .padding(.vertical, 8)
                                                .background(
                                                    RoundedRectangle(cornerRadius: 10, style: .continuous)
                                                        .fill(chip.selected ? Color.white : Color.white.opacity(0.12))
                                                )
                                        }
                                        .buttonStyle(.plain)
                                    }
                                }
                                .padding(.horizontal, 16)
                            }
                        } else if mode == .explore {
                            NavigationLink(value: Route.moods) {
                                HStack(spacing: 10) {
                                    Image(systemName: "square.grid.2x2.fill")
                                        .foregroundStyle(player.accent)
                                    Text(l10n.moodsGenresTitle)
                                        .font(.subheadline.weight(.semibold))
                                        .foregroundStyle(.white)
                                    Spacer()
                                    Image(systemName: "chevron.right")
                                        .font(.caption.weight(.semibold))
                                        .foregroundStyle(AppTheme.textMuted)
                                }
                                .padding(.horizontal, 14)
                                .padding(.vertical, 12)
                                .background(AppTheme.card, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                            }
                            .buttonStyle(.plain)
                            .padding(.horizontal, 16)
                        }

                        if loading && activeFeed == nil {
                            HStack {
                                Spacer()
                                ProgressView().padding(.top, 80)
                                Spacer()
                            }
                        } else if let error, activeFeed == nil {
                            VStack(spacing: 12) {
                                Text(error)
                                    .font(.footnote)
                                    .foregroundStyle(player.accent)
                                    .multilineTextAlignment(.center)
                                Button(l10n.retry) { Task { await loadActive(force: true) } }
                                    .buttonStyle(.bordered)
                            }
                            .frame(maxWidth: .infinity)
                            .padding(24)
                        } else if let feed = activeFeed {
                            LazyVStack(alignment: .leading, spacing: 24) {
                                ForEach(Array(feed.shelves.enumerated()), id: \.offset) { _, shelf in
                                    shelfSection(shelf: shelf, viewportWidth: geo.size.width, l10n: l10n)
                                }
                            }
                        }
                    }
                    .padding(.bottom, 24)
                }
                .refreshable { await loadActive(force: true) }
            }
            .background(AmbientBackdrop(palette: player.ambientPalette, immersive: false, showGlow: player.ambientGlowEnabled))
            .navigationBarHidden(true)
            .navigationDestination(for: MusicItem.self) { item in
                BrowsePageView(seed: item)
            }
            .navigationDestination(for: Route.self) { route in
                switch route {
                case .moods:
                    MoodsBrowserView()
                }
            }
        }
        .task { await loadActive(force: false) }
        .onChange(of: player.language) { _ in
            Task { await loadActive(force: true) }
        }
        .onChange(of: player.contentCountry) { _ in
            homeFeed = nil
            exploreFeed = nil
            Task { await loadActive(force: true) }
        }
        .onChange(of: player.cookie) { _ in
            homeFeed = nil
            exploreFeed = nil
            Task { await loadActive(force: true) }
        }
    }

    @ViewBuilder
    private func shelfSection(shelf: MusicShelf, viewportWidth: CGFloat, l10n: L10n) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(alignment: .center, spacing: 10) {
                Text(shelf.title)
                    .font(.title3.bold())
                    .lineLimit(1)
                    .truncationMode(.tail)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .layoutPriority(1)

                if shelf.style == "Songs", shelf.items.contains(where: \.playable) {
                    Button {
                        player.playList(shelf.items, startAt: 0, context: shelf.title)
                    } label: {
                        Text(l10n.playAll)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.white)
                            .padding(.horizontal, 12)
                            .padding(.vertical, 6)
                            .background(Capsule().fill(Color.white.opacity(0.12)))
                    }
                    .buttonStyle(.plain)
                    .fixedSize(horizontal: true, vertical: false)
                }
            }
            .padding(.horizontal, 16)

            if shelf.style == "Songs" {
                let colWidth = min(max(viewportWidth - 48, 250), 330)
                let colCount = Int(ceil(Double(shelf.items.count) / 3.0))
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(alignment: .top, spacing: 12) {
                        ForEach(0..<colCount, id: \.self) { col in
                            let start = col * 3
                            let end = min(start + 3, shelf.items.count)
                            VStack(spacing: 4) {
                                ForEach(start..<end, id: \.self) { idx in
                                    let item = shelf.items[idx]
                                    MobileTrackRow(
                                        item: item,
                                        isCurrent: player.current?.videoId == item.videoId,
                                        isDownloaded: player.isDownloaded(item.videoId),
                                        onTap: {
                                            player.playList(shelf.items, startAt: idx, context: shelf.title)
                                        }
                                    )
                                }
                            }
                            .frame(width: colWidth)
                        }
                    }
                    .padding(.horizontal, 16)
                }
            } else {
                let cardW: CGFloat = min(148, max(124, viewportWidth * 0.36))
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(alignment: .top, spacing: 14) {
                        ForEach(Array(shelf.items.enumerated()), id: \.offset) { idx, item in
                            if item.playable {
                                Button {
                                    player.playList(shelf.items, startAt: idx, context: shelf.title)
                                } label: {
                                    mediaCard(item: item, width: cardW)
                                }
                                .buttonStyle(.plain)
                            } else if !item.browseId.isEmpty {
                                NavigationLink(value: item) {
                                    mediaCard(item: item, width: cardW)
                                }
                                .buttonStyle(.plain)
                            } else {
                                mediaCard(item: item, width: cardW)
                            }
                        }
                    }
                    .padding(.horizontal, 16)
                }
            }
        }
    }

    private func mediaCard(item: MusicItem, width: CGFloat) -> some View {
        let isArtist = item.kind == "Artist"
        return VStack(alignment: isArtist ? .center : .leading, spacing: 7) {
            CoverArtwork(
                urlString: item.thumbnail,
                size: width,
                cornerRadius: isArtist ? width / 2 : 12,
                isCircle: isArtist
            )
            Text(item.title)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(AppTheme.textPrimary)
                .lineLimit(1)
                .truncationMode(.tail)
            if !(item.artists.isEmpty && item.subtitle.isEmpty) {
                Text(item.artists.isEmpty ? item.subtitle : item.artists)
                    .font(.caption)
                    .foregroundStyle(AppTheme.textSecondary)
                    .lineLimit(1)
                    .truncationMode(.tail)
            }
        }
        .frame(width: width, alignment: isArtist ? .center : .leading)
    }

    private func loadActive(force: Bool) async {
        if mode == .home {
            if force || homeFeed == nil {
                await loadHome(moodParams: "")
            }
        } else if force || exploreFeed == nil {
            loading = true
            error = nil
            do {
                exploreFeed = try await CoreBridge.explore(cookie: player.cookie, lang: player.language.hlCode, gl: player.glCode)
            } catch {
                self.error = error.localizedDescription
            }
            loading = false
        }
    }

    private func loadHome(moodParams: String) async {
        loading = true
        error = nil
        do {
            homeFeed = try await CoreBridge.home(
                cookie: player.cookie,
                lang: player.language.hlCode,
                gl: player.glCode,
                moodParams: moodParams
            )
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }
}
