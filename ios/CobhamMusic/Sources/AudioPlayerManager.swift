import AVFoundation
import Foundation
import MediaPlayer
import SwiftUI
import UIKit

private struct DownloadHTTPStatusError: LocalizedError {
    let statusCode: Int
    var errorDescription: String? { "Download failed (HTTP \(statusCode))" }
}

private struct DownloadTruncatedError: LocalizedError {
    let received: UInt64
    let expected: UInt64
    var errorDescription: String? { "Download truncated (\(received) / \(expected) bytes)" }
}

/// Streams delegate reporting download progress back without per-byte allocations,
/// thread-safely throttled to prevent main-thread SwiftUI redraw storms.
private final class DownloadProgressDelegate: NSObject, URLSessionDownloadDelegate {
    private let onProgress: (UInt64, UInt64?) -> Void
    private let expectedContentLength: UInt64?
    private let minReportInterval: TimeInterval
    private let lock = NSLock()
    private var lastReportUptime: TimeInterval = 0
    private var continuation: CheckedContinuation<URL, Error>?
    private var pendingResult: Result<URL, Error>?
    private var finished = false

    init(
        expectedContentLength: UInt64? = nil,
        minReportInterval: TimeInterval = 0.25,
        onProgress: @escaping (UInt64, UInt64?) -> Void
    ) {
        self.expectedContentLength = expectedContentLength
        self.minReportInterval = minReportInterval
        self.onProgress = onProgress
    }

    private func complete(_ result: Result<URL, Error>) {
        lock.lock()
        guard !finished else {
            lock.unlock()
            return
        }
        finished = true
        let cont = continuation
        continuation = nil
        if cont == nil {
            pendingResult = result
        }
        lock.unlock()
        if let cont {
            switch result {
            case .success(let url):
                cont.resume(returning: url)
            case .failure(let error):
                cont.resume(throwing: error)
            }
        }
    }

    func awaitFile(task: URLSessionDownloadTask) async throws -> URL {
        try Task.checkCancellation()
        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { cont in
                lock.lock()
                if finished, let result = pendingResult {
                    pendingResult = nil
                    lock.unlock()
                    switch result {
                    case .success(let url):
                        cont.resume(returning: url)
                    case .failure(let error):
                        cont.resume(throwing: error)
                    }
                    return
                }
                self.continuation = cont
                lock.unlock()
                task.resume()
            }
        } onCancel: {
            task.cancel()
        }
    }

    func urlSession(
        _ session: URLSession,
        downloadTask: URLSessionDownloadTask,
        didWriteData bytesWritten: Int64,
        totalBytesWritten: Int64,
        totalBytesExpectedToWrite: Int64
    ) {
        let written = UInt64(max(0, totalBytesWritten))
        let expected: UInt64? = totalBytesExpectedToWrite > 0
            ? UInt64(totalBytesExpectedToWrite)
            : expectedContentLength
        let now = ProcessInfo.processInfo.systemUptime
        let shouldReport: Bool
        lock.lock()
        if now - lastReportUptime >= minReportInterval || (expected != nil && written >= expected!) {
            lastReportUptime = now
            shouldReport = true
        } else {
            shouldReport = false
        }
        lock.unlock()
        if shouldReport {
            onProgress(written, expected)
        }
    }

    func urlSession(
        _ session: URLSession,
        downloadTask: URLSessionDownloadTask,
        didFinishDownloadingTo location: URL
    ) {
        if let http = downloadTask.response as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
            complete(.failure(DownloadHTTPStatusError(statusCode: http.statusCode)))
            return
        }
        // Move atomically out of URLSession's ephemeral location (O(1) rename on APFS)
        // with copy fallback only if crossing volumes.
        let tempCopy = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString + ".m4a")
        do {
            do {
                try FileManager.default.moveItem(at: location, to: tempCopy)
            } catch {
                try FileManager.default.copyItem(at: location, to: tempCopy)
            }
            let attrs = try? FileManager.default.attributesOfItem(atPath: tempCopy.path)
            let actualSize = (attrs?[.size] as? NSNumber)?.uint64Value ?? 0
            if actualSize == 0 {
                try? FileManager.default.removeItem(at: tempCopy)
                complete(.failure(NSError(
                    domain: "CobhamDownload",
                    code: -2,
                    userInfo: [NSLocalizedDescriptionKey: "Downloaded audio file was empty"]
                )))
                return
            }
            let responseExpected: UInt64? = downloadTask.countOfBytesExpectedToReceive > 0
                ? UInt64(downloadTask.countOfBytesExpectedToReceive)
                : expectedContentLength
            if let exp = responseExpected, exp > 1_100_000, actualSize < (exp * 9) / 10 {
                try? FileManager.default.removeItem(at: tempCopy)
                complete(.failure(DownloadTruncatedError(received: actualSize, expected: exp)))
                return
            }
            complete(.success(tempCopy))
        } catch {
            try? FileManager.default.removeItem(at: tempCopy)
            complete(.failure(error))
        }
    }

    func urlSession(
        _ session: URLSession,
        task: URLSessionTask,
        didCompleteWithError error: Error?
    ) {
        if let error {
            complete(.failure(error))
        } else {
            // Safety net: ensures the continuation can never hang if didFinishDownloadingTo wasn't invoked.
            complete(.failure(NSError(
                domain: "CobhamDownload",
                code: -1,
                userInfo: [NSLocalizedDescriptionKey: "Download ended without audio data"]
            )))
        }
    }
}

/// Isolated observable store for active download byte-progress so progress ticks re-render
/// ONLY `DownloadsView` instead of invalidating the root `AudioPlayerManager` across all tabs.
@MainActor
final class DownloadProgressStore: ObservableObject {
    @Published private(set) var activeDownloads: [ActiveDownload] = []

    func contains(videoId: String) -> Bool {
        activeDownloads.contains(where: { $0.id == videoId })
    }

    func entry(for videoId: String) -> ActiveDownload? {
        activeDownloads.first(where: { $0.id == videoId })
    }

    func enqueue(_ item: MusicItem, totalBytes: UInt64?, folderId: String?, folderName: String?) {
        enqueueBatch([item], totalBytes: totalBytes, folderId: folderId, folderName: folderName)
    }

    /// Inserts or resets entries in a single O(N) mutation (1 SwiftUI update total).
    func enqueueBatch(_ items: [MusicItem], totalBytes: UInt64? = nil, folderId: String?, folderName: String?) {
        guard !items.isEmpty else { return }
        var updated = activeDownloads
        var indexById: [String: Int] = Dictionary(
            uniqueKeysWithValues: updated.enumerated().map { ($0.element.id, $0.offset) }
        )
        for item in items {
            let entry = ActiveDownload(
                item: item,
                bytesReceived: 0,
                totalBytes: totalBytes,
                folderId: folderId,
                folderName: folderName,
                error: nil
            )
            if let idx = indexById[item.videoId] {
                updated[idx] = entry
            } else {
                indexById[item.videoId] = updated.count
                updated.append(entry)
            }
        }
        activeDownloads = updated
    }

    func setTotalBytes(videoId: String, totalBytes: UInt64?) {
        guard let totalBytes, let idx = activeDownloads.firstIndex(where: { $0.id == videoId }) else { return }
        var entry = activeDownloads[idx]
        guard entry.totalBytes != totalBytes else { return }
        entry.totalBytes = totalBytes
        activeDownloads[idx] = entry
    }

    func updateProgress(videoId: String, bytesReceived: UInt64, totalBytes: UInt64?) {
        guard let idx = activeDownloads.firstIndex(where: { $0.id == videoId }) else { return }
        var entry = activeDownloads[idx]
        let nextTotal = totalBytes ?? entry.totalBytes
        guard entry.bytesReceived != bytesReceived || entry.totalBytes != nextTotal else { return }
        entry.bytesReceived = bytesReceived
        entry.totalBytes = nextTotal
        activeDownloads[idx] = entry
    }

    func setError(videoId: String, message: String) {
        guard let idx = activeDownloads.firstIndex(where: { $0.id == videoId }) else { return }
        var entry = activeDownloads[idx]
        entry.error = message
        activeDownloads[idx] = entry
    }

    func remove(videoId: String) {
        guard activeDownloads.contains(where: { $0.id == videoId }) else { return }
        activeDownloads.removeAll(where: { $0.id == videoId })
    }
}

/// Manages iOS background audio/video playback, `AVAudioEngine` DSP (6-band EQ + Pitch/Transpose),
/// SponsorBlock auto-skipping, Lock Screen / Dynamic Island metadata, shuffle deck, Keychain-backed
/// session state, fast multi-song offline downloads with folder grouping, and four-locale i18n.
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
    @Published var keptCollections: [KeptCollection] = []
    let downloadProgress = DownloadProgressStore()
    private var downloadedIDs: Set<String> = []
    private let ioQueue = DispatchQueue(label: "com.cobham.music.downloads.io", qos: .utility)

    @Published var videoMode: Bool = false
    @Published var pendingVideoMode: Bool?
    @Published var isSwitchingVideoMode: Bool = false
    @Published var currentVideoHlsUrl: String?
    var canPlayVideo: Bool { currentVideoHlsUrl != nil }

    @Published var sponsorSegments: [SponsorSegment] = []
    @Published var sponsorToast: String?
    private var skippedSegments: Set<String> = []

    @Published var eqPayload: EqPresetsPayload?
    @Published var dspEngineMode: DspEngineMode = .inactive
    @Published var eqConfig: EqConfig = {
        if let data = UserDefaults.standard.data(forKey: "eq_config"),
           let decoded = try? JSONDecoder().decode(EqConfig.self, from: data) {
            return decoded
        }
        return EqConfig()
    }() {
        didSet {
            if let data = try? JSONEncoder().encode(eqConfig) {
                UserDefaults.standard.set(data, forKey: "eq_config")
            }
            applyDspOrPromoteEngine()
        }
    }

    @Published var spaceConfig: AcousticSpaceConfig = {
        if let data = UserDefaults.standard.data(forKey: "space_config"),
           let decoded = try? JSONDecoder().decode(AcousticSpaceConfig.self, from: data) {
            return decoded
        }
        return AcousticSpaceConfig()
    }() {
        didSet {
            if let data = try? JSONEncoder().encode(spaceConfig) {
                UserDefaults.standard.set(data, forKey: "space_config")
            }
            applyDspOrPromoteEngine()
        }
    }

    @Published var pitchSemitones: Int = {
        let v = UserDefaults.standard.integer(forKey: "pitch_semitones")
        return min(max(v, -12), 12)
    }() {
        didSet {
            let clamped = min(max(pitchSemitones, -12), 12)
            UserDefaults.standard.set(clamped, forKey: "pitch_semitones")
            applyDspOrPromoteEngine()
        }
    }

    @Published var sponsorBlockEnabled: Bool = {
        if UserDefaults.standard.object(forKey: "sponsorblock_enabled") == nil { return true }
        return UserDefaults.standard.bool(forKey: "sponsorblock_enabled")
    }() {
        didSet {
            UserDefaults.standard.set(sponsorBlockEnabled, forKey: "sponsorblock_enabled")
        }
    }

    @Published var accentPreset: AccentPreset = AccentPreset.saved {
        didSet {
            UserDefaults.standard.set(accentPreset.rawValue, forKey: "accent_preset")
            syncAppTheme()
        }
    }

    @Published var themeCatalog: ThemeCatalogPayload?
    @Published var occasionCatalog: [OccasionSpec] = []
    @Published var activeOccasionResult: ActiveOccasionResult?
    @Published var themeRevision: Int = 0

    @Published var themePresetId: String = {
        UserDefaults.standard.string(forKey: "theme_preset_id") ?? "cobham_music"
    }() {
        didSet {
            UserDefaults.standard.set(themePresetId, forKey: "theme_preset_id")
            syncAppTheme()
        }
    }

    @Published var appearanceMode: AppearanceMode = {
        let raw = UserDefaults.standard.string(forKey: "appearance_mode") ?? "dark"
        return AppearanceMode(rawValue: raw) ?? .dark
    }() {
        didSet {
            UserDefaults.standard.set(appearanceMode.rawValue, forKey: "appearance_mode")
            syncAppTheme()
        }
    }

    @Published var dynamicCoverAccent: Bool = {
        UserDefaults.standard.bool(forKey: "dynamic_cover_accent")
    }() {
        didSet {
            UserDefaults.standard.set(dynamicCoverAccent, forKey: "dynamic_cover_accent")
            syncAppTheme()
        }
    }

    @Published var nowPlayingStyle: NowPlayingStyleOption = {
        let raw = UserDefaults.standard.string(forKey: "now_playing_style") ?? "carousel"
        return NowPlayingStyleOption(rawValue: raw) ?? .carousel
    }() {
        didSet {
            UserDefaults.standard.set(nowPlayingStyle.rawValue, forKey: "now_playing_style")
        }
    }

    @Published var selectedAppIcon: AppIconOption = AppIconOption.current
    @Published var selectedSeasonalHomeIcon: SeasonalHomeIcon? = SeasonalHomeIcon.current

    @Published var seasonalMode: SeasonalModeOption = {
        let raw = UserDefaults.standard.string(forKey: "seasonal_mode") ?? "auto"
        return SeasonalModeOption(rawValue: raw) ?? .auto
    }() {
        didSet {
            UserDefaults.standard.set(seasonalMode.rawValue, forKey: "seasonal_mode")
            refreshActiveOccasion()
        }
    }

    @Published var seasonalManualId: String = {
        UserDefaults.standard.string(forKey: "seasonal_manual_id") ?? "tet"
    }() {
        didSet {
            UserDefaults.standard.set(seasonalManualId, forKey: "seasonal_manual_id")
            refreshActiveOccasion()
        }
    }

    @Published var effectIntensity: EffectIntensityOption = {
        let raw = UserDefaults.standard.string(forKey: "effect_intensity") ?? "medium"
        return EffectIntensityOption(rawValue: raw) ?? .medium
    }() {
        didSet {
            UserDefaults.standard.set(effectIntensity.rawValue, forKey: "effect_intensity")
        }
    }

    @Published var birthdayMonth: Int = {
        let m = UserDefaults.standard.integer(forKey: "birthday_month")
        return (0...12).contains(m) ? m : 0
    }() {
        didSet {
            UserDefaults.standard.set(birthdayMonth, forKey: "birthday_month")
            refreshActiveOccasion()
        }
    }

    @Published var birthdayDay: Int = {
        let d = UserDefaults.standard.integer(forKey: "birthday_day")
        return (0...31).contains(d) ? d : 0
    }() {
        didSet {
            UserDefaults.standard.set(birthdayDay, forKey: "birthday_day")
            refreshActiveOccasion()
        }
    }

    @Published var dismissedOccasionKey: String = {
        UserDefaults.standard.string(forKey: "dismissed_occasion_key") ?? ""
    }() {
        didSet {
            UserDefaults.standard.set(dismissedOccasionKey, forKey: "dismissed_occasion_key")
        }
    }

    var activeThemePreset: ThemePresetSpec {
        themeCatalog?.presets.first(where: { $0.id == themePresetId }) ?? .fallbackDefault
    }

    var resolvedIsLight: Bool {
        switch appearanceMode {
        case .light: return true
        case .dark: return false
        case .system:
            return UITraitCollection.current.userInterfaceStyle == .light
        }
    }

    var resolvedColorScheme: ColorScheme? {
        appearanceMode.preferredColorScheme
    }

    var accent: Color {
        if dynamicCoverAccent {
            return ambientPalette.vibrantAccent
        }
        return accentPreset.color
    }

    var activeOccasion: OccasionSpec? {
        activeOccasionResult?.occasion
    }

    /// Active seasonal occasion id for in-app CobhamBrandLogo overlays (`nil` when seasonal mode is off).
    var activeLogoOccasionId: String? {
        seasonalMode == .off ? nil : activeOccasion?.id
    }

    var shouldShowOccasionBanner: Bool {
        guard let occ = activeOccasion, occ.showGreetingBanner else { return false }
        return dismissedOccasionKey != todayOccasionDismissKey(for: occ.id)
    }

    @Published var backgroundStyle: BackgroundStyle = BackgroundStyle.saved {
        didSet { UserDefaults.standard.set(backgroundStyle.rawValue, forKey: "background_style") }
    }

    @Published var autoplayEnabled: Bool = {
        if UserDefaults.standard.object(forKey: "autoplay_enabled") == nil { return true }
        return UserDefaults.standard.bool(forKey: "autoplay_enabled")
    }() {
        didSet { UserDefaults.standard.set(autoplayEnabled, forKey: "autoplay_enabled") }
    }

    @Published var restoreSessionEnabled: Bool = {
        if UserDefaults.standard.object(forKey: "restore_session_enabled") == nil { return true }
        return UserDefaults.standard.bool(forKey: "restore_session_enabled")
    }() {
        didSet { UserDefaults.standard.set(restoreSessionEnabled, forKey: "restore_session_enabled") }
    }

    @Published var preferVideoMode: Bool = {
        UserDefaults.standard.bool(forKey: "prefer_video_mode")
    }() {
        didSet { UserDefaults.standard.set(preferVideoMode, forKey: "prefer_video_mode") }
    }

    @Published var hideExplicit: Bool = {
        UserDefaults.standard.bool(forKey: "hide_explicit")
    }() {
        didSet { UserDefaults.standard.set(hideExplicit, forKey: "hide_explicit") }
    }

    @Published var miniPlayerLyrics: Bool = {
        if UserDefaults.standard.object(forKey: "mini_player_lyrics") == nil { return true }
        return UserDefaults.standard.bool(forKey: "mini_player_lyrics")
    }() {
        didSet { UserDefaults.standard.set(miniPlayerLyrics, forKey: "mini_player_lyrics") }
    }

    @Published var ambientGlowEnabled: Bool = {
        if UserDefaults.standard.object(forKey: "ambient_glow_enabled") == nil { return true }
        return UserDefaults.standard.bool(forKey: "ambient_glow_enabled")
    }() {
        didSet { UserDefaults.standard.set(ambientGlowEnabled, forKey: "ambient_glow_enabled") }
    }

    @Published var listenBrainzToken: String = KeychainStore.loadListenBrainzToken() {
        didSet { KeychainStore.saveListenBrainzToken(listenBrainzToken) }
    }

    @Published var listenBrainzUser: String = UserDefaults.standard.string(forKey: "listenbrainz_user") ?? "" {
        didSet { UserDefaults.standard.set(listenBrainzUser, forKey: "listenbrainz_user") }
    }

    private var trackStartedTimestamp: Int = 0
    private var scrobbledCurrentTrack = false

    @Published var contentCountry: ContentCountry = {
        let raw = UserDefaults.standard.string(forKey: "content_country") ?? ""
        return ContentCountry(rawValue: raw) ?? .auto
    }() {
        didSet {
            UserDefaults.standard.set(contentCountry.rawValue, forKey: "content_country")
        }
    }

    @Published var lyricsFontScale: LyricsFontScale = {
        let raw = UserDefaults.standard.string(forKey: "lyrics_font_scale") ?? "standard"
        return LyricsFontScale(rawValue: raw) ?? .standard
    }() {
        didSet { UserDefaults.standard.set(lyricsFontScale.rawValue, forKey: "lyrics_font_scale") }
    }

    @Published var lyricsCentered: Bool = {
        UserDefaults.standard.bool(forKey: "lyrics_centered")
    }() {
        didSet { UserDefaults.standard.set(lyricsCentered, forKey: "lyrics_centered") }
    }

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
    @Published var savedAccounts: [SavedGoogleAccount] = []
    @Published var activeAccountId: String? = nil
    @Published var likedIDs: Set<String> = []
    @Published var libraryRevision: Int = 0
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
            if usingProAudio {
                proAudio.applyDSP(rate: clamped, pitchSemitones: pitchSemitones, eq: eqConfig, space: spaceConfig, volume: computedGain())
            } else if isPlaying && player.currentItem != nil {
                player.rate = clamped
            }
            updateNowPlayingElapsed()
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
    var glCode: String { contentCountry.rawValue }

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

    var avPlayer: AVPlayer { player }

    private var player = AVPlayer()
    private var stagingPlayer: AVPlayer?
    private var videoSwitchTask: Task<Void, Never>?
    private var videoSwitchCancel: (@MainActor () -> Void)?
    private var videoSwitchToken: Int = 0
    private var loadGeneration: UInt64 = 0
    private let proAudio = ProAudioController()
    private var usingProAudio = false
    private var dspTimer: Timer?

    private var timeObserver: Any?
    private weak var timeObserverOwner: AVPlayer?
    private var endObserver: NSObjectProtocol?
    private var failObserver: NSObjectProtocol?
    private var interruptionObserver: NSObjectProtocol?
    private var routeObserver: NSObjectProtocol?
    private var statusObserver: NSKeyValueObservation?
    private var loadTask: Task<Void, Never>?
    private var radioTask: Task<Void, Never>?
    private var prefetchTask: Task<Void, Never>?
    private var dspCacheTask: Task<Void, Never>?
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

    private var streamCacheDir: URL {
        FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("StreamAudioCache", isDirectory: true)
    }

    private var downloadsIndexURL: URL {
        downloadsDir.appendingPathComponent("index.json")
    }

    private var keptCollectionsURL: URL {
        downloadsDir.appendingPathComponent("kept.json")
    }

    private var sessionURL: URL {
        FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("session.json")
    }

    init() {
        eqPayload = CoreBridge.eqPresets()
        themeCatalog = CoreBridge.themeCatalog()
        occasionCatalog = CoreBridge.occasionCatalog()
        syncAppTheme()
        refreshActiveOccasion()
        configureAudioSession()
        configureRemoteCommands()
        installObservers()
        proAudio.onEnded = { [weak self] in
            guard let self else { return }
            if self.sleepEndOfTrack {
                self.sleepEndOfTrack = false
                self.pause()
            } else {
                self.next(automatic: true)
            }
        }
        reloadDownloads()
        reloadKeptCollections()
        bootstrapSavedAccounts()
        if restoreSessionEnabled {
            restoreSession()
        }
        if isSignedIn {
            Task { await refreshAccount() }
        }
        Task { await syncKeptCollections() }
    }

    // MARK: - DSP, 10-Band EQ & Acoustic Spaces

    /// Applies one of the 14 shared theme presets, aligning appearance mode, dynamic accent, and Now Playing style.
    func applyThemePreset(_ preset: ThemePresetSpec) {
        themePresetId = preset.id
        appearanceMode = preset.isLight ? .light : .dark
        dynamicCoverAccent = preset.useDynamicCoverAccent
        if let style = NowPlayingStyleOption(rawValue: preset.nowPlayingStyle) {
            nowPlayingStyle = style
        }
        if !preset.useDynamicCoverAccent {
            switch preset.accentHex.uppercased() {
            case "#38BDF8", "#38B6FF", "#60A5FA", "#339EFF": accentPreset = .ocean
            case "#1ED760", "#29CC85": accentPreset = .emerald
            case "#F59E0B", "#D97706", "#FFA82E": accentPreset = .amber
            case "#A870FF": accentPreset = .violet
            case "#FF7EB6", "#EC4899": accentPreset = .sakura
            case "#FBBF24", "#FACC15": accentPreset = .gold
            default: accentPreset = .crimson
            }
        }
        syncAppTheme()
    }

    func syncAppTheme() {
        AppTheme.apply(
            preset: activeThemePreset,
            isLightMode: resolvedIsLight,
            resolvedAccent: accent
        )
        themeRevision &+= 1
    }

    func refreshActiveOccasion() {
        let comps = Calendar.current.dateComponents([.year, .month, .day], from: Date())
        let year = Int32(comps.year ?? 2025)
        let month = UInt8(max(1, min(12, comps.month ?? 1)))
        let day = UInt8(max(1, min(31, comps.day ?? 1)))
        activeOccasionResult = CoreBridge.activeOccasion(
            year: year,
            month: month,
            day: day,
            mode: seasonalMode.rawValue,
            manualId: seasonalManualId,
            birthdayMonth: UInt8(max(0, min(12, birthdayMonth))),
            birthdayDay: UInt8(max(0, min(31, birthdayDay)))
        )
    }

    func dismissOccasionBanner() {
        guard let occ = activeOccasion else { return }
        dismissedOccasionKey = todayOccasionDismissKey(for: occ.id)
    }

    private func todayOccasionDismissKey(for id: String) -> String {
        let comps = Calendar.current.dateComponents([.year, .month, .day], from: Date())
        return "\(comps.year ?? 0)-\(comps.month ?? 0)-\(comps.day ?? 0):\(id)"
    }

    var hasActiveDsp: Bool {
        eqConfig.enabled || spaceConfig.isActive || pitchSemitones != 0
    }

    private var needsProAudioDSP: Bool {
        !videoMode && pendingVideoMode != true && hasActiveDsp
    }

    private func refreshDspEngineMode() {
        if videoMode {
            dspEngineMode = hasActiveDsp ? .videoBypass : .inactive
        } else if usingProAudio {
            dspEngineMode = proAudio.isStreaming ? .streaming : .offline
        } else {
            dspEngineMode = .inactive
        }
    }

    func selectEqPreset(_ presetId: String) {
        let presets = eqPayload?.presets ?? EqConfig.fallbackPresets
        if let match = presets.first(where: { $0.id == presetId }) {
            eqConfig = EqConfig(
                enabled: presetId != "flat",
                presetId: presetId,
                bands: match.gains,
                preventClipping: eqConfig.preventClipping
            )
        }
    }

    func setEqBand(index: Int, db: Float) {
        var bands = EqConfig.normalizedBands(eqConfig.bands)
        guard bands.indices.contains(index) else { return }
        bands[index] = min(max(db, -12), 12)
        var next = eqConfig
        next.bands = bands
        next.presetId = "custom"
        next.enabled = true
        eqConfig = next
    }

    func resetEq() {
        eqConfig = EqConfig(preventClipping: eqConfig.preventClipping)
    }

    func selectSpace(_ spaceId: String) {
        let spaces = eqPayload?.spaces ?? AcousticSpaceConfig.fallbackSpaces
        if let match = spaces.first(where: { $0.id == spaceId }) {
            spaceConfig = AcousticSpaceConfig(
                spaceId: match.id,
                reverbMix: match.defaultReverbMix,
                echoMix: match.defaultEchoMix,
                echoDelaySecs: match.echoDelaySecs,
                echoFeedback: match.echoFeedback
            )
        } else if spaceId == "off" {
            spaceConfig = AcousticSpaceConfig()
        }
    }

    func setReverbMix(_ mix: Float) {
        var next = spaceConfig
        next.reverbMix = min(max(mix, 0), 100)
        if next.reverbMix >= 0.5 && next.spaceId == "off" {
            next.spaceId = "hall"
        }
        spaceConfig = next
    }

    func setEchoMix(_ mix: Float) {
        var next = spaceConfig
        next.echoMix = min(max(mix, 0), 100)
        spaceConfig = next
    }

    func resetSpace() {
        spaceConfig = AcousticSpaceConfig()
    }

    private func computedGain() -> Float {
        guard normalizeVolume, let db = currentLoudnessDb, db.isFinite else {
            return 1.0
        }
        let corrDb = min(0.0, max(-12.0, -db))
        let gain = Float(pow(10.0, corrDb / 20.0))
        return min(max(gain, 0.2), 1.0)
    }

    private func applyLoudnessVolume() {
        let vol = computedGain()
        if usingProAudio {
            proAudio.applyDSP(rate: playbackSpeed, pitchSemitones: pitchSemitones, eq: eqConfig, space: spaceConfig, volume: vol)
        } else {
            player.volume = vol
        }
    }

    private func applyDspOrPromoteEngine() {
        let vol = computedGain()
        if usingProAudio {
            proAudio.applyDSP(rate: playbackSpeed, pitchSemitones: pitchSemitones, eq: eqConfig, space: spaceConfig, volume: vol)
            refreshDspEngineMode()
            return
        }
        refreshDspEngineMode()
        guard needsProAudioDSP, player.currentItem != nil, let cur = current else { return }
        let generation = loadGeneration
        if let local = resolvedLocalPlayableURL(for: cur.videoId) {
            promoteToProAudio(fileURL: local, trackId: cur.videoId, generation: generation, startAt: livePlaybackPosition())
        } else if let cached = cachedStream(for: cur.videoId) {
            promoteStreamToProAudio(stream: cached, videoId: cur.videoId, generation: generation)
        }
    }

    private func promoteToProAudio(
        fileURL: URL,
        trackId: String,
        generation: UInt64,
        startAt: Double
    ) {
        guard current?.videoId == trackId,
              loadGeneration == generation,
              !videoMode,
              pendingVideoMode != true,
              player.currentItem != nil else { return }
        let wasPlaying = isPlaying
        let effectiveStart = pendingResumeSeek ?? startAt
        do {
            // Prepare & schedule on ProAudio first without starting output; only tear down AVPlayer
            // once ProAudio is guaranteed ready, ensuring zero overlap and zero silent failure.
            let dur = try proAudio.load(
                fileURL: fileURL,
                startAt: effectiveStart,
                autoPlay: false,
                rate: playbackSpeed,
                pitchSemitones: pitchSemitones,
                eq: eqConfig,
                space: spaceConfig,
                volume: computedGain()
            )
            pendingResumeSeek = nil
            statusObserver?.invalidate()
            statusObserver = nil
            player.pause()
            player.cancelPendingPrerolls()
            player.replaceCurrentItem(with: nil)
            usingProAudio = true
            refreshDspEngineMode()
            isLoading = false
            if dur.isFinite && dur > 0 {
                duration = dur
            }
            position = effectiveStart
            if wasPlaying {
                try? AVAudioSession.sharedInstance().setActive(true)
                proAudio.play()
                isPlaying = true
            } else {
                isPlaying = false
            }
            startDspTimerIfNeeded()
            updateNowPlayingInfo()
        } catch {
            proAudio.stop()
            usingProAudio = false
            refreshDspEngineMode()
        }
    }

    /// Promotes a live online stream from `AVPlayer` into the real-time Rust HLS PCM + `AVAudioEngine`
    /// DSP pipeline at the exact live playback timestamp (~150-250ms, zero full-file download wait).
    private func promoteStreamToProAudio(stream: ResolvedStream, videoId: String, generation: UInt64) {
        dspCacheTask?.cancel()
        if let hls = stream.hlsUrl, !hls.isEmpty {
            let ua = stream.userAgent
            dspCacheTask = Task {
                guard !Task.isCancelled, loadGeneration == generation else { return }
                let targetStart = self.livePlaybackPosition() + (self.isPlaying ? 0.18 : 0.0)
                do {
                    let prepared = try await ProAudioController.prepareStream(
                        hlsURL: hls,
                        userAgent: ua,
                        startAt: targetStart
                    )
                    guard !Task.isCancelled,
                          self.loadGeneration == generation,
                          self.current?.videoId == videoId,
                          self.needsProAudioDSP,
                          !self.usingProAudio else {
                        CoreBridge.closeAudioStream(handle: prepared.handle)
                        return
                    }
                    let wasPlaying = self.isPlaying
                    let dur = try self.proAudio.attachPreparedStream(
                        prepared,
                        autoPlay: false,
                        rate: self.playbackSpeed,
                        pitchSemitones: self.pitchSemitones,
                        eq: self.eqConfig,
                        space: self.spaceConfig,
                        volume: self.computedGain()
                    )
                    self.statusObserver?.invalidate()
                    self.statusObserver = nil
                    self.player.pause()
                    self.player.cancelPendingPrerolls()
                    self.player.replaceCurrentItem(with: nil)
                    self.pendingResumeSeek = nil
                    self.usingProAudio = true
                    self.refreshDspEngineMode()
                    self.isLoading = false
                    if dur.isFinite && dur > 0 {
                        self.duration = dur
                    }
                    self.position = prepared.actualStartSecs
                    if wasPlaying {
                        try? AVAudioSession.sharedInstance().setActive(true)
                        self.proAudio.play()
                        self.isPlaying = true
                    } else {
                        self.isPlaying = false
                    }
                    self.startDspTimerIfNeeded()
                    self.updateNowPlayingInfo()
                } catch {
                    self.proAudio.stop()
                    self.usingProAudio = false
                    self.refreshDspEngineMode()
                    // Fall back to direct MP4 caching if HLS streaming decode failed.
                    if !Task.isCancelled, self.loadGeneration == generation,
                       !stream.url.contains(".m3u8") {
                        self.cacheStreamForProAudio(stream: stream, videoId: videoId, generation: generation)
                    }
                }
            }
            return
        }
        if !stream.url.contains(".m3u8") {
            cacheStreamForProAudio(stream: stream, videoId: videoId, generation: generation)
        }
    }

    private func cacheStreamForProAudio(stream: ResolvedStream, videoId: String, generation: UInt64) {
        guard !stream.url.contains(".m3u8"), let url = URL(string: stream.url) else { return }
        dspCacheTask?.cancel()
        let dest = streamCacheURL(for: videoId)
        dspCacheTask = Task {
            guard !Task.isCancelled, loadGeneration == generation else { return }
            if let dest, FileManager.default.fileExists(atPath: dest.path) {
                if current?.videoId == videoId, loadGeneration == generation, needsProAudioDSP, !usingProAudio {
                    promoteToProAudio(fileURL: dest, trackId: videoId, generation: generation, startAt: livePlaybackPosition())
                }
                return
            }
            guard let dest else { return }
            var req = URLRequest(url: url)
            req.setValue(stream.userAgent, forHTTPHeaderField: "User-Agent")
            let config = URLSessionConfiguration.default
            let delegate = DownloadProgressDelegate { _, _ in }
            let session = URLSession(configuration: config, delegate: delegate, delegateQueue: nil)
            defer { session.finishTasksAndInvalidate() }
            do {
                let tmp = try await delegate.awaitFile(task: session.downloadTask(with: req))
                guard !Task.isCancelled, loadGeneration == generation else {
                    try? FileManager.default.removeItem(at: tmp)
                    return
                }
                try FileManager.default.createDirectory(at: streamCacheDir, withIntermediateDirectories: true)
                if FileManager.default.fileExists(atPath: dest.path) {
                    try? FileManager.default.removeItem(at: dest)
                }
                try FileManager.default.moveItem(at: tmp, to: dest)
                pruneStreamCacheIfNeeded()
                if !Task.isCancelled, loadGeneration == generation, current?.videoId == videoId,
                   needsProAudioDSP, !usingProAudio {
                    promoteToProAudio(fileURL: dest, trackId: videoId, generation: generation, startAt: livePlaybackPosition())
                }
            } catch {
                // Keep streaming via AVPlayer silently if direct audio cache fails.
            }
        }
    }

    private func streamCacheURL(for videoId: String) -> URL? {
        guard isValidId(videoId) else { return nil }
        return streamCacheDir.appendingPathComponent("\(videoId).m4a")
    }

    private func resolvedLocalPlayableURL(for videoId: String) -> URL? {
        if let dl = localAudioURL(for: videoId), FileManager.default.fileExists(atPath: dl.path) {
            return dl
        }
        if let sc = streamCacheURL(for: videoId), FileManager.default.fileExists(atPath: sc.path) {
            return sc
        }
        return nil
    }

    private func pruneStreamCacheIfNeeded() {
        guard let urls = try? FileManager.default.contentsOfDirectory(
            at: streamCacheDir,
            includingPropertiesForKeys: [.fileSizeKey, .contentModificationDateKey],
            options: .skipsHiddenFiles
        ) else { return }
        var total: UInt64 = 0
        var entries: [(URL, UInt64, Date)] = []
        for u in urls {
            let vals = try? u.resourceValues(forKeys: [.fileSizeKey, .contentModificationDateKey])
            let sz = UInt64(max(0, vals?.fileSize ?? 0))
            let dt = vals?.contentModificationDate ?? Date.distantPast
            total += sz
            entries.append((u, sz, dt))
        }
        let maxBytes: UInt64 = 250 * 1024 * 1024
        guard total > maxBytes else { return }
        entries.sort { $0.2 < $1.2 }
        for (u, sz, _) in entries where total > maxBytes {
            try? FileManager.default.removeItem(at: u)
            total -= sz
        }
    }

    private func startDspTimerIfNeeded() {
        dspTimer?.invalidate()
        dspTimer = Timer.scheduledTimer(withTimeInterval: 0.2, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                guard let self, self.usingProAudio, self.isPlaying else { return }
                let sec = self.proAudio.currentPosition()
                if sec.isFinite && sec >= 0 {
                    self.handleTick(sec: sec)
                }
            }
        }
    }

    // MARK: - Video Mode Switching

    private func livePlaybackPosition() -> Double {
        if usingProAudio {
            let sec = proAudio.currentPosition()
            return (sec.isFinite && sec >= 0) ? sec : position
        }
        let sec = player.currentTime().seconds
        return (sec.isFinite && sec >= 0) ? sec : position
    }

    /// Guarantees at most one audio engine can ever emit audio by silencing and clearing
    /// `AVPlayer`, any pending video-switch staging player, and `ProAudioController`.
    private func stopAllPlaybackEngines() {
        cancelPendingVideoSwitch()
        statusObserver?.invalidate()
        statusObserver = nil
        player.pause()
        player.cancelPendingPrerolls()
        player.replaceCurrentItem(with: nil)
        proAudio.stop()
        usingProAudio = false
        dspTimer?.invalidate()
        dspTimer = nil
        refreshDspEngineMode()
    }

    private func cancelPendingVideoSwitch() {
        videoSwitchToken += 1
        videoSwitchTask?.cancel()
        videoSwitchTask = nil
        let cancel = videoSwitchCancel
        videoSwitchCancel = nil
        cancel?()
        if let stage = stagingPlayer {
            stage.isMuted = true
            stage.pause()
            stage.cancelPendingPrerolls()
            stage.replaceCurrentItem(with: nil)
        }
        stagingPlayer = nil
        pendingVideoMode = nil
        isSwitchingVideoMode = false
    }

    private func waitForReady(_ pItem: AVPlayerItem, token: Int, timeoutSeconds: Double = 12) async -> Bool {
        if pItem.status == .readyToPlay { return true }
        if pItem.status == .failed { return false }
        final class WaitState: @unchecked Sendable {
            var done = false
            var observer: NSKeyValueObservation?
            var timeoutTask: Task<Void, Never>?
        }
        return await withCheckedContinuation { continuation in
            let state = WaitState()
            let complete: @MainActor (Bool) -> Void = { [weak self] ok in
                guard !state.done else { return }
                state.done = true
                state.observer?.invalidate()
                state.observer = nil
                state.timeoutTask?.cancel()
                state.timeoutTask = nil
                if let self, self.videoSwitchToken == token {
                    self.videoSwitchCancel = nil
                }
                continuation.resume(returning: ok)
            }
            self.videoSwitchCancel = {
                complete(false)
            }
            state.timeoutTask = Task { @MainActor in
                try? await Task.sleep(nanoseconds: UInt64(timeoutSeconds * 1_000_000_000))
                complete(false)
            }
            state.observer = pItem.observe(\.status, options: [.new]) { item, _ in
                let st = item.status
                guard st == .readyToPlay || st == .failed else { return }
                Task { @MainActor in
                    complete(st == .readyToPlay)
                }
            }
        }
    }

    private func seekAsync(on targetPlayer: AVPlayer, to time: CMTime) async -> Bool {
        await withCheckedContinuation { continuation in
            targetPlayer.seek(to: time, toleranceBefore: .zero, toleranceAfter: .zero) { finished in
                continuation.resume(returning: finished)
            }
        }
    }

    private func prerollAsync(on targetPlayer: AVPlayer, rate: Float) async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            targetPlayer.preroll(atRate: max(0.5, rate)) { _ in
                continuation.resume()
            }
        }
    }

    func setVideoMode(_ enabled: Bool) {
        let targetState = pendingVideoMode ?? videoMode
        guard targetState != enabled else { return }
        if enabled && !canPlayVideo { return }
        guard let item = current, let stream = cachedStream(for: item.videoId) else { return }

        // If user taps back to the currently active mode while staging, just cancel staging cleanly.
        if videoMode == enabled {
            cancelPendingVideoSwitch()
            return
        }

        cancelPendingVideoSwitch()
        let token = videoSwitchToken
        let generation = loadGeneration
        let trackId = item.videoId

        // Fast zero-network path when switching from Video to local/cached Audio with DSP enabled.
        if !enabled && hasActiveDsp, let local = resolvedLocalPlayableURL(for: trackId) {
            let livePos = livePlaybackPosition()
            videoMode = false
            promoteToProAudio(
                fileURL: local,
                trackId: trackId,
                generation: generation,
                startAt: livePos
            )
            if usingProAudio {
                return
            }
            videoMode = true
        }

        let targetURLString: String? = enabled
            ? stream.videoHlsUrl
            : (stream.hlsUrl ?? stream.url)
        guard let urlStr = targetURLString, let targetURL = URL(string: urlStr) else { return }

        if enabled {
            dspCacheTask?.cancel()
            dspCacheTask = nil
        }

        pendingVideoMode = enabled
        isSwitchingVideoMode = true

        // Stage the target AVPlayerItem silently on a muted staging player while the active stream
        // continues playing without any interruption; once buffered, pre-seeked and prerolled at the
        // live playback timestamp, swap atomically so there is no audible pause/stutter.
        let stage = AVPlayer()
        stage.isMuted = true
        stage.volume = computedGain()
        stage.automaticallyWaitsToMinimizeStalling = true
        let pItem = makePlayerItem(url: targetURL, userAgent: stream.userAgent)
        pItem.preferredForwardBufferDuration = 4
        stagingPlayer = stage
        stage.replaceCurrentItem(with: pItem)

        videoSwitchTask = Task { [weak self] in
            let cleanupStage = {
                stage.isMuted = true
                stage.pause()
                stage.cancelPendingPrerolls()
                stage.replaceCurrentItem(with: nil)
            }
            guard let self else {
                cleanupStage()
                return
            }
            let ready = await self.waitForReady(pItem, token: token)
            guard ready, !Task.isCancelled, self.videoSwitchToken == token,
                  self.loadGeneration == generation, self.current?.videoId == trackId else {
                cleanupStage()
                if self.videoSwitchToken == token {
                    self.cancelPendingVideoSwitch()
                }
                return
            }

            let wasPlaying = self.isPlaying
            let initialTarget = self.livePlaybackPosition() + (wasPlaying ? 0.22 : 0.0)
            _ = await self.seekAsync(on: stage, to: CMTime(seconds: max(0, initialTarget), preferredTimescale: 600))
            guard !Task.isCancelled, self.videoSwitchToken == token,
                  self.loadGeneration == generation, self.current?.videoId == trackId else {
                cleanupStage()
                if self.videoSwitchToken == token {
                    self.cancelPendingVideoSwitch()
                }
                return
            }

            if wasPlaying {
                await self.prerollAsync(on: stage, rate: self.playbackSpeed)
                guard !Task.isCancelled, self.videoSwitchToken == token,
                      self.loadGeneration == generation, self.current?.videoId == trackId else {
                    cleanupStage()
                    if self.videoSwitchToken == token {
                        self.cancelPendingVideoSwitch()
                    }
                    return
                }
                let liveNow = self.livePlaybackPosition()
                let stageNow = stage.currentTime().seconds
                if !stageNow.isFinite || abs(stageNow - liveNow) > 0.45 {
                    _ = await self.seekAsync(on: stage, to: CMTime(seconds: max(0, liveNow + 0.08), preferredTimescale: 600))
                }
            }

            guard !Task.isCancelled, self.videoSwitchToken == token,
                  self.loadGeneration == generation, self.current?.videoId == trackId else {
                cleanupStage()
                if self.videoSwitchToken == token {
                    self.cancelPendingVideoSwitch()
                }
                return
            }

            // Atomic zero-gap handoff: silence & tear down previous engines BEFORE unmuting `stage`.
            let finalWasPlaying = self.isPlaying
            let oldPlayer = self.player
            self.removeTimeObserver()
            self.statusObserver?.invalidate()
            self.statusObserver = nil
            oldPlayer.isMuted = true
            oldPlayer.pause()
            oldPlayer.cancelPendingPrerolls()
            oldPlayer.replaceCurrentItem(with: nil)

            self.proAudio.stop()
            self.usingProAudio = false
            self.dspTimer?.invalidate()
            self.dspTimer = nil

            stage.isMuted = false
            stage.volume = self.computedGain()
            self.player = stage
            self.stagingPlayer = nil
            self.attachTimeObserver(to: stage)
            self.observeItem(pItem, trackId: trackId, generation: generation)
            self.videoMode = enabled
            self.pendingVideoMode = nil
            self.isSwitchingVideoMode = false
            self.videoSwitchTask = nil

            let dur = pItem.duration.seconds
            if dur.isFinite && dur > 0 {
                self.duration = dur
            }
            if finalWasPlaying {
                try? AVAudioSession.sharedInstance().setActive(true)
                stage.playImmediately(atRate: self.playbackSpeed)
                self.isPlaying = true
            } else {
                stage.pause()
                self.isPlaying = false
            }

            self.position = self.livePlaybackPosition()
            self.refreshDspEngineMode()
            self.updateNowPlayingInfo()

            if !enabled && self.needsProAudioDSP {
                self.promoteStreamToProAudio(stream: stream, videoId: trackId, generation: generation)
            }
        }
    }

    // MARK: - Account & Likes

    func notifyLibraryChanged() {
        libraryRevision += 1
    }

    private func bootstrapSavedAccounts() {
        var loaded = KeychainStore.loadSavedAccounts()
        var activeId = KeychainStore.loadActiveAccountId()
        if loaded.isEmpty && isSignedIn {
            let migrated = SavedGoogleAccount(
                id: UUID().uuidString,
                name: "",
                handle: "",
                avatar: "",
                cookie: cookie
            )
            loaded = [migrated]
            activeId = migrated.id
            KeychainStore.saveSavedAccounts(loaded)
            KeychainStore.saveActiveAccountId(activeId)
        } else if let activeId, let match = loaded.first(where: { $0.id == activeId }) {
            if cookie != match.cookie {
                cookie = match.cookie
            }
            if !match.name.isEmpty {
                account = AccountInfo(name: match.name, handle: match.handle, avatar: match.avatar)
            }
        } else if isSignedIn, let firstMatch = loaded.first(where: { $0.cookie == cookie }) {
            activeId = firstMatch.id
            KeychainStore.saveActiveAccountId(activeId)
            if !firstMatch.name.isEmpty {
                account = AccountInfo(name: firstMatch.name, handle: firstMatch.handle, avatar: firstMatch.avatar)
            }
        }
        savedAccounts = loaded
        activeAccountId = activeId
    }

    func applySignedInCookie(_ newCookie: String) {
        let trimmed = newCookie.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            signOut()
            return
        }
        var list = savedAccounts
        let targetId: String
        if let existingIdx = list.firstIndex(where: { $0.cookie == trimmed }) {
            targetId = list[existingIdx].id
            if !list[existingIdx].name.isEmpty {
                let acc = list[existingIdx]
                account = AccountInfo(name: acc.name, handle: acc.handle, avatar: acc.avatar)
            } else {
                account = nil
            }
        } else {
            let entry = SavedGoogleAccount(
                id: UUID().uuidString,
                name: "",
                handle: "",
                avatar: "",
                cookie: trimmed
            )
            list.append(entry)
            targetId = entry.id
            account = nil
        }
        savedAccounts = list
        activeAccountId = targetId
        KeychainStore.saveSavedAccounts(list)
        KeychainStore.saveActiveAccountId(targetId)
        cookie = trimmed
        likedIDs.removeAll()
        notifyLibraryChanged()
        Task { await refreshAccount() }
    }

    func switchAccount(id: String) {
        guard let target = savedAccounts.first(where: { $0.id == id }) else { return }
        if activeAccountId == id && cookie == target.cookie && isSignedIn {
            return
        }
        activeAccountId = target.id
        KeychainStore.saveActiveAccountId(target.id)
        cookie = target.cookie
        account = target.name.isEmpty ? nil : AccountInfo(name: target.name, handle: target.handle, avatar: target.avatar)
        likedIDs.removeAll()
        notifyLibraryChanged()
        Task { await refreshAccount() }
    }

    func removeAccount(id: String) {
        var list = savedAccounts
        list.removeAll { $0.id == id }
        savedAccounts = list
        KeychainStore.saveSavedAccounts(list)
        if activeAccountId == id {
            if let fallback = list.first {
                switchAccount(id: fallback.id)
            } else {
                signOut()
            }
        }
    }

    func signOut() {
        activeAccountId = nil
        KeychainStore.saveActiveAccountId(nil)
        cookie = ""
        account = nil
        likedIDs.removeAll()
        notifyLibraryChanged()
    }

    func refreshAccount() async {
        guard isSignedIn else {
            account = nil
            return
        }
        let c = cookie
        let l = language.hlCode
        if let info = try? await CoreBridge.account(cookie: c, lang: l) {
            guard c == cookie else { return }
            account = info
            var list = savedAccounts
            if let activeId = activeAccountId, let idx = list.firstIndex(where: { $0.id == activeId }) {
                list[idx].name = info.name
                list[idx].handle = info.handle
                list[idx].avatar = info.avatar
                // Deduplicate any stale saved entry with the same handle
                let normalizedHandle = info.handle.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
                if !normalizedHandle.isEmpty {
                    list.removeAll {
                        $0.id != activeId &&
                        $0.handle.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() == normalizedHandle
                    }
                }
                savedAccounts = list
                KeychainStore.saveSavedAccounts(list)
            }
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
        if nextLike { likedIDs.insert(id) } else { likedIDs.remove(id) }
        let c = cookie
        let l = language.hlCode
        Task {
            do {
                _ = try await CoreBridge.setLike(videoId: id, like: nextLike, cookie: c, lang: l)
            } catch {
                if nextLike { likedIDs.remove(id) } else { likedIDs.insert(id) }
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

    private func handleTick(sec: Double) {
        position = sec
        updateNowPlayingElapsed()
        if sponsorBlockEnabled, isPlaying {
            for seg in sponsorSegments where !skippedSegments.contains(seg.id) {
                if seg.fits(duration: duration), sec >= seg.start, sec < seg.end - 0.5 {
                    skippedSegments.insert(seg.id)
                    seek(to: seg.end)
                    showSponsorToast()
                    break
                }
            }
        }
        if isPlaying, !scrobbledCurrentTrack, !listenBrainzToken.isEmpty, duration >= 30,
           sec >= min(duration * 0.5, 240.0), let item = current {
            scrobbledCurrentTrack = true
            submitListenBrainz(type: "single", item: item, startedAt: trackStartedTimestamp)
        }
        if let deadline = sleepDeadline, Date() >= deadline {
            sleepDeadline = nil
            pause()
        }
        if isPlaying && Date().timeIntervalSince(lastSavedSessionAt) > 10 {
            saveSession()
        }
    }

    private func showSponsorToast() {
        sponsorToast = l10n.skippedSegmentToast
        Task {
            try? await Task.sleep(nanoseconds: 2_500_000_000)
            if sponsorToast == l10n.skippedSegmentToast {
                sponsorToast = nil
            }
        }
    }

    private func removeTimeObserver() {
        if let old = timeObserver, let owner = timeObserverOwner {
            owner.removeTimeObserver(old)
        }
        timeObserver = nil
        timeObserverOwner = nil
    }

    private func attachTimeObserver(to targetPlayer: AVPlayer) {
        removeTimeObserver()
        let interval = CMTime(seconds: 0.2, preferredTimescale: 600)
        timeObserverOwner = targetPlayer
        timeObserver = targetPlayer.addPeriodicTimeObserver(forInterval: interval, queue: .main) { [weak self] time in
            guard let self, !self.usingProAudio else { return }
            let sec = time.seconds
            if sec.isFinite && sec >= 0 {
                self.handleTick(sec: sec)
            }
        }
    }

    private func installObservers() {
        attachTimeObserver(to: player)
        endObserver = NotificationCenter.default.addObserver(
            forName: .AVPlayerItemDidPlayToEndTime,
            object: nil,
            queue: .main
        ) { [weak self] note in
            let endedItem = note.object as? AVPlayerItem
            Task { @MainActor in
                guard let self, !self.usingProAudio, endedItem === self.player.currentItem else { return }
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
            let failedItem = note.object as? AVPlayerItem
            let err = note.userInfo?[AVPlayerItemFailedToPlayToEndTimeErrorKey] as? Error
            Task { @MainActor in
                guard let self, !self.usingProAudio, failedItem === self.player.currentItem else { return }
                self.isPlaying = false
                self.isLoading = false
                self.errorMessage = err?.localizedDescription ?? "Playback failed."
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
                    self.player.pause()
                    self.proAudio.pause()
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
        let rawPlayable = items.filter(\.playable)
        let filtered = hideExplicit ? rawPlayable.filter { !$0.explicit } : rawPlayable
        let playable = (!filtered.isEmpty || rawPlayable.count <= 1) ? (filtered.isEmpty ? rawPlayable : filtered) : filtered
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
            loadGeneration &+= 1
            loadTask?.cancel()
            loadTask = nil
            radioTask?.cancel()
            radioTask = nil
            dspCacheTask?.cancel()
            dspCacheTask = nil
            currentIndex = nil
            shuffleOrder.removeAll()
            shufflePos = 0
            hasLoadedCurrentItem = false
            stopAllPlaybackEngines()
            isPlaying = false
            isLoading = false
            position = 0
            duration = 0
            ambientPalette = .default
            updateNowPlayingInfo()
            saveSession()
            return
        }
        if let old = oldCurrent {
            let shifted = old - offsets.filter { $0 < old }.count
            currentIndex = min(shifted, queue.count - 1)
            if shuffle { rebuildShuffleDeck(pinFirst: currentIndex) }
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
        proAudio.pause()
        player.pause()
        stagingPlayer?.pause()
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
        if usingProAudio {
            player.pause()
            player.replaceCurrentItem(with: nil)
            proAudio.play()
            isPlaying = true
        } else if player.currentItem != nil {
            proAudio.stop()
            player.play()
            player.rate = playbackSpeed
            isPlaying = true
        } else {
            return
        }
        updateNowPlayingInfo()
    }

    func seek(to seconds: Double) {
        let clamped = max(0, min(seconds, max(duration, seconds)))
        if usingProAudio {
            proAudio.seek(to: clamped, autoPlay: isPlaying)
        } else {
            player.seek(to: CMTime(seconds: clamped, preferredTimescale: 600))
        }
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

        if automatic && !autoplayEnabled {
            pause()
            return
        }
        if let seed = current?.videoId {
            let activeCookie = cookie
            let activeLang = language.hlCode
            let generation = loadGeneration
            radioTask?.cancel()
            radioTask = Task {
                if let more = try? await CoreBridge.radio(videoId: seed, cookie: activeCookie, lang: activeLang),
                   !Task.isCancelled,
                   self.loadGeneration == generation,
                   self.current?.videoId == seed,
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

    var peekPreviousItem: MusicItem? {
        if let prevIdx = playHistory.last, queue.indices.contains(prevIdx) {
            return queue[prevIdx]
        }
        guard let idx = currentIndex, !queue.isEmpty else { return nil }
        if idx > 0 { return queue[idx - 1] }
        return (repeatMode == .all && queue.count > 1) ? queue.last : nil
    }

    var peekNextItem: MusicItem? {
        guard let idx = peekNextIndex(), queue.indices.contains(idx) else { return nil }
        return queue[idx]
    }

    func previous(forceTrack: Bool = false) {
        if !forceTrack && position > 3.0 {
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
        if let idx = currentIndex, idx > 0 {
            currentIndex = idx - 1
            pendingResumeSeek = nil
            loadCurrent()
            return
        }
        if repeatMode == .all && queue.count > 1 {
            currentIndex = queue.count - 1
            pendingResumeSeek = nil
            loadCurrent()
            return
        }
        seek(to: 0)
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

    // MARK: - Stream Resolution & Prefetch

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

    private func observeItem(_ playerItem: AVPlayerItem, trackId: String, generation: UInt64) {
        statusObserver?.invalidate()
        statusObserver = playerItem.observe(\.status, options: [.new]) { [weak self] item, _ in
            Task { @MainActor in
                guard let self,
                      self.loadGeneration == generation,
                      item === self.player.currentItem,
                      self.current?.videoId == trackId,
                      !self.usingProAudio else { return }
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
                        let fallbackItem = self.makePlayerItem(url: fallbackURL, userAgent: ua)
                        self.observeItem(fallbackItem, trackId: trackId, generation: generation)
                        self.player.replaceCurrentItem(with: fallbackItem)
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
        loadGeneration &+= 1
        let generation = loadGeneration
        loadTask?.cancel()
        loadTask = nil
        radioTask?.cancel()
        radioTask = nil
        dspCacheTask?.cancel()
        dspCacheTask = nil
        stopAllPlaybackEngines()
        errorMessage = nil
        isPlaying = false
        if !preservingRetryFlag {
            details = nil
            lyricsExtras = nil
            relatedShelves = []
            sponsorSegments = []
            skippedSegments = []
            currentVideoHlsUrl = nil
            videoMode = false
            activePlayRetriedFresh = false
            scrobbledCurrentTrack = false
            trackStartedTimestamp = Int(Date().timeIntervalSince1970)
            if !listenBrainzToken.isEmpty {
                submitListenBrainz(type: "playing_now", item: item, startedAt: trackStartedTimestamp)
            }
        }
        activePlayFallbackURL = nil
        position = 0
        duration = 0
        currentLoudnessDb = nil
        isLoading = true
        hasLoadedCurrentItem = true
        updateNowPlayingInfo()
        saveSession()

        let activeCookie = cookie
        let activeLang = language.hlCode
        let activeQuality = quality

        loadTask = Task {
            if !preservingRetryFlag {
                Task {
                    if let fetched = try? await CoreBridge.trackDetails(item: item, cookie: activeCookie, lang: activeLang),
                       self.loadGeneration == generation,
                       current?.videoId == item.videoId {
                        self.details = fetched
                        if let liked = fetched.liked {
                            if liked { self.likedIDs.insert(item.videoId) } else { self.likedIDs.remove(item.videoId) }
                        }
                        self.fetchLyricsTranslationIfNeeded()
                    }
                }
                Task {
                    let segs = await CoreBridge.sponsorBlock(videoId: item.videoId)
                    if self.loadGeneration == generation, current?.videoId == item.videoId {
                        self.sponsorSegments = segs
                    }
                }
            }

            if let localURL = localAudioURL(for: item.videoId), FileManager.default.fileExists(atPath: localURL.path) {
                guard !Task.isCancelled, loadGeneration == generation, current?.videoId == item.videoId else { return }
                if needsProAudioDSP {
                    do {
                        let start = pendingResumeSeek ?? 0
                        pendingResumeSeek = nil
                        player.pause()
                        player.replaceCurrentItem(with: nil)
                        let dur = try proAudio.load(
                            fileURL: localURL,
                            startAt: start,
                            autoPlay: true,
                            rate: playbackSpeed,
                            pitchSemitones: pitchSemitones,
                            eq: eqConfig,
                            space: spaceConfig,
                            volume: computedGain()
                        )
                        usingProAudio = true
                        refreshDspEngineMode()
                        duration = dur > 0 ? dur : (downloads.first(where: { $0.item.videoId == item.videoId })?.durationSecs ?? 0)
                        position = start
                        isLoading = false
                        isPlaying = true
                        startDspTimerIfNeeded()
                        updateNowPlayingInfo()
                        prefetchNext()
                        return
                    } catch {
                        proAudio.stop()
                        usingProAudio = false
                        refreshDspEngineMode()
                    }
                }
                proAudio.stop()
                usingProAudio = false
                refreshDspEngineMode()
                let playerItem = AVPlayerItem(url: localURL)
                observeItem(playerItem, trackId: item.videoId, generation: generation)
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
                guard !Task.isCancelled, loadGeneration == generation, current?.videoId == item.videoId else { return }
                currentVideoHlsUrl = stream.videoHlsUrl
                currentLoudnessDb = stream.loudnessDb
                applyLoudnessVolume()

                if needsProAudioDSP, let cached = streamCacheURL(for: item.videoId),
                   FileManager.default.fileExists(atPath: cached.path) {
                    let start = pendingResumeSeek ?? 0
                    pendingResumeSeek = nil
                    player.pause()
                    player.replaceCurrentItem(with: nil)
                    if let dur = try? proAudio.load(
                        fileURL: cached,
                        startAt: start,
                        autoPlay: true,
                        rate: playbackSpeed,
                        pitchSemitones: pitchSemitones,
                        eq: eqConfig,
                        space: spaceConfig,
                        volume: computedGain()
                    ) {
                        usingProAudio = true
                        refreshDspEngineMode()
                        duration = dur > 0 ? dur : stream.durationSecs
                        position = start
                        isLoading = false
                        isPlaying = true
                        startDspTimerIfNeeded()
                        updateNowPlayingInfo()
                        prefetchNext()
                        return
                    }
                    proAudio.stop()
                    usingProAudio = false
                    refreshDspEngineMode()
                }

                // Direct live-streaming ProAudio path when DSP (EQ, Acoustic Space, Echo, Pitch) is ON:
                // decodes HLS AAC segments straight into AVAudioEngine with zero full-file download wait.
                if needsProAudioDSP, let hls = stream.hlsUrl, !hls.isEmpty {
                    let start = pendingResumeSeek ?? 0
                    if let prepared = try? await ProAudioController.prepareStream(
                        hlsURL: hls,
                        userAgent: stream.userAgent,
                        startAt: start
                    ) {
                        guard !Task.isCancelled, loadGeneration == generation, current?.videoId == item.videoId else {
                            CoreBridge.closeAudioStream(handle: prepared.handle)
                            return
                        }
                        pendingResumeSeek = nil
                        player.pause()
                        player.cancelPendingPrerolls()
                        player.replaceCurrentItem(with: nil)
                        if let dur = try? proAudio.attachPreparedStream(
                            prepared,
                            autoPlay: true,
                            rate: playbackSpeed,
                            pitchSemitones: pitchSemitones,
                            eq: eqConfig,
                            space: spaceConfig,
                            volume: computedGain()
                        ) {
                            usingProAudio = true
                            refreshDspEngineMode()
                            duration = dur > 0 ? dur : stream.durationSecs
                            position = prepared.actualStartSecs
                            isLoading = false
                            isPlaying = true
                            startDspTimerIfNeeded()
                            updateNowPlayingInfo()
                            prefetchNext()
                            return
                        }
                        proAudio.stop()
                        usingProAudio = false
                        refreshDspEngineMode()
                    }
                }

                let wantVideo = preferVideoMode && stream.videoHlsUrl != nil && !needsProAudioDSP
                videoMode = wantVideo
                let playURLString = wantVideo ? (stream.videoHlsUrl ?? stream.hlsUrl ?? stream.url) : (stream.hlsUrl ?? stream.url)
                if !wantVideo, stream.hlsUrl != nil && stream.url != playURLString {
                    activePlayFallbackURL = stream.url
                }
                guard let url = URL(string: playURLString) else {
                    isLoading = false
                    isPlaying = false
                    errorMessage = "Invalid audio stream URL."
                    return
                }
                proAudio.stop()
                usingProAudio = false
                refreshDspEngineMode()
                let playerItem = makePlayerItem(url: url, userAgent: stream.userAgent)
                observeItem(playerItem, trackId: item.videoId, generation: generation)
                player.replaceCurrentItem(with: playerItem)
                duration = stream.durationSecs
                resume()
                updateNowPlayingInfo()
                prefetchNext()

                if needsProAudioDSP {
                    promoteStreamToProAudio(stream: stream, videoId: item.videoId, generation: generation)
                }
            } catch {
                guard !Task.isCancelled, loadGeneration == generation else { return }
                isLoading = false
                isPlaying = false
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

    // MARK: - Fast Parallel Offline Downloads & Keep Downloaded

    func isDownloaded(_ videoId: String) -> Bool {
        downloadedIDs.contains(videoId)
    }

    func isKeptCollection(_ browseId: String) -> Bool {
        keptCollections.contains(where: { $0.browseId == browseId })
    }

    func toggleKeepCollection(browseId: String, title: String, currentItems: [MusicItem]) {
        if let idx = keptCollections.firstIndex(where: { $0.browseId == browseId }) {
            keptCollections.remove(at: idx)
            saveKeptCollections()
        } else {
            keptCollections.append(KeptCollection(browseId: browseId, title: title))
            saveKeptCollections()
            downloadAll(currentItems, folderId: browseId, folderName: title)
        }
    }

    func syncKeptCollections() async {
        let kept = keptCollections
        guard !kept.isEmpty else { return }
        let c = cookie
        let l = language.hlCode
        for col in kept {
            if let page = try? await CoreBridge.browse(browseId: col.browseId, cookie: c, lang: l) {
                downloadAll(page.items, folderId: col.browseId, folderName: page.title.isEmpty ? col.title : page.title)
            }
        }
    }

    func downloadAll(_ items: [MusicItem], folderId: String? = nil, folderName: String? = nil) {
        var seen = Set<String>()
        let targets = items.filter {
            $0.playable
                && seen.insert($0.videoId).inserted
                && !isDownloaded($0.videoId)
                && !downloadingIDs.contains($0.videoId)
                && !downloadProgress.contains(videoId: $0.videoId)
        }
        guard !targets.isEmpty else { return }
        // Single O(N) batch enqueue so downloading large playlists never floods @MainActor.
        downloadProgress.enqueueBatch(targets, folderId: folderId, folderName: folderName)
        Task {
            // Bounded 3-way concurrent downloads for responsive UI/audio on iPhone.
            var index = 0
            let limit = 3
            await withTaskGroup(of: Void.self) { group in
                while index < min(limit, targets.count) {
                    let item = targets[index]
                    index += 1
                    group.addTask { @MainActor [weak self] in
                        guard let self, self.downloadProgress.contains(videoId: item.videoId) else { return }
                        let task = Task { @MainActor in
                            await self.downloadSingle(item, folderId: folderId, folderName: folderName, surfaceGlobalError: false)
                        }
                        self.downloadTasks[item.videoId] = task
                        await task.value
                    }
                }
                while await group.next() != nil {
                    if index < targets.count {
                        let nextItem = targets[index]
                        index += 1
                        group.addTask { @MainActor [weak self] in
                            guard let self, self.downloadProgress.contains(videoId: nextItem.videoId) else { return }
                            let task = Task { @MainActor in
                                await self.downloadSingle(nextItem, folderId: folderId, folderName: folderName, surfaceGlobalError: false)
                            }
                            self.downloadTasks[nextItem.videoId] = task
                            await task.value
                        }
                    }
                }
            }
        }
    }

    func toggleDownload(for item: MusicItem, folderId: String? = nil, folderName: String? = nil) {
        if isDownloaded(item.videoId) {
            removeDownload(videoId: item.videoId)
            return
        }
        downloadProgress.enqueue(item, totalBytes: nil, folderId: folderId, folderName: folderName)
        downloadTasks[item.videoId]?.cancel()
        downloadTasks[item.videoId] = Task {
            await downloadSingle(item, folderId: folderId, folderName: folderName, surfaceGlobalError: true)
        }
    }

    func cancelDownload(videoId: String) {
        downloadTasks[videoId]?.cancel()
        downloadTasks.removeValue(forKey: videoId)
        downloadingIDs.remove(videoId)
        downloadProgress.remove(videoId: videoId)
    }

    func retryDownload(item: MusicItem, folderId: String? = nil, folderName: String? = nil) {
        downloadProgress.enqueue(item, totalBytes: nil, folderId: folderId, folderName: folderName)
        downloadTasks[item.videoId]?.cancel()
        downloadTasks[item.videoId] = Task {
            await downloadSingle(item, folderId: folderId, folderName: folderName, surfaceGlobalError: true)
        }
    }

    private func moveFileOffMainThread(from tempURL: URL, to dest: URL, dir: URL, fallbackSize: UInt64) async throws -> UInt64 {
        let queue = ioQueue
        return try await withCheckedThrowingContinuation { continuation in
            queue.async {
                do {
                    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
                    if FileManager.default.fileExists(atPath: dest.path) {
                        try? FileManager.default.removeItem(at: dest)
                    }
                    try FileManager.default.moveItem(at: tempURL, to: dest)
                    let attrs = try? FileManager.default.attributesOfItem(atPath: dest.path)
                    let size = (attrs?[.size] as? NSNumber)?.uint64Value ?? fallbackSize
                    continuation.resume(returning: size)
                } catch {
                    try? FileManager.default.removeItem(at: tempURL)
                    continuation.resume(throwing: error)
                }
            }
        }
    }

    private func downloadSingle(
        _ item: MusicItem,
        folderId: String? = nil,
        folderName: String? = nil,
        surfaceGlobalError: Bool = true
    ) async {
        guard !downloadingIDs.contains(item.videoId), !isDownloaded(item.videoId) else { return }
        downloadingIDs.insert(item.videoId)
        defer {
            downloadingIDs.remove(item.videoId)
            downloadTasks.removeValue(forKey: item.videoId)
        }
        let activeQuality = quality
        let activeCookie = cookie
        let activeLang = language.hlCode
        let dir = downloadsDir
        guard let dest = localAudioURL(for: item.videoId) else { return }

        do {
            var triedClients: [String] = []
            var fallbackHls: (url: String, userAgent: String, durationSecs: Double)? = nil
            var lastProgressiveError: Error? = nil
            var savedBytes: UInt64? = nil
            var savedDuration: Double = 0

            // Stage 1: Progressive multi-client waterfall (ANDROID_VR first, reporting HTTP 403 /
            // 1 MiB cutoffs back into Rust's shared circuit breaker and rotating clients automatically).
            for _ in 0..<3 {
                try Task.checkCancellation()
                let stream: ResolvedStream
                do {
                    stream = try await CoreBridge.resolveDownloadStream(
                        videoId: item.videoId,
                        quality: activeQuality,
                        cookie: activeCookie,
                        excludeClients: triedClients
                    )
                } catch {
                    lastProgressiveError = error
                    break
                }
                try Task.checkCancellation()

                if let hls = stream.hlsUrl, !hls.isEmpty {
                    fallbackHls = (hls, stream.userAgent, stream.durationSecs)
                }
                if stream.url.contains(".m3u8") {
                    if fallbackHls == nil {
                        fallbackHls = (stream.url, stream.userAgent, stream.durationSecs)
                    }
                    break
                }
                guard let url = URL(string: stream.url) else {
                    if let cid = stream.clientId { triedClients.append(cid) }
                    continue
                }

                downloadProgress.setTotalBytes(videoId: item.videoId, totalBytes: stream.contentLength)
                var req = URLRequest(url: url)
                req.setValue(stream.userAgent, forHTTPHeaderField: "User-Agent")

                let progressStore = downloadProgress
                let videoId = item.videoId
                let delegate = DownloadProgressDelegate(
                    expectedContentLength: stream.contentLength,
                    minReportInterval: 0.25
                ) { written, expected in
                    Task { @MainActor in
                        progressStore.updateProgress(
                            videoId: videoId,
                            bytesReceived: written,
                            totalBytes: expected
                        )
                    }
                }
                let session = URLSession(configuration: .default, delegate: delegate, delegateQueue: nil)
                defer { session.finishTasksAndInvalidate() }

                do {
                    let tempURL = try await delegate.awaitFile(task: session.downloadTask(with: req))
                    try Task.checkCancellation()
                    let byteCount = try await moveFileOffMainThread(
                        from: tempURL,
                        to: dest,
                        dir: dir,
                        fallbackSize: stream.contentLength ?? 0
                    )
                    savedBytes = byteCount
                    savedDuration = stream.durationSecs
                    break
                } catch is CancellationError {
                    throw CancellationError()
                } catch let httpErr as DownloadHTTPStatusError where httpErr.statusCode == 403 || httpErr.statusCode == 410 {
                    lastProgressiveError = httpErr
                    if let cid = stream.clientId, !cid.isEmpty {
                        triedClients.append(cid)
                        _ = await CoreBridge.reportStreamFailure(clientId: cid, kind: "http_403")
                    }
                    continue
                } catch let truncErr as DownloadTruncatedError {
                    lastProgressiveError = truncErr
                    if let cid = stream.clientId, !cid.isEmpty {
                        triedClients.append(cid)
                        _ = await CoreBridge.reportStreamFailure(clientId: cid, kind: "cutoff_1_mib")
                    }
                    continue
                } catch {
                    lastProgressiveError = error
                    if let cid = stream.clientId, !cid.isEmpty {
                        triedClients.append(cid)
                    }
                    continue
                }
            }

            // Stage 2: Bulletproof HLS-to-M4A fallback when progressive URLs return HTTP 403
            // or get cut off at 1 MiB (same Apple HLS audio stream that plays cleanly in AVPlayer).
            if savedBytes == nil {
                try Task.checkCancellation()
                if fallbackHls == nil,
                   let playbackStream = try? await CoreBridge.resolveStream(
                       videoId: item.videoId,
                       quality: activeQuality,
                       cookie: activeCookie
                   ),
                   let hls = playbackStream.hlsUrl, !hls.isEmpty {
                    fallbackHls = (hls, playbackStream.userAgent, playbackStream.durationSecs)
                }
                if let hls = fallbackHls {
                    try Task.checkCancellation()
                    let hlsResult = try await CoreBridge.downloadHlsToM4a(
                        hlsURL: hls.url,
                        userAgent: hls.userAgent,
                        destPath: dest.path
                    )
                    try Task.checkCancellation()
                    savedBytes = hlsResult.bytesWritten
                    savedDuration = hlsResult.durationSecs > 0 ? hlsResult.durationSecs : hls.durationSecs
                } else {
                    throw lastProgressiveError ?? NSError(
                        domain: "CobhamDownload",
                        code: 403,
                        userInfo: [NSLocalizedDescriptionKey: "No downloadable audio stream available"]
                    )
                }
            }

            guard let byteCount = savedBytes else { return }
            let activeEntry = downloadProgress.entry(for: item.videoId)
            let entry = DownloadedItem(
                item: item,
                durationSecs: savedDuration,
                sizeBytes: byteCount,
                folderId: folderId ?? activeEntry?.folderId,
                folderName: folderName ?? activeEntry?.folderName
            )
            downloads.removeAll(where: { $0.item.videoId == item.videoId })
            downloads.insert(entry, at: 0)
            downloadedIDs.insert(item.videoId)
            saveDownloadsIndex()
            downloadProgress.remove(videoId: item.videoId)

            // Cache offline lyrics quietly off the cooperative pool without blocking next download.
            Task(priority: .utility) {
                _ = try? await CoreBridge.trackDetails(item: item, cookie: activeCookie, lang: activeLang)
            }
        } catch is CancellationError {
            downloadProgress.remove(videoId: item.videoId)
            if !downloadedIDs.contains(item.videoId) {
                let orphan = dest
                ioQueue.async {
                    try? FileManager.default.removeItem(at: orphan)
                }
            }
        } catch {
            downloadProgress.setError(videoId: item.videoId, message: error.localizedDescription)
            if surfaceGlobalError {
                errorMessage = error.localizedDescription
            }
        }
    }

    func removeDownload(videoId: String) {
        let targetURL = localAudioURL(for: videoId)
        downloads.removeAll(where: { $0.item.videoId == videoId })
        downloadedIDs.remove(videoId)
        saveDownloadsIndex()
        if let url = targetURL {
            ioQueue.async {
                try? FileManager.default.removeItem(at: url)
            }
        }
    }

    func removeFolderDownloads(folderName: String) {
        let targetURLs = downloads
            .filter { $0.folderName == folderName }
            .compactMap { localAudioURL(for: $0.item.videoId) }
        downloads.removeAll(where: { $0.folderName == folderName })
        downloadedIDs = Set(downloads.map(\.item.videoId))
        saveDownloadsIndex()
        ioQueue.async {
            for url in targetURLs {
                try? FileManager.default.removeItem(at: url)
            }
        }
    }

    func streamCacheSizeBytes() -> UInt64 {
        guard let urls = try? FileManager.default.contentsOfDirectory(
            at: streamCacheDir,
            includingPropertiesForKeys: [.fileSizeKey],
            options: .skipsHiddenFiles
        ) else { return 0 }
        return urls.reduce(0) { sum, url in
            let sz = (try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0
            return sum + UInt64(max(0, sz))
        }
    }

    func clearStreamCache() {
        let dir = streamCacheDir
        ioQueue.async {
            try? FileManager.default.removeItem(at: dir)
        }
    }

    func clearAllDownloads() {
        let targetURLs = downloads.compactMap { localAudioURL(for: $0.item.videoId) }
        downloads.removeAll()
        downloadedIDs.removeAll()
        saveDownloadsIndex()
        ioQueue.async {
            for url in targetURLs {
                try? FileManager.default.removeItem(at: url)
            }
        }
    }

    func validateListenBrainz(token: String) async throws -> String {
        let trimmed = token.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, let url = URL(string: "https://api.listenbrainz.org/1/validate-token") else {
            throw NSError(domain: "ListenBrainz", code: 400, userInfo: [NSLocalizedDescriptionKey: "Invalid token"])
        }
        var req = URLRequest(url: url, timeoutInterval: 10)
        req.setValue("Token \(trimmed)", forHTTPHeaderField: "Authorization")
        let (data, resp) = try await URLSession.shared.data(for: req)
        if let http = resp as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
            throw NSError(domain: "ListenBrainz", code: http.statusCode, userInfo: [NSLocalizedDescriptionKey: "HTTP \(http.statusCode)"])
        }
        struct ValidateResp: Decodable {
            let valid: Bool?
            let user_name: String?
        }
        let parsed = try JSONDecoder().decode(ValidateResp.self, from: data)
        guard parsed.valid == true, let user = parsed.user_name, !user.isEmpty else {
            throw NSError(domain: "ListenBrainz", code: 401, userInfo: [NSLocalizedDescriptionKey: "Token rejected by ListenBrainz"])
        }
        listenBrainzToken = trimmed
        listenBrainzUser = user
        return user
    }

    func disconnectListenBrainz() {
        listenBrainzToken = ""
        listenBrainzUser = ""
    }

    private func submitListenBrainz(type: String, item: MusicItem, startedAt: Int) {
        let token = listenBrainzToken.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !token.isEmpty, let url = URL(string: "https://api.listenbrainz.org/1/submit-listens") else { return }
        var metadata: [String: Any] = [
            "artist_name": item.artists.isEmpty ? "Unknown Artist" : item.artists,
            "track_name": item.title,
        ]
        if !item.album.isEmpty {
            metadata["release_name"] = item.album
        }
        var entry: [String: Any] = ["track_metadata": metadata]
        if type == "single" {
            entry["listened_at"] = startedAt
        }
        let body: [String: Any] = ["listen_type": type, "payload": [entry]]
        guard let jsonData = try? JSONSerialization.data(withJSONObject: body) else { return }
        var req = URLRequest(url: url, timeoutInterval: 10)
        req.httpMethod = "POST"
        req.setValue("Token \(token)", forHTTPHeaderField: "Authorization")
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        req.httpBody = jsonData
        Task.detached(priority: .utility) {
            _ = try? await URLSession.shared.data(for: req)
        }
    }

    private func isValidId(_ videoId: String) -> Bool {
        let allowed = CharacterSet.alphanumerics.union(CharacterSet(charactersIn: "-_"))
        return (6...32).contains(videoId.count) && videoId.unicodeScalars.allSatisfy({ allowed.contains($0) })
    }

    private func localAudioURL(for videoId: String) -> URL? {
        guard isValidId(videoId) else { return nil }
        return downloadsDir.appendingPathComponent("\(videoId).m4a")
    }

    private func reloadDownloads() {
        guard let data = try? Data(contentsOf: downloadsIndexURL),
              let saved = try? JSONDecoder().decode([DownloadedItem].self, from: data) else {
            downloads = []
            downloadedIDs = []
            return
        }
        let existing = saved.filter { entry in
            guard let url = localAudioURL(for: entry.item.videoId) else { return false }
            return FileManager.default.fileExists(atPath: url.path)
        }
        downloads = existing
        downloadedIDs = Set(existing.map(\.item.videoId))
    }

    private func saveDownloadsIndex() {
        let snapshot = downloads
        let dir = downloadsDir
        let indexURL = downloadsIndexURL
        ioQueue.async {
            try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            if let data = try? JSONEncoder().encode(snapshot) {
                try? data.write(to: indexURL, options: .atomic)
            }
        }
    }

    private func reloadKeptCollections() {
        guard let data = try? Data(contentsOf: keptCollectionsURL),
              let saved = try? JSONDecoder().decode([KeptCollection].self, from: data) else {
            keptCollections = []
            return
        }
        keptCollections = saved
    }

    private func saveKeptCollections() {
        let snapshot = keptCollections
        let dir = downloadsDir
        let url = keptCollectionsURL
        ioQueue.async {
            try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            if let data = try? JSONEncoder().encode(snapshot) {
                try? data.write(to: url, options: .atomic)
            }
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
                        if self.dynamicCoverAccent {
                            self.syncAppTheme()
                        }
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
