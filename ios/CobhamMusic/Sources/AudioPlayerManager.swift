import AVFoundation
import Foundation
import MediaPlayer
import SwiftUI

/// Manages iOS background audio playback (`AVPlayer` + `AVAudioSession`),
/// Lock Screen / Dynamic Island metadata (`MPNowPlayingInfoCenter`),
/// synced lyrics state, and local sandboxed offline downloads.
@MainActor
final class AudioPlayerManager: ObservableObject {
    @Published var queue: [MusicItem] = []
    @Published var currentIndex: Int?
    @Published var isPlaying: Bool = false
    @Published var isLoading: Bool = false
    @Published var position: Double = 0
    @Published var duration: Double = 0
    @Published var details: TrackDetails?
    @Published var errorMessage: String?
    @Published var downloads: [DownloadedItem] = []
    @Published var downloadingIDs: Set<String> = []
    @Published var quality: AudioQualityOption = {
        let raw = UserDefaults.standard.string(forKey: "audio_quality") ?? "high"
        return AudioQualityOption(rawValue: raw) ?? .high
    }() {
        didSet { UserDefaults.standard.set(quality.rawValue, forKey: "audio_quality") }
    }

    var current: MusicItem? {
        guard let idx = currentIndex, queue.indices.contains(idx) else { return nil }
        return queue[idx]
    }

    private let player = AVPlayer()
    private var timeObserver: Any?
    private var endObserver: NSObjectProtocol?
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
            Task { @MainActor in self?.next() }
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
            Task { @MainActor in self?.next() }
        }
    }

    func playList(_ items: [MusicItem], startAt index: Int) {
        let playable = items.filter(\.playable)
        guard !playable.isEmpty else { return }
        let targetId = items.indices.contains(index) ? items[index].videoId : playable[0].videoId
        queue = playable
        currentIndex = playable.firstIndex(where: { $0.videoId == targetId }) ?? 0
        loadCurrent()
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

    func next() {
        guard let idx = currentIndex else { return }
        if idx + 1 < queue.count {
            currentIndex = idx + 1
            loadCurrent()
        } else if let seed = current?.videoId {
            Task {
                if let more = try? await CoreBridge.radio(videoId: seed), !more.isEmpty {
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

    private func loadCurrent() {
        guard let item = current else { return }
        loadTask?.cancel()
        errorMessage = nil
        details = nil
        position = 0
        duration = 0
        isLoading = true

        loadTask = Task {
            // Load synced lyrics & artist details in parallel.
            Task {
                if let fetched = try? await CoreBridge.trackDetails(item: item), current?.videoId == item.videoId {
                    self.details = fetched
                }
            }

            // Prefer offline file when already downloaded.
            if let localURL = localAudioURL(for: item.videoId), FileManager.default.fileExists(atPath: localURL.path) {
                let asset = AVURLAsset(url: localURL)
                let playerItem = AVPlayerItem(asset: asset)
                player.replaceCurrentItem(with: playerItem)
                duration = downloads.first(where: { $0.item.videoId == item.videoId })?.durationSecs ?? 0
                isLoading = false
                resume()
                updateNowPlayingInfo()
                return
            }

            do {
                let stream = try await CoreBridge.resolveStream(videoId: item.videoId, quality: quality)
                guard !Task.isCancelled, current?.videoId == item.videoId else { return }
                guard let url = URL(string: stream.url) else { return }
                let headers = ["User-Agent": stream.userAgent]
                let asset = AVURLAsset(url: url, options: ["AVURLAssetHTTPHeaderFieldsKey": headers])
                player.replaceCurrentItem(with: AVPlayerItem(asset: asset))
                duration = stream.durationSecs
                isLoading = false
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
        Task {
            defer { downloadingIDs.remove(item.videoId) }
            do {
                let stream = try await CoreBridge.resolveStream(videoId: item.videoId, quality: quality)
                guard let url = URL(string: stream.url), let dest = localAudioURL(for: item.videoId) else { return }
                var req = URLRequest(url: url)
                req.setValue(stream.userAgent, forHTTPHeaderField: "User-Agent")
                let (data, _) = try await URLSession.shared.data(for: req)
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

    // MARK: - Lock Screen / Dynamic Island Metadata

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
