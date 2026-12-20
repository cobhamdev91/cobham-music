import SwiftUI

/// Mobile Search tab with live autocomplete suggestions, recent search history, and filter chips.
struct SearchView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    @State private var query = ""
    @State private var filter: SearchFilterOption = .songs
    @State private var results: [MusicItem] = []
    @State private var suggestions: [String] = []
    @State private var recentQueries: [String] =
        UserDefaults.standard.stringArray(forKey: "recent_searches") ?? []
    @State private var hasSearched = false
    @State private var loading = false
    @State private var error: String?
    @State private var suggestTask: Task<Void, Never>?

    var body: some View {
        let l10n = player.l10n
        NavigationView {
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

                // Results / live suggestions / recent searches area
                ScrollView {
                    if !suggestions.isEmpty && !loading && !hasSearched {
                        LazyVStack(alignment: .leading, spacing: 2) {
                            ForEach(suggestions, id: \.self) { text in
                                Button {
                                    query = text
                                    suggestions = []
                                    Task { await runSearch() }
                                } label: {
                                    HStack(spacing: 12) {
                                        Image(systemName: "magnifyingglass")
                                            .font(.caption)
                                            .foregroundStyle(AppTheme.textMuted)
                                        Text(text)
                                            .font(.subheadline)
                                            .foregroundStyle(AppTheme.textPrimary)
                                            .lineLimit(1)
                                        Spacer()
                                        Image(systemName: "arrow.up.left")
                                            .font(.caption2)
                                            .foregroundStyle(AppTheme.textMuted)
                                    }
                                    .padding(.horizontal, 16)
                                    .padding(.vertical, 11)
                                    .contentShape(Rectangle())
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    } else if loading {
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
                        if !hasSearched && !recentQueries.isEmpty {
                            VStack(alignment: .leading, spacing: 8) {
                                HStack {
                                    Text(l10n.recentSearches)
                                        .font(.subheadline.weight(.semibold))
                                        .foregroundStyle(AppTheme.textSecondary)
                                    Spacer()
                                    Button(l10n.clearHistory) {
                                        recentQueries = []
                                        UserDefaults.standard.removeObject(forKey: "recent_searches")
                                    }
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.accent)
                                }
                                .padding(.horizontal, 16)
                                .padding(.top, 12)

                                ForEach(recentQueries, id: \.self) { item in
                                    Button {
                                        query = item
                                        Task { await runSearch() }
                                    } label: {
                                        HStack(spacing: 12) {
                                            Image(systemName: "clock.arrow.circlepath")
                                                .font(.caption)
                                                .foregroundStyle(AppTheme.textMuted)
                                            Text(item)
                                                .font(.subheadline)
                                                .foregroundStyle(AppTheme.textPrimary)
                                                .lineLimit(1)
                                            Spacer()
                                        }
                                        .padding(.horizontal, 16)
                                        .padding(.vertical, 9)
                                        .contentShape(Rectangle())
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                        } else {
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
                        }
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
                        .padding(.bottom, 24)
                    }
                }
                .compatScrollDismissesKeyboard()
            }
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.tabSearch)
            .navigationBarTitleDisplayMode(.large)
            .searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always), prompt: l10n.searchPrompt)
            .onChange(of: query) { newText in
                let trimmed = newText.trimmingCharacters(in: .whitespacesAndNewlines)
                suggestTask?.cancel()
                if trimmed.isEmpty {
                    suggestions = []
                    hasSearched = false
                    results = []
                    return
                }
                hasSearched = false
                let c = player.cookie
                let l = player.language.hlCode
                suggestTask = Task {
                    try? await Task.sleep(nanoseconds: 250_000_000)
                    guard !Task.isCancelled else { return }
                    if let list = try? await CoreBridge.searchSuggestions(query: trimmed, cookie: c, lang: l),
                       !Task.isCancelled {
                        suggestions = list
                    }
                }
            }
            .onSubmit(of: .search) {
                suggestions = []
                Task { await runSearch() }
            }
        }
        .navigationViewStyle(.stack)
    }

    private func recordSearch(_ term: String) {
        recentQueries.removeAll { $0.caseInsensitiveCompare(term) == .orderedSame }
        recentQueries.insert(term, at: 0)
        if recentQueries.count > 10 {
            recentQueries = Array(recentQueries.prefix(10))
        }
        UserDefaults.standard.set(recentQueries, forKey: "recent_searches")
    }

    private func runSearch() async {
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        recordSearch(trimmed)
        loading = true
        hasSearched = true
        suggestions = []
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
