import SwiftUI

struct ContentView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var showNowPlaying = false

    var body: some View {
        ZStack(alignment: .bottom) {
            TabView {
                HomeTabView()
                    .tabItem { Label("Home", systemImage: "house.fill") }
                SearchTabView()
                    .tabItem { Label("Search", systemImage: "magnifyingglass") }
                DownloadsTabView()
                    .tabItem { Label("Downloads", systemImage: "arrow.down.circle.fill") }
                SettingsTabView()
                    .tabItem { Label("Settings", systemImage: "gearshape.fill") }
            }

            if let cur = player.current {
                MiniPlayerBar(item: cur)
                    .padding(.horizontal, 10)
                    .padding(.bottom, 54)
                    .onTapGesture { showNowPlaying = true }
            }
        }
        .sheet(isPresented: $showNowPlaying) {
            NowPlayingSheet()
                .environmentObject(player)
        }
    }
}

private struct HomeTabView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var feed: MusicFeed?
    @State private var loading = false

    var body: some View {
        NavigationStack {
            ScrollView {
                if loading && feed == nil {
                    ProgressView().padding(.top, 80)
                } else if let feed {
                    LazyVStack(alignment: .leading, spacing: 22) {
                        ForEach(feed.shelves) { shelf in
                            VStack(alignment: .leading, spacing: 10) {
                                Text(shelf.title)
                                    .font(.title3.bold())
                                    .padding(.horizontal)
                                ScrollView(.horizontal, showsIndicators: false) {
                                    HStack(spacing: 14) {
                                        ForEach(Array(shelf.items.enumerated()), id: \.element.id) { idx, item in
                                            Button {
                                                if item.playable {
                                                    player.playList(shelf.items, startAt: idx)
                                                }
                                            } label: {
                                                VStack(alignment: .leading, spacing: 6) {
                                                    AsyncImage(url: URL(string: item.thumbnail)) { img in
                                                        img.resizable().scaledToFill()
                                                    } placeholder: {
                                                        Color.white.opacity(0.08)
                                                    }
                                                    .frame(width: 144, height: 144)
                                                    .clipShape(RoundedRectangle(cornerRadius: 10))
                                                    Text(item.title)
                                                        .font(.subheadline.weight(.semibold))
                                                        .foregroundStyle(.primary)
                                                        .lineLimit(1)
                                                    Text(item.artists)
                                                        .font(.caption)
                                                        .foregroundStyle(.secondary)
                                                        .lineLimit(1)
                                                }
                                                .frame(width: 144)
                                            }
                                            .buttonStyle(.plain)
                                        }
                                    }
                                    .padding(.horizontal)
                                }
                            }
                        }
                    }
                    .padding(.bottom, 90)
                }
            }
            .navigationTitle("Cobham Music")
            .task {
                guard feed == nil else { return }
                loading = true
                feed = try? await CoreBridge.home()
                loading = false
            }
        }
    }
}

private struct SearchTabView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var query = ""
    @State private var results: [MusicItem] = []
    @State private var loading = false

    var body: some View {
        NavigationStack {
            List {
                ForEach(Array(results.enumerated()), id: \.element.id) { idx, item in
                    Button {
                        player.playList(results, startAt: idx)
                    } label: {
                        HStack(spacing: 12) {
                            AsyncImage(url: URL(string: item.thumbnail)) { img in
                                img.resizable().scaledToFill()
                            } placeholder: {
                                Color.white.opacity(0.08)
                            }
                            .frame(width: 48, height: 48)
                            .clipShape(RoundedRectangle(cornerRadius: 6))
                            VStack(alignment: .leading, spacing: 2) {
                                Text(item.title).font(.body.weight(.medium)).lineLimit(1)
                                Text(item.artists).font(.caption).foregroundStyle(.secondary).lineLimit(1)
                            }
                            Spacer()
                            Text(item.duration).font(.caption).foregroundStyle(.secondary)
                        }
                    }
                }
            }
            .listStyle(.plain)
            .navigationTitle("Search")
            .searchable(text: $query, prompt: "Songs, artists, albums")
            .onSubmit(of: .search) {
                let q = query.trimmingCharacters(in: .whitespacesAndNewlines)
                guard !q.isEmpty else { return }
                loading = true
                Task {
                    results = (try? await CoreBridge.search(query: q)) ?? []
                    loading = false
                }
            }
            .overlay {
                if loading { ProgressView() }
            }
        }
    }
}

private struct DownloadsTabView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        NavigationStack {
            List {
                ForEach(Array(player.downloads.enumerated()), id: \.element.id) { idx, entry in
                    Button {
                        player.playList(player.downloads.map(\.item), startAt: idx)
                    } label: {
                        HStack(spacing: 12) {
                            AsyncImage(url: URL(string: entry.item.thumbnail)) { img in
                                img.resizable().scaledToFill()
                            } placeholder: {
                                Color.white.opacity(0.08)
                            }
                            .frame(width: 46, height: 46)
                            .clipShape(RoundedRectangle(cornerRadius: 6))
                            VStack(alignment: .leading) {
                                Text(entry.item.title).lineLimit(1)
                                Text(entry.item.artists).font(.caption).foregroundStyle(.secondary).lineLimit(1)
                            }
                            Spacer()
                            Text(ByteCountFormatter.string(fromByteCount: Int64(entry.sizeBytes), countStyle: .file))
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        }
                    }
                }
                .onDelete { offsets in
                    for idx in offsets {
                        player.removeDownload(videoId: player.downloads[idx].item.videoId)
                    }
                }
            }
            .listStyle(.plain)
            .navigationTitle("Downloads")
        }
    }
}

private struct SettingsTabView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        NavigationStack {
            Form {
                Section("Audio") {
                    Picker("Streaming & download quality", selection: $player.quality) {
                        ForEach(AudioQualityOption.allCases) { q in
                            Text(q.label).tag(q)
                        }
                    }
                }
                Section("Privacy & Legal") {
                    Text("Zero telemetry, zero tracking. All downloads and preferences stay locally on your iPhone.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            }
            .navigationTitle("Settings")
        }
    }
}

private struct MiniPlayerBar: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let item: MusicItem

    var body: some View {
        HStack(spacing: 12) {
            AsyncImage(url: URL(string: item.thumbnail)) { img in
                img.resizable().scaledToFill()
            } placeholder: {
                Color.white.opacity(0.1)
            }
            .frame(width: 44, height: 44)
            .clipShape(RoundedRectangle(cornerRadius: 8))

            VStack(alignment: .leading, spacing: 2) {
                Text(item.title).font(.subheadline.weight(.semibold)).lineLimit(1)
                Text(item.artists).font(.caption).foregroundStyle(.secondary).lineLimit(1)
            }
            Spacer()
            Button { player.togglePlayPause() } label: {
                Image(systemName: player.isPlaying ? "pause.fill" : "play.fill")
                    .font(.title3)
            }
            Button { player.next() } label: {
                Image(systemName: "forward.fill")
                    .font(.body)
            }
        }
        .padding(10)
        .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 14))
    }
}

private struct NowPlayingSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @State private var showLyrics = false

    var body: some View {
        VStack(spacing: 20) {
            Capsule().fill(.secondary.opacity(0.4)).frame(width: 40, height: 5).padding(.top, 10)

            if let item = player.current {
                if showLyrics, let lyrics = player.details?.lyrics {
                    SyncedLyricsView(lyrics: lyrics)
                } else {
                    AsyncImage(url: URL(string: item.thumbnail)) { img in
                        img.resizable().scaledToFill()
                    } placeholder: {
                        Color.white.opacity(0.1)
                    }
                    .frame(width: 280, height: 280)
                    .clipShape(RoundedRectangle(cornerRadius: 16))
                    .shadow(radius: 20)
                }

                HStack {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(item.title).font(.title3.bold()).lineLimit(1)
                        Text(item.artists).font(.subheadline).foregroundStyle(.secondary).lineLimit(1)
                    }
                    Spacer()
                    Button { player.toggleDownload(for: item) } label: {
                        if player.downloadingIDs.contains(item.videoId) {
                            ProgressView()
                        } else {
                            Image(systemName: player.isDownloaded(item.videoId) ? "checkmark.circle.fill" : "arrow.down.circle")
                                .font(.title2)
                        }
                    }
                    Button { showLyrics.toggle() } label: {
                        Image(systemName: showLyrics ? "quote.bubble.fill" : "quote.bubble")
                            .font(.title2)
                    }
                }
                .padding(.horizontal, 24)

                Slider(
                    value: Binding(
                        get: { player.position },
                        set: { player.seek(to: $0) }
                    ),
                    in: 0...max(player.duration, 1)
                )
                .padding(.horizontal, 24)

                HStack(spacing: 42) {
                    Button { player.previous() } label: { Image(systemName: "backward.fill").font(.title) }
                    Button { player.togglePlayPause() } label: {
                        Image(systemName: player.isPlaying ? "pause.circle.fill" : "play.circle.fill")
                            .font(.system(size: 58))
                    }
                    Button { player.next() } label: { Image(systemName: "forward.fill").font(.title) }
                }
            }
            Spacer()
        }
        .background(Color(red: 0.06, green: 0.06, blue: 0.08).ignoresSafeArea())
    }
}

private struct SyncedLyricsView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    let lyrics: LyricsData

    var body: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 14) {
                    if lyrics.isSynced {
                        let active = lyrics.activeIndex(at: player.position)
                        ForEach(Array(lyrics.lines.enumerated()), id: \.offset) { idx, line in
                            Button {
                                player.seek(to: line.timeSecs)
                            } label: {
                                Text(line.text)
                                    .font(idx == active ? .title3.bold() : .body.weight(.semibold))
                                    .foregroundStyle(idx == active ? .white : .white.opacity(0.45))
                                    .frame(maxWidth: .infinity, alignment: .leading)
                            }
                            .buttonStyle(.plain)
                            .id(idx)
                        }
                    } else {
                        Text(lyrics.plain).foregroundStyle(.white.opacity(0.85))
                    }
                }
                .padding(24)
            }
            .onChange(of: lyrics.activeIndex(at: player.position)) { newIdx in
                if let idx = newIdx {
                    withAnimation(.easeInOut(duration: 0.25)) {
                        proxy.scrollTo(idx, anchor: .center)
                    }
                }
            }
        }
        .frame(maxHeight: 320)
    }
}
