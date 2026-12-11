import AVFoundation
import Foundation
import MediaPlayer
import SwiftUI
import UIKit

/// Manages iOS background audio playback (`AVPlayer` + `AVAudioSession`),
/// Lock Screen / Dynamic Island metadata (`MPNowPlayingInfoCenter`),
/// queue & shuffle/repeat modes, ambient cover palette, synced lyrics,
/// and local sandboxed offline downloads.
@MainActor
final class AudioPlayerManager: ObservableObject {
    @Published var queue: [MusicItem] = []
    @Published var currentIndex: Int?
    @Published var contextTitle: String = ""
    @Published var isPlaying: Bool = false
    @Published var isLoading: Bool = false
    @Published var position: Double = 0
    @Published var duration: Double = 0
    @Published var shuffle: Bool = false
    @Published var repeatMode: RepeatOption = .off
    @Published var details: TrackDetails?
    @Published var ambientPalette: AmbientPalette = .default
    @Published var errorMessage: String?
    @Published var downloads: [DownloadedItem] = []
    @Published var downloadingIDs: Set<String> = []

    @Published var quality: AudioQualityOption = {
        let raw = UserDefaults.standard.string(forKey: "audio_quality") ?? "high"
        return AudioQualityOption(rawValue: raw) ?? .high
    }() {
        didSet { UserDefaults.standard.set(quality.rawValue, forKey: "audio_quality") }
    }

    @Published var language: AppLanguage = {
        let raw = UserDefaults.standard.string(forKey: "app_language") ?? "auto"
        return AppLanguage(rawValue: raw) ?? .auto
    }() {
        didSet { UserDefaults.standard.set(language.rawValue, forKey: "app_language") }
    }

    @Published var cookie: String = UserDefaults.standard.string(forKey: "ytm_cookie") ?? "" {
        didSet { UserDefaults.standard.set(cookie, forKey: "ytm_cookie") }
    }

    var l10n: L10n { L10n(language: language) }

    var current: MusicItem? {
        guard let idx = currentIndex, queue.indices.contains(idx) else { return nil }
        return queue[idx]
    }

    var totalDownloadBytes: UInt64 {
        downloads.reduce(0) { $0 + $1.sizeBytes }
    }

    private let player = AVPlayer()
    private var timeObserver: Any?
    private var endObserver: NSObjectProtocol?
    private var failObserver: NSObjectProtocol?
    private var statusObserver: NSKeyValueObservation?
    private var loadTask: Task<Void, Never>?

    private var downloadsDir: URL {
        FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Downloads", isDirectory: true)
    }

    private var downloadsIndexURL: URL {
        downloadsDir.appendingPathComponent("index.json")
    }

    init() {
        configureAudioSession()
        configureRemoteCommands()
        installObservers()
        reloadDownloads()
    }

    private func configureAudioSession() {
        let session = AVAudioSession.sharedInstance()
        try? session.setCategory(.playback, mode: .default)
        try? session.setActive(true)
    }

    private func configureRemoteCommands() {
        let center = MPRemoteCommandCenter.shared()
        center.playCommand.addTarget { [weak self] _ in
            Task { @MainActor in self?.resume() }
            return .success
        }
        center.pauseCommand.addTarget { [weak self] _ in
            Task { @MainActor in self?.pause() }
            return .success
        }
        center.togglePlayPauseCommand.addTarget { [weak self] _ in
            Task { @MainActor in self?.togglePlayPause() }
            return .success
        }
        center.nextTrackCommand.addTarget { [weak self] _ in
            Task { @MainActor in self?.next(automatic: false) }
            return .success
        }
        center.previousTrackCommand.addTarget { [weak self] _ in
            Task { @MainActor in self?.previous() }
            return .success
        }
        center.changePlaybackPositionCommand.addTarget { [weak self] event in
            guard let ev = event as? MPChangePlaybackPositionCommandEvent else { return .commandFailed }
            Task { @MainActor in self?.seek(to: ev.positionTime) }
            return .success
        }
    }

    private func installObservers() {
        let interval = CMTime(seconds: 0.2, preferredTimescale: 600)
        timeObserver = player.addPeriodicTimeObserver(forInterval: interval, queue: .main) { [weak self] time in
            guard let self else { return }
            let sec = time.seconds
            if sec.isFinite && sec >= 0 {
                self.position = sec
                self.updateNowPlayingElapsed()
            }
        }
        endObserver = NotificationCenter.default.addObserver(
            forName: .AVPlayerItemDidPlayToEndTime,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            Task { @MainActor in self?.next(automatic: true) }
        }
        failObserver = NotificationCenter.default.addObserver(
            forName: .AVPlayerItemFailedToPlayToEndTime,
            object: nil,
            queue: .main
        ) { [weak self] note in
            let err = note.userInfo?[AVPlayerItemFailedToPlayToEndTimeErrorKey] as? Error
            Task { @MainActor in
                self?.isPlaying = false
                self?.isLoading = false
                self?.errorMessage = err?.localizedDescription ?? "Playback failed."
            }
        }
    }

    // MARK: - Queue & Transport

    func playList(_ items: [MusicItem], startAt index: Int, context: String = "") {
        let playable = items.filter(\.playable)
        guard !playable.isEmpty else { return }
        let targetId = items.indices.contains(index) ? items[index].videoId : playable[0].videoId
        contextTitle = context
        queue = playable
        currentIndex = playable.firstIndex(where: { $0.videoId == targetId }) ?? 0
        loadCurrent()
    }

    func playNext(_ item: MusicItem) {
        guard item.playable else { return }
        if let idx = currentIndex {
            queue.insert(item, at: min(idx + 1, queue.count))
        } else {
            queue = [item]
            currentIndex = 0
            loadCurrent()
        }
    }

    func enqueue(_ item: MusicItem) {
        guard item.playable else { return }
        queue.append(item)
        if currentIndex == nil {
            currentIndex = 0
            loadCurrent()
        }
    }

    func jump(to index: Int) {
        guard queue.indices.contains(index) else { return }
        currentIndex = index
        loadCurrent()
    }

    func removeFromQueue(at offsets: IndexSet) {
        guard !offsets.isEmpty else { return }
        let oldCurrent = currentIndex
        let removingCurrent = oldCurrent.map { offsets.contains($0) } ?? false
        queue.remove(atOffsets: offsets)
        if queue.isEmpty {
            currentIndex = nil
            pause()
            player.replaceCurrentItem(with: nil)
            ambientPalette = .default
            return
        }
        if let old = oldCurrent {
            let shifted = old - offsets.filter { $0 < old }.count
            currentIndex = min(shifted, queue.count - 1)
            if removingCurrent {
                loadCurrent()
            }
        }
    }

    func toggleShuffle() {
        shuffle.toggle()
    }

    func cycleRepeat() {
        repeatMode = repeatMode.next
    }

    func togglePlayPause() {
        isPlaying ? pause() : resume()
    }

    func pause() {
        player.pause()
        isPlaying = false
        updateNowPlayingInfo()
    }

    func resume() {
        try? AVAudioSession.sharedInstance().setActive(true)
        player.play()
        isPlaying = true
        updateNowPlayingInfo()
    }

    func seek(to seconds: Double) {
        let clamped = max(0, min(seconds, max(duration, seconds)))
        player.seek(to: CMTime(seconds: clamped, preferredTimescale: 600))
        position = clamped
        updateNowPlayingElapsed()
    }

    func next(automatic: Bool = false) {
        guard let idx = currentIndex, !queue.isEmpty else { return }
        if automatic && repeatMode == .one {
            seek(to: 0)
            resume()
            return
        }
        if shuffle && queue.count > 1 {
            var nextIdx = Int.random(in: 0..<queue.count)
            if nextIdx == idx {
                nextIdx = (idx + 1) % queue.count
            }
            currentIndex = nextIdx
            loadCurrent()
            return
        }
        if idx + 1 < queue.count {
            currentIndex = idx + 1
            loadCurrent()
        } else if repeatMode == .all {
            currentIndex = 0
            loadCurrent()
        } else if let seed = current?.videoId {
            let activeCookie = cookie
            let activeLang = language.hlCode
            Task {
                if let more = try? await CoreBridge.radio(videoId: seed, cookie: activeCookie, lang: activeLang),
                   !more.isEmpty {
                    let existing = Set(queue.map(\.videoId))
                    let fresh = more.filter { $0.playable && !existing.contains($0.videoId) }
                    if !fresh.isEmpty {
                        queue.append(contentsOf: fresh)
                        currentIndex = idx + 1
                        loadCurrent()
                    }
                }
            }
        }
    }

    func previous() {
        if position > 3.0 {
            seek(to: 0)
            return
        }
        guard let idx = currentIndex, idx > 0 else {
            seek(to: 0)
            return
        }
        currentIndex = idx - 1
        loadCurrent()
    }

    private func observeItem(_ playerItem: AVPlayerItem, trackId: String) {
        statusObserver?.invalidate()
        statusObserver = playerItem.observe(\.status, options: [.new]) { [weak self] item, _ in
            Task { @MainActor in
                guard let self, self.current?.videoId == trackId else { return }
                switch item.status {
                case .readyToPlay:
                    self.isLoading = false
                    let dur = item.duration.seconds
                    if dur.isFinite && dur > 0 {
                        self.duration = dur
                        self.updateNowPlayingInfo()
                    }
                case .failed:
                    self.isLoading = false
                    self.isPlaying = false
                    self.errorMessage = item.error?.localizedDescription ?? "Unable to play this audio stream."
                default:
                    break
                }
            }
        }
    }

    private func loadCurrent() {
        guard let item = current else { return }
        loadTask?.cancel()
        statusObserver?.invalidate()
        errorMessage = nil
        details = nil
        position = 0
        duration = 0
        isLoading = true

        let activeCookie = cookie
        let activeLang = language.hlCode
        let activeQuality = quality

        loadTask = Task {
            // Load synced lyrics & artist details in parallel.
            Task {
                if let fetched = try? await CoreBridge.trackDetails(item: item, cookie: activeCookie, lang: activeLang),
                   current?.videoId == item.videoId {
                    self.details = fetched
                }
            }

            // Prefer offline file when already downloaded.
            if let localURL = localAudioURL(for: item.videoId), FileManager.default.fileExists(atPath: localURL.path) {
                let playerItem = AVPlayerItem(url: localURL)
                observeItem(playerItem, trackId: item.videoId)
                player.replaceCurrentItem(with: playerItem)
                duration = downloads.first(where: { $0.item.videoId == item.videoId })?.durationSecs ?? 0
                isLoading = false
                resume()
                updateNowPlayingInfo()
                return
            }

            do {
                let stream = try await CoreBridge.resolveStream(videoId: item.videoId, quality: activeQuality)
                guard !Task.isCancelled, current?.videoId == item.videoId else { return }
                // Prefer native Apple audio-only HLS (.m3u8) for instant iOS AVPlayer playback.
                let playURLString = stream.hlsUrl ?? stream.url
                guard let url = URL(string: playURLString) else {
                    isLoading = false
                    errorMessage = "Invalid audio stream URL."
                    return
                }
                let playerItem = AVPlayerItem(url: url)
                observeItem(playerItem, trackId: item.videoId)
                player.replaceCurrentItem(with: playerItem)
                duration = stream.durationSecs
                resume()
                updateNowPlayingInfo()
            } catch {
                guard !Task.isCancelled else { return }
                isLoading = false
                errorMessage = error.localizedDescription
            }
        }
    }

    // MARK: - Offline Downloads

    func isDownloaded(_ videoId: String) -> Bool {
        downloads.contains(where: { $0.item.videoId == videoId })
    }

    func toggleDownload(for item: MusicItem) {
        if isDownloaded(item.videoId) {
            removeDownload(videoId: item.videoId)
            return
        }
        guard !downloadingIDs.contains(item.videoId) else { return }
        downloadingIDs.insert(item.videoId)
        let activeQuality = quality
        Task {
            defer { downloadingIDs.remove(item.videoId) }
            do {
                let stream = try await CoreBridge.resolveStream(videoId: item.videoId, quality: activeQuality)
                guard let url = URL(string: stream.url), let dest = localAudioURL(for: item.videoId) else { return }
                var req = URLRequest(url: url)
                req.setValue(stream.userAgent, forHTTPHeaderField: "User-Agent")
                let (data, resp) = try await URLSession.shared.data(for: req)
                if let http = resp as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
                    throw NSError(
                        domain: "CobhamDownload",
                        code: http.statusCode,
                        userInfo: [NSLocalizedDescriptionKey: "Download failed (HTTP \(http.statusCode))"]
                    )
                }
                guard !data.isEmpty else { return }
                try FileManager.default.createDirectory(at: downloadsDir, withIntermediateDirectories: true)
                try data.write(to: dest, options: .atomic)
                let entry = DownloadedItem(item: item, durationSecs: stream.durationSecs, sizeBytes: UInt64(data.count))
                downloads.removeAll(where: { $0.item.videoId == item.videoId })
                downloads.insert(entry, at: 0)
                saveDownloadsIndex()
            } catch {
                errorMessage = error.localizedDescription
            }
        }
    }

    func removeDownload(videoId: String) {
        if let url = localAudioURL(for: videoId) {
            try? FileManager.default.removeItem(at: url)
        }
        downloads.removeAll(where: { $0.item.videoId == videoId })
        saveDownloadsIndex()
    }

    private func localAudioURL(for videoId: String) -> URL? {
        let allowed = CharacterSet.alphanumerics.union(CharacterSet(charactersIn: "-_"))
        guard (6...32).contains(videoId.count), videoId.unicodeScalars.allSatisfy({ allowed.contains($0) }) else {
            return nil
        }
        return downloadsDir.appendingPathComponent("\(videoId).m4a")
    }

    private func reloadDownloads() {
        guard let data = try? Data(contentsOf: downloadsIndexURL),
              let saved = try? JSONDecoder().decode([DownloadedItem].self, from: data) else {
            downloads = []
            return
        }
        downloads = saved.filter { entry in
            guard let url = localAudioURL(for: entry.item.videoId) else { return false }
            return FileManager.default.fileExists(atPath: url.path)
        }
    }

    private func saveDownloadsIndex() {
        try? FileManager.default.createDirectory(at: downloadsDir, withIntermediateDirectories: true)
        if let data = try? JSONEncoder().encode(downloads) {
            try? data.write(to: downloadsIndexURL, options: .atomic)
        }
    }

    // MARK: - Lock Screen / Dynamic Island Metadata & Ambient Palette

    private func updateNowPlayingInfo() {
        guard let item = current else {
            MPNowPlayingInfoCenter.default().nowPlayingInfo = nil
            return
        }
        var info: [String: Any] = [
            MPMediaItemPropertyTitle: item.title,
            MPMediaItemPropertyArtist: item.artists,
            MPMediaItemPropertyAlbumTitle: item.album,
            MPMediaItemPropertyPlaybackDuration: duration,
            MPNowPlayingInfoPropertyElapsedPlaybackTime: position,
            MPNowPlayingInfoPropertyPlaybackRate: isPlaying ? 1.0 : 0.0,
        ]
        MPNowPlayingInfoCenter.default().nowPlayingInfo = info

        if let url = URL(string: item.thumbnail) {
            Task {
                if let (data, _) = try? await URLSession.shared.data(from: url),
                   let image = UIImage(data: data),
                   current?.videoId == item.videoId {
                    let palette = AmbientPalette.extract(from: image)
                    withAnimation(.easeInOut(duration: 0.45)) {
                        self.ambientPalette = palette
                    }
                    let artwork = MPMediaItemArtwork(boundsSize: image.size) { _ in image }
                    info[MPMediaItemPropertyArtwork] = artwork
                    MPNowPlayingInfoCenter.default().nowPlayingInfo = info
                }
            }
        }
    }

    private func updateNowPlayingElapsed() {
        guard var info = MPNowPlayingInfoCenter.default().nowPlayingInfo else { return }
        info[MPNowPlayingInfoPropertyElapsedPlaybackTime] = position
        info[MPNowPlayingInfoPropertyPlaybackRate] = isPlaying ? 1.0 : 0.0
        MPNowPlayingInfoCenter.default().nowPlayingInfo = info
    }
}
