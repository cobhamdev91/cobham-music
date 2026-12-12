import AVFoundation
import Foundation
import MediaPlayer
import SwiftUI
import UIKit

/// Manages iOS background audio playback (`AVPlayer` + `AVAudioSession`),
/// interruption & route-change resilience, Lock Screen / Dynamic Island metadata,
/// Fisher-Yates shuffle deck with next-track prefetching, session resume,
/// Keychain-backed account state, Like sync, Sleep Timer, Playback Speed,
/// Loudness Normalization, synced lyrics with timing offsets, and offline downloads.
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
    @Published var lyricsExtras: LyricsExtras?
    @Published var relatedShelves: [MusicShelf] = []
    @Published var ambientPalette: AmbientPalette = .default
    @Published var errorMessage: String?
    @Published var downloads: [DownloadedItem] = []
    @Published var downloadingIDs: Set<String> = []
    @Published var activeDownloads: [ActiveDownload] = []

    @Published var showLyricsTranslation: Bool = {
        if UserDefaults.standard.object(forKey: "show_lyrics_translation") == nil { return true }
        return UserDefaults.standard.bool(forKey: "show_lyrics_translation")
    }() {
        didSet {
            UserDefaults.standard.set(showLyricsTranslation, forKey: "show_lyrics_translation")
            if showLyricsTranslation { fetchLyricsTranslationIfNeeded() }
        }
    }

    @Published var showLyricsRomanization: Bool = {
        if UserDefaults.standard.object(forKey: "show_lyrics_romanization") == nil { return true }
        return UserDefaults.standard.bool(forKey: "show_lyrics_romanization")
    }() {
        didSet {
            UserDefaults.standard.set(showLyricsRomanization, forKey: "show_lyrics_romanization")
            if showLyricsRomanization { fetchLyricsTranslationIfNeeded() }
        }
    }

    @Published var account: AccountInfo?
    @Published var likedIDs: Set<String> = []
    @Published var sleepDeadline: Date?
    @Published var sleepEndOfTrack: Bool = false
    @Published var lyricOffsets: [String: Int] = {
        (UserDefaults.standard.dictionary(forKey: "lyric_offsets") as? [String: Int]) ?? [:]
    }()

    @Published var quality: AudioQualityOption = {
        let raw = UserDefaults.standard.string(forKey: "audio_quality") ?? "high"
        return AudioQualityOption(rawValue: raw) ?? .high
    }() {
        didSet {
            UserDefaults.standard.set(quality.rawValue, forKey: "audio_quality")
            streamCache.removeAll()
        }
    }

    @Published var language: AppLanguage = {
        let raw = UserDefaults.standard.string(forKey: "app_language") ?? "auto"
        return AppLanguage(rawValue: raw) ?? .auto
    }() {
        didSet { UserDefaults.standard.set(language.rawValue, forKey: "app_language") }
    }

    @Published var normalizeVolume: Bool = {
        if UserDefaults.standard.object(forKey: "normalize_volume") == nil { return true }
        return UserDefaults.standard.bool(forKey: "normalize_volume")
    }() {
        didSet {
            UserDefaults.standard.set(normalizeVolume, forKey: "normalize_volume")
            applyLoudnessVolume()
        }
    }

    @Published var playbackSpeed: Float = {
        let saved = UserDefaults.standard.float(forKey: "playback_speed")
        return (0.5...2.0).contains(saved) ? saved : 1.0
    }() {
        didSet {
            let clamped = min(max(playbackSpeed, 0.5), 2.0)
            UserDefaults.standard.set(clamped, forKey: "playback_speed")
            if isPlaying {
                player.rate = clamped
                updateNowPlayingElapsed()
            }
        }
    }

    @Published var cookie: String = KeychainStore.loadCookie() {
        didSet {
            KeychainStore.saveCookie(cookie)
            streamCache.removeAll()
        }
    }

    var isSignedIn: Bool {
        KeychainStore.hasValidYoutubeSession(cookie)
    }

    var l10n: L10n { L10n(language: language) }

    var current: MusicItem? {
        guard let idx = currentIndex, queue.indices.contains(idx) else { return nil }
        return queue[idx]
    }

    var totalDownloadBytes: UInt64 {
        downloads.reduce(0) { $0 + $1.sizeBytes }
    }

    var sleepRemainingMinutes: Int? {
        guard let deadline = sleepDeadline else { return nil }
        let rem = deadline.timeIntervalSinceNow
        guard rem > 0 else { return nil }
        return max(1, Int(ceil(rem / 60.0)))
    }

    var isSleepActive: Bool {
        sleepDeadline != nil || sleepEndOfTrack
    }

    private let player = AVPlayer()
    private var timeObserver: Any?
    private var endObserver: NSObjectProtocol?
    private var failObserver: NSObjectProtocol?
    private var interruptionObserver: NSObjectProtocol?
    private var routeObserver: NSObjectProtocol?
    private var statusObserver: NSKeyValueObservation?
    private var loadTask: Task<Void, Never>?
    private var prefetchTask: Task<Void, Never>?
    private var downloadTasks: [String: Task<Void, Never>] = [:]
    private var activePlayFallbackURL: String?
    private var activePlayRetriedFresh = false

    private var shuffleOrder: [Int] = []
    private var shufflePos: Int = 0
    private var playHistory: [Int] = []
    private var currentLoudnessDb: Double?
    private var pendingResumeSeek: Double?
    private var hasLoadedCurrentItem = false
    private var lastSavedSessionAt = Date.distantPast

    private struct CachedStream {
        let stream: ResolvedStream
        let fetchedAt: Date
    }
    private var streamCache: [String: CachedStream] = [:]
    private let streamCacheTTL: TimeInterval = 15 * 60

    private var downloadsDir: URL {
        FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Downloads", isDirectory: true)
    }

    private var downloadsIndexURL: URL {
        downloadsDir.appendingPathComponent("index.json")
    }

    private var sessionURL: URL {
        FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("session.json")
    }

    init() {
        configureAudioSession()
        configureRemoteCommands()
        installObservers()
        reloadDownloads()
        restoreSession()
        if isSignedIn {
            Task { await refreshAccount() }
        }
    }

    // MARK: - Account & Likes

    func applySignedInCookie(_ newCookie: String) {
        cookie = newCookie.trimmingCharacters(in: .whitespacesAndNewlines)
        likedIDs.removeAll()
        Task { await refreshAccount() }
    }

    func signOut() {
        cookie = ""
        account = nil
        likedIDs.removeAll()
    }

    func refreshAccount() async {
        guard isSignedIn else {
            account = nil
            return
        }
        let c = cookie
        let l = language.hlCode
        if let info = try? await CoreBridge.account(cookie: c, lang: l) {
            account = info
        }
    }

    func isLiked(_ videoId: String) -> Bool {
        likedIDs.contains(videoId)
    }

    func toggleLikeCurrent() {
        guard let item = current else { return }
        guard isSignedIn else {
            errorMessage = l10n.likeRequiresSignIn
            return
        }
        let id = item.videoId
        let nextLike = !likedIDs.contains(id)
        if nextLike {
            likedIDs.insert(id)
        } else {
            likedIDs.remove(id)
        }
        let c = cookie
        let l = language.hlCode
        Task {
            do {
                _ = try await CoreBridge.setLike(videoId: id, like: nextLike, cookie: c, lang: l)
            } catch {
                // Roll back optimistic toggle on network/API failure
                if nextLike {
                    likedIDs.remove(id)
                } else {
                    likedIDs.insert(id)
                }
                errorMessage = error.localizedDescription
            }
        }
    }

    // MARK: - Sleep Timer & Lyrics Offset

    func setSleepTimer(_ option: SleepTimerOption) {
        switch option {
        case .off:
            sleepDeadline = nil
            sleepEndOfTrack = false
        case .minutes(let mins):
            sleepDeadline = Date().addingTimeInterval(TimeInterval(max(1, mins) * 60))
            sleepEndOfTrack = false
        case .endOfTrack:
            sleepDeadline = nil
            sleepEndOfTrack = true
        }
    }

    func lyricOffset(for videoId: String) -> Int {
        lyricOffsets[videoId] ?? 0
    }

    func adjustCurrentLyricOffset(by deltaMs: Int) {
        guard let id = current?.videoId else { return }
        let next = min(max((lyricOffsets[id] ?? 0) + deltaMs, -10_000), 10_000)
        if next == 0 {
            lyricOffsets.removeValue(forKey: id)
        } else {
            lyricOffsets[id] = next
        }
        UserDefaults.standard.set(lyricOffsets, forKey: "lyric_offsets")
    }

    func resetCurrentLyricOffset() {
        guard let id = current?.videoId else { return }
        lyricOffsets.removeValue(forKey: id)
        UserDefaults.standard.set(lyricOffsets, forKey: "lyric_offsets")
    }

    // MARK: - Audio Session, Interruptions & Remote Commands

    private func configureAudioSession() {
        let session = AVAudioSession.sharedInstance()
        try? session.setCategory(.playback, mode: .default, options: [.allowAirPlay, .allowBluetoothA2DP])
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
                if let deadline = self.sleepDeadline, Date() >= deadline {
                    self.sleepDeadline = nil
                    self.pause()
                }
                if self.isPlaying && Date().timeIntervalSince(self.lastSavedSessionAt) > 10 {
                    self.saveSession()
                }
            }
        }
        endObserver = NotificationCenter.default.addObserver(
            forName: .AVPlayerItemDidPlayToEndTime,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            Task { @MainActor in
                guard let self else { return }
                if self.sleepEndOfTrack {
                    self.sleepEndOfTrack = false
                    self.pause()
                } else {
                    self.next(automatic: true)
                }
            }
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
        interruptionObserver = NotificationCenter.default.addObserver(
            forName: AVAudioSession.interruptionNotification,
            object: AVAudioSession.sharedInstance(),
            queue: .main
        ) { [weak self] note in
            guard let info = note.userInfo,
                  let typeVal = info[AVAudioSessionInterruptionTypeKey] as? UInt,
                  let type = AVAudioSession.InterruptionType(rawValue: typeVal) else { return }
            let optsVal = (info[AVAudioSessionInterruptionOptionKey] as? UInt) ?? 0
            let opts = AVAudioSession.InterruptionOptions(rawValue: optsVal)
            Task { @MainActor in
                guard let self else { return }
                switch type {
                case .began:
                    self.isPlaying = false
                    self.updateNowPlayingInfo()
                case .ended:
                    if opts.contains(.shouldResume) {
                        self.resume()
                    }
                @unknown default:
                    break
                }
            }
        }
        routeObserver = NotificationCenter.default.addObserver(
            forName: AVAudioSession.routeChangeNotification,
            object: AVAudioSession.sharedInstance(),
            queue: .main
        ) { [weak self] note in
            guard let info = note.userInfo,
                  let reasonVal = info[AVAudioSessionRouteChangeReasonKey] as? UInt,
                  let reason = AVAudioSession.RouteChangeReason(rawValue: reasonVal) else { return }
            if reason == .oldDeviceUnavailable {
                Task { @MainActor in
                    self?.pause()
                }
            }
        }
    }

    // MARK: - Queue, Shuffle Deck & Transport

    func playList(_ items: [MusicItem], startAt index: Int, context: String = "") {
        let playable = items.filter(\.playable)
        guard !playable.isEmpty else { return }
        let targetId = items.indices.contains(index) ? items[index].videoId : playable[0].videoId
        contextTitle = context
        queue = playable
        playHistory.removeAll()
        currentIndex = playable.firstIndex(where: { $0.videoId == targetId }) ?? 0
        if shuffle {
            rebuildShuffleDeck(pinFirst: currentIndex)
        } else {
            shuffleOrder.removeAll()
            shufflePos = 0
        }
        pendingResumeSeek = nil
        loadCurrent()
    }

    func playNext(_ item: MusicItem) {
        guard item.playable else { return }
        if let idx = currentIndex {
            let ins = min(idx + 1, queue.count)
            queue.insert(item, at: ins)
            playHistory = playHistory.map { $0 >= ins ? $0 + 1 : $0 }
            if shuffle {
                shuffleOrder = shuffleOrder.map { $0 >= ins ? $0 + 1 : $0 }
                let pos = min(shufflePos + 1, shuffleOrder.count)
                shuffleOrder.insert(ins, at: pos)
            }
            saveSession()
            prefetchNext()
        } else {
            queue = [item]
            currentIndex = 0
            if shuffle { rebuildShuffleDeck(pinFirst: 0) }
            loadCurrent()
        }
    }

    func enqueue(_ item: MusicItem) {
        guard item.playable else { return }
        let idx = queue.count
        queue.append(item)
        if currentIndex == nil {
            currentIndex = 0
            if shuffle { rebuildShuffleDeck(pinFirst: 0) }
            loadCurrent()
        } else {
            if shuffle { shuffleOrder.append(idx) }
            saveSession()
            prefetchNext()
        }
    }

    func jump(to index: Int) {
        guard queue.indices.contains(index) else { return }
        if let prev = currentIndex, prev != index {
            playHistory.append(prev)
        }
        currentIndex = index
        if shuffle {
            if let pos = shuffleOrder.firstIndex(of: index) {
                shufflePos = pos
            } else {
                rebuildShuffleDeck(pinFirst: index)
            }
        }
        pendingResumeSeek = nil
        loadCurrent()
    }

    func moveInQueue(from source: IndexSet, to destination: Int) {
        let currentId = current?.videoId
        queue.move(fromOffsets: source, toOffset: destination)
        if let currentId {
            currentIndex = queue.firstIndex(where: { $0.videoId == currentId })
        }
        if shuffle {
            rebuildShuffleDeck(pinFirst: currentIndex)
        }
        saveSession()
        prefetchNext()
    }

    func removeFromQueue(at offsets: IndexSet) {
        guard !offsets.isEmpty else { return }
        let oldCurrent = currentIndex
        let removingCurrent = oldCurrent.map { offsets.contains($0) } ?? false
        queue.remove(atOffsets: offsets)
        playHistory.removeAll()
        if queue.isEmpty {
            currentIndex = nil
            shuffleOrder.removeAll()
            shufflePos = 0
            hasLoadedCurrentItem = false
            pause()
            player.replaceCurrentItem(with: nil)
            ambientPalette = .default
            saveSession()
            return
        }
        if let old = oldCurrent {
            let shifted = old - offsets.filter { $0 < old }.count
            currentIndex = min(shifted, queue.count - 1)
            if shuffle {
                rebuildShuffleDeck(pinFirst: currentIndex)
            }
            if removingCurrent {
                loadCurrent()
            } else {
                saveSession()
                prefetchNext()
            }
        }
    }

    func toggleShuffle() {
        shuffle.toggle()
        if shuffle {
            rebuildShuffleDeck(pinFirst: currentIndex)
        } else {
            shuffleOrder.removeAll()
            shufflePos = 0
        }
        prefetchNext()
    }

    func cycleRepeat() {
        repeatMode = repeatMode.next
        prefetchNext()
    }

    func togglePlayPause() {
        isPlaying ? pause() : resume()
    }

    func pause() {
        player.pause()
        isPlaying = false
        updateNowPlayingInfo()
        saveSession()
    }

    func resume() {
        if !hasLoadedCurrentItem && current != nil {
            loadCurrent()
            return
        }
        try? AVAudioSession.sharedInstance().setActive(true)
        player.play()
        player.rate = playbackSpeed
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
            if shuffleOrder.count != queue.count {
                rebuildShuffleDeck(pinFirst: idx)
            }
            if shufflePos + 1 < shuffleOrder.count {
                playHistory.append(idx)
                shufflePos += 1
                currentIndex = shuffleOrder[shufflePos]
                pendingResumeSeek = nil
                loadCurrent()
                return
            } else if repeatMode == .all {
                playHistory.append(idx)
                rebuildShuffleDeck(pinFirst: nil)
                if shuffleOrder.first == idx && shuffleOrder.count > 1 {
                    shuffleOrder.swapAt(0, 1)
                }
                shufflePos = 0
                currentIndex = shuffleOrder[0]
                pendingResumeSeek = nil
                loadCurrent()
                return
            }
        } else if idx + 1 < queue.count {
            playHistory.append(idx)
            currentIndex = idx + 1
            pendingResumeSeek = nil
            loadCurrent()
            return
        } else if repeatMode == .all {
            playHistory.append(idx)
            currentIndex = 0
            pendingResumeSeek = nil
            loadCurrent()
            return
        }

        // Queue reached end -> fetch YouTube Music autoplay radio
        if let seed = current?.videoId {
            let activeCookie = cookie
            let activeLang = language.hlCode
            Task {
                if let more = try? await CoreBridge.radio(videoId: seed, cookie: activeCookie, lang: activeLang),
                   !more.isEmpty {
                    let existing = Set(queue.map(\.videoId))
                    let fresh = more.filter { $0.playable && !existing.contains($0.videoId) }
                    if !fresh.isEmpty {
                        let startNew = queue.count
                        queue.append(contentsOf: fresh)
                        if shuffle {
                            shuffleOrder.append(contentsOf: startNew..<queue.count)
                            shufflePos = startNew
                        }
                        playHistory.append(idx)
                        currentIndex = startNew
                        pendingResumeSeek = nil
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
        if let prev = playHistory.popLast(), queue.indices.contains(prev) {
            currentIndex = prev
            if shuffle, let pos = shuffleOrder.firstIndex(of: prev) {
                shufflePos = pos
            }
            pendingResumeSeek = nil
            loadCurrent()
            return
        }
        guard let idx = currentIndex, idx > 0 else {
            seek(to: 0)
            return
        }
        currentIndex = idx - 1
        pendingResumeSeek = nil
        loadCurrent()
    }

    private func rebuildShuffleDeck(pinFirst: Int?) {
        shuffleOrder.removeAll()
        shufflePos = 0
        guard !queue.isEmpty else { return }
        var rest = Array(0..<queue.count).filter { $0 != pinFirst }
        rest.shuffle()
        if let first = pinFirst, queue.indices.contains(first) {
            shuffleOrder.append(first)
        }
        shuffleOrder.append(contentsOf: rest)
    }

    private func peekNextIndex() -> Int? {
        guard !queue.isEmpty else { return nil }
        if shuffle && queue.count > 1 && shuffleOrder.count == queue.count {
            if shufflePos + 1 < shuffleOrder.count {
                return shuffleOrder[shufflePos + 1]
            }
            return repeatMode == .all ? shuffleOrder.first : nil
        }
        guard let idx = currentIndex else { return nil }
        if idx + 1 < queue.count { return idx + 1 }
        return repeatMode == .all ? 0 : nil
    }

    // MARK: - Stream Resolution, Prefetch & Loudness

    private func applyLoudnessVolume() {
        guard normalizeVolume, let db = currentLoudnessDb, db.isFinite else {
            player.volume = 1.0
            return
        }
        // AVPlayer.volume ranges 0.0...1.0; attenuate loud masters cleanly toward -14 LUFS.
        let corrDb = min(0.0, max(-12.0, -db))
        let gain = Float(pow(10.0, corrDb / 20.0))
        player.volume = min(max(gain, 0.2), 1.0)
    }

    private func cachedStream(for videoId: String) -> ResolvedStream? {
        guard let entry = streamCache[videoId] else { return nil }
        if Date().timeIntervalSince(entry.fetchedAt) > streamCacheTTL {
            streamCache.removeValue(forKey: videoId)
            return nil
        }
        return entry.stream
    }

    private func prefetchNext() {
        prefetchTask?.cancel()
        guard let nextIdx = peekNextIndex(), queue.indices.contains(nextIdx) else { return }
        let nextItem = queue[nextIdx]
        if isDownloaded(nextItem.videoId) || cachedStream(for: nextItem.videoId) != nil {
            return
        }
        let activeQuality = quality
        let activeCookie = cookie
        prefetchTask = Task {
            if let stream = try? await CoreBridge.resolveStream(
                videoId: nextItem.videoId,
                quality: activeQuality,
                cookie: activeCookie
            ) {
                streamCache[nextItem.videoId] = CachedStream(stream: stream, fetchedAt: Date())
            }
        }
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
                    if let target = self.pendingResumeSeek, target > 1 {
                        self.pendingResumeSeek = nil
                        self.seek(to: target)
                    }
                case .failed:
                    if let fallback = self.activePlayFallbackURL,
                       let fallbackURL = URL(string: fallback) {
                        self.activePlayFallbackURL = nil
                        let ua = self.cachedStream(for: trackId)?.userAgent
                        let item = self.makePlayerItem(url: fallbackURL, userAgent: ua)
                        self.observeItem(item, trackId: trackId)
                        self.player.replaceCurrentItem(with: item)
                        self.resume()
                        return
                    }
                    if !self.activePlayRetriedFresh {
                        self.activePlayRetriedFresh = true
                        self.streamCache.removeValue(forKey: trackId)
                        self.loadCurrent(preservingRetryFlag: true)
                        return
                    }
                    self.isLoading = false
                    self.isPlaying = false
                    self.streamCache.removeValue(forKey: trackId)
                    self.errorMessage = item.error?.localizedDescription ?? "Unable to play this audio stream."
                default:
                    break
                }
            }
        }
    }

    func retryCurrent() {
        guard let item = current else { return }
        streamCache.removeValue(forKey: item.videoId)
        loadCurrent()
    }

    private func makePlayerItem(url: URL, userAgent: String?) -> AVPlayerItem {
        guard let ua = userAgent, !ua.isEmpty else {
            return AVPlayerItem(url: url)
        }
        let asset = AVURLAsset(url: url, options: [
            "AVURLAssetHTTPHeaderFieldsKey": ["User-Agent": ua]
        ])
        return AVPlayerItem(asset: asset)
    }

    func fetchLyricsTranslationIfNeeded() {
        guard showLyricsTranslation || showLyricsRomanization,
              let item = current,
              let lyrics = details?.lyrics else { return }
        let lines = lyrics.isSynced
            ? lyrics.lines.map(\.text)
            : lyrics.plain.split(separator: "\n").map { String($0).trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
        guard !lines.isEmpty else { return }
        let target = language.hlCode
        let vid = item.videoId
        Task {
            if let extras = try? await CoreBridge.translateLyrics(videoId: vid, lines: lines, targetLang: target),
               self.current?.videoId == vid {
                self.lyricsExtras = extras
            }
        }
    }

    func loadRelatedIfNeeded() {
        guard let item = current, relatedShelves.isEmpty else { return }
        let vid = item.videoId
        let activeCookie = cookie
        let activeLang = language.hlCode
        Task {
            if let shelves = try? await CoreBridge.related(videoId: vid, cookie: activeCookie, lang: activeLang),
               self.current?.videoId == vid {
                self.relatedShelves = shelves
            }
        }
    }

    private func loadCurrent(preservingRetryFlag: Bool = false) {
        guard let item = current else { return }
        loadTask?.cancel()
        statusObserver?.invalidate()
        errorMessage = nil
        if !preservingRetryFlag {
            details = nil
            lyricsExtras = nil
            relatedShelves = []
            activePlayRetriedFresh = false
        }
        activePlayFallbackURL = nil
        position = 0
        duration = 0
        currentLoudnessDb = nil
        isLoading = true
        hasLoadedCurrentItem = true
        saveSession()

        let activeCookie = cookie
        let activeLang = language.hlCode
        let activeQuality = quality

        loadTask = Task {
            if !preservingRetryFlag {
                // Load synced lyrics, artist bio & like status in parallel.
                Task {
                    if let fetched = try? await CoreBridge.trackDetails(item: item, cookie: activeCookie, lang: activeLang),
                       current?.videoId == item.videoId {
                        self.details = fetched
                        if let liked = fetched.liked {
                            if liked {
                                self.likedIDs.insert(item.videoId)
                            } else {
                                self.likedIDs.remove(item.videoId)
                            }
                        }
                        self.fetchLyricsTranslationIfNeeded()
                    }
                }
            }

            // Prefer offline file when already downloaded.
            if let localURL = localAudioURL(for: item.videoId), FileManager.default.fileExists(atPath: localURL.path) {
                let playerItem = AVPlayerItem(url: localURL)
                observeItem(playerItem, trackId: item.videoId)
                player.replaceCurrentItem(with: playerItem)
                applyLoudnessVolume()
                duration = downloads.first(where: { $0.item.videoId == item.videoId })?.durationSecs ?? 0
                isLoading = false
                resume()
                updateNowPlayingInfo()
                prefetchNext()
                return
            }

            do {
                let stream: ResolvedStream
                if let hit = cachedStream(for: item.videoId) {
                    stream = hit
                } else {
                    let fetched = try await CoreBridge.resolveStream(
                        videoId: item.videoId,
                        quality: activeQuality,
                        cookie: activeCookie
                    )
                    streamCache[item.videoId] = CachedStream(stream: fetched, fetchedAt: Date())
                    stream = fetched
                }
                guard !Task.isCancelled, current?.videoId == item.videoId else { return }
                let playURLString = stream.hlsUrl ?? stream.url
                if stream.hlsUrl != nil && stream.url != playURLString {
                    activePlayFallbackURL = stream.url
                }
                guard let url = URL(string: playURLString) else {
                    isLoading = false
                    errorMessage = "Invalid audio stream URL."
                    return
                }
                currentLoudnessDb = stream.loudnessDb
                applyLoudnessVolume()
                let playerItem = makePlayerItem(url: url, userAgent: stream.userAgent)
                observeItem(playerItem, trackId: item.videoId)
                player.replaceCurrentItem(with: playerItem)
                duration = stream.durationSecs
                resume()
                updateNowPlayingInfo()
                prefetchNext()
            } catch {
                guard !Task.isCancelled else { return }
                isLoading = false
                errorMessage = error.localizedDescription
            }
        }
    }

    // MARK: - Session Persistence

    private func saveSession() {
        lastSavedSessionAt = Date()
        guard !queue.isEmpty else {
            try? FileManager.default.removeItem(at: sessionURL)
            return
        }
        let maxItems = 150
        var savedItems = queue
        var savedIdx = currentIndex
        if savedItems.count > maxItems {
            let cur = savedIdx ?? 0
            let start = max(0, cur - 20)
            let end = min(savedItems.count, start + maxItems)
            savedItems = Array(savedItems[start..<end])
            savedIdx = max(0, cur - start)
        }
        let snap = SavedPlaybackSession(
            items: savedItems,
            currentIndex: savedIdx,
            positionSecs: position,
            contextTitle: contextTitle
        )
        if let data = try? JSONEncoder().encode(snap) {
            try? data.write(to: sessionURL, options: .atomic)
        }
    }

    private func restoreSession() {
        guard let data = try? Data(contentsOf: sessionURL),
              let snap = try? JSONDecoder().decode(SavedPlaybackSession.self, from: data),
              !snap.items.isEmpty else { return }
        queue = snap.items.filter(\.playable)
        guard !queue.isEmpty else { return }
        if let idx = snap.currentIndex {
            currentIndex = min(max(0, idx), queue.count - 1)
        } else {
            currentIndex = 0
        }
        contextTitle = snap.contextTitle
        position = max(0, snap.positionSecs)
        pendingResumeSeek = snap.positionSecs > 2 ? snap.positionSecs : nil
        hasLoadedCurrentItem = false
    }

    // MARK: - Offline Downloads

    func isDownloaded(_ videoId: String) -> Bool {
        downloads.contains(where: { $0.item.videoId == videoId })
    }

    func downloadAll(_ items: [MusicItem]) {
        let targets = items.filter { $0.playable && !isDownloaded($0.videoId) && !downloadingIDs.contains($0.videoId) }
        guard !targets.isEmpty else { return }
        for item in targets {
            enqueueDownloadEntry(item, totalBytes: nil)
        }
        Task {
            for item in targets {
                guard activeDownloads.contains(where: { $0.id == item.videoId }) else { continue }
                await downloadSingle(item)
            }
        }
    }

    func toggleDownload(for item: MusicItem) {
        if isDownloaded(item.videoId) {
            removeDownload(videoId: item.videoId)
            return
        }
        enqueueDownloadEntry(item, totalBytes: nil)
        downloadTasks[item.videoId]?.cancel()
        downloadTasks[item.videoId] = Task { await downloadSingle(item) }
    }

    func cancelDownload(videoId: String) {
        downloadTasks[videoId]?.cancel()
        downloadTasks.removeValue(forKey: videoId)
        downloadingIDs.remove(videoId)
        activeDownloads.removeAll(where: { $0.id == videoId })
    }

    func retryDownload(item: MusicItem) {
        enqueueDownloadEntry(item, totalBytes: nil)
        downloadTasks[item.videoId]?.cancel()
        downloadTasks[item.videoId] = Task { await downloadSingle(item) }
    }

    private func enqueueDownloadEntry(_ item: MusicItem, totalBytes: UInt64?) {
        if let idx = activeDownloads.firstIndex(where: { $0.id == item.videoId }) {
            activeDownloads[idx].bytesReceived = 0
            activeDownloads[idx].totalBytes = totalBytes
            activeDownloads[idx].error = nil
        } else {
            activeDownloads.append(ActiveDownload(item: item, bytesReceived: 0, totalBytes: totalBytes, error: nil))
        }
    }

    private func downloadSingle(_ item: MusicItem) async {
        guard !downloadingIDs.contains(item.videoId), !isDownloaded(item.videoId) else { return }
        downloadingIDs.insert(item.videoId)
        defer {
            downloadingIDs.remove(item.videoId)
            downloadTasks.removeValue(forKey: item.videoId)
        }
        let activeQuality = quality
        let activeCookie = cookie
        do {
            let stream = try await CoreBridge.resolveStream(
                videoId: item.videoId,
                quality: activeQuality,
                cookie: activeCookie
            )
            try Task.checkCancellation()
            guard let url = URL(string: stream.url), let dest = localAudioURL(for: item.videoId) else { return }
            if let idx = activeDownloads.firstIndex(where: { $0.id == item.videoId }) {
                activeDownloads[idx].totalBytes = stream.contentLength
            }
            var req = URLRequest(url: url)
            req.setValue(stream.userAgent, forHTTPHeaderField: "User-Agent")
            let (asyncBytes, resp) = try await URLSession.shared.bytes(for: req)
            if let http = resp as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
                throw NSError(
                    domain: "CobhamDownload",
                    code: http.statusCode,
                    userInfo: [NSLocalizedDescriptionKey: "Download failed (HTTP \(http.statusCode))"]
                )
            }
            let expected = resp.expectedContentLength > 0 ? UInt64(resp.expectedContentLength) : stream.contentLength
            if let expected, let idx = activeDownloads.firstIndex(where: { $0.id == item.videoId }) {
                activeDownloads[idx].totalBytes = expected
            }

            var data = Data(capacity: Int(expected ?? 4_000_000))
            var lastReported = 0
            for try await byte in asyncBytes {
                try Task.checkCancellation()
                data.append(byte)
                if data.count - lastReported >= 32 * 1024 {
                    lastReported = data.count
                    if let idx = activeDownloads.firstIndex(where: { $0.id == item.videoId }) {
                        activeDownloads[idx].bytesReceived = UInt64(data.count)
                    }
                }
            }
            guard !data.isEmpty else { return }
            try FileManager.default.createDirectory(at: downloadsDir, withIntermediateDirectories: true)
            try data.write(to: dest, options: .atomic)
            let entry = DownloadedItem(item: item, durationSecs: stream.durationSecs, sizeBytes: UInt64(data.count))
            downloads.removeAll(where: { $0.item.videoId == item.videoId })
            downloads.insert(entry, at: 0)
            saveDownloadsIndex()
            activeDownloads.removeAll(where: { $0.id == item.videoId })
        } catch is CancellationError {
            activeDownloads.removeAll(where: { $0.id == item.videoId })
        } catch {
            if let idx = activeDownloads.firstIndex(where: { $0.id == item.videoId }) {
                activeDownloads[idx].error = error.localizedDescription
            }
            errorMessage = error.localizedDescription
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
            MPNowPlayingInfoPropertyPlaybackRate: isPlaying ? Double(playbackSpeed) : 0.0,
        ]
        MPNowPlayingInfoCenter.default().nowPlayingInfo = info

        let sizedThumb = ImageURL.sized(item.thumbnail, width: 600, height: 600)
        if let url = URL(string: sizedThumb) {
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
        info[MPNowPlayingInfoPropertyPlaybackRate] = isPlaying ? Double(playbackSpeed) : 0.0
        MPNowPlayingInfoCenter.default().nowPlayingInfo = info
    }
}
