import SwiftUI

/// Mobile Search tab with filter chips (Songs/Videos/Albums/Artists/Playlists) and zero text overflow.
struct SearchView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    @State private var query = ""
    @State private var filter: SearchFilterOption = .songs
    @State private var results: [MusicItem] = []
    @State private var hasSearched = false
    @State private var loading = false
    @State private var error: String?

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            VStack(spacing: 0) {
                // Filter chips bar
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        ForEach(SearchFilterOption.allCases) { opt in
                            let selected = opt == filter
                            Button {
                                filter = opt
                                if !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                                    Task { await runSearch() }
                                }
                            } label: {
                                Text(l10n.filterLabel(opt))
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(selected ? .black : .white)
                                    .lineLimit(1)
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
                    .padding(.vertical, 8)
                }

                // Results area
                ScrollView {
                    if loading {
                        ProgressView().padding(.top, 80)
                    } else if let error {
                        VStack(spacing: 10) {
                            Text(error)
                                .font(.footnote)
                                .foregroundStyle(AppTheme.accent)
                                .multilineTextAlignment(.center)
                            Button(l10n.retry) { Task { await runSearch() } }
                                .buttonStyle(.bordered)
                        }
                        .padding(24)
                    } else if results.isEmpty {
                        VStack(spacing: 12) {
                            Image(systemName: hasSearched ? "music.note.list" : "magnifyingglass")
                                .font(.system(size: 36))
                                .foregroundStyle(AppTheme.textMuted)
                            Text(hasSearched ? l10n.noResults : l10n.searchEmpty)
                                .font(.subheadline)
                                .foregroundStyle(AppTheme.textSecondary)
                                .multilineTextAlignment(.center)
                                .padding(.horizontal, 32)
                        }
                        .frame(maxWidth: .infinity)
                        .padding(.top, 90)
                    } else {
                        LazyVStack(spacing: 4) {
                            ForEach(Array(results.enumerated()), id: \.offset) { idx, item in
                                if item.playable {
                                    MobileTrackRow(
                                        item: item,
                                        isCurrent: player.current?.videoId == item.videoId,
                                        isDownloaded: player.isDownloaded(item.videoId),
                                        onTap: {
                                            player.playList(results, startAt: idx, context: query)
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
                        .padding(.bottom, 24)
                    }
                }
                .scrollDismissesKeyboard(.interactively)
            }
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.tabSearch)
            .navigationBarTitleDisplayMode(.large)
            .searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always), prompt: l10n.searchPrompt)
            .onSubmit(of: .search) {
                Task { await runSearch() }
            }
            .navigationDestination(for: MusicItem.self) { item in
                BrowsePageView(seed: item)
            }
        }
    }

    private func runSearch() async {
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        loading = true
        hasSearched = true
        error = nil
        do {
            results = try await CoreBridge.search(
                query: trimmed,
                filter: filter.rawValue,
                cookie: player.cookie,
                lang: player.language.hlCode
            )
        } catch {
            self.error = error.localizedDescription
            results = []
        }
        loading = false
    }
}
