import Foundation

struct FFIEnvelope<T: Decodable>: Decodable {
    let ok: T?
    let error: String?
}

struct AccountInfo: Codable, Equatable {
    let name: String
    let handle: String
    let avatar: String
}

/// Persisted Google / YouTube Music session entry stored in the iOS Keychain for instant switching.
struct SavedGoogleAccount: Codable, Identifiable, Equatable {
    let id: String
    var name: String
    var handle: String
    var avatar: String
    var cookie: String
}

struct MusicItem: Codable, Identifiable, Hashable {
    var id: String { videoId.isEmpty ? "\(browseId)-\(title)" : videoId }

    let kind: String
    let title: String
    let artists: String
    let artistId: String
    let album: String
    let duration: String
    let subtitle: String
    let thumbnail: String
    let videoId: String
    let browseId: String
    let setVideoId: String
    let explicit: Bool

    var playable: Bool { !videoId.isEmpty }

    init(
        kind: String,
        title: String,
        artists: String,
        artistId: String,
        album: String,
        duration: String,
        subtitle: String,
        thumbnail: String,
        videoId: String,
        browseId: String,
        setVideoId: String = "",
        explicit: Bool = false
    ) {
        self.kind = kind
        self.title = title
        self.artists = artists
        self.artistId = artistId
        self.album = album
        self.duration = duration
        self.subtitle = subtitle
        self.thumbnail = thumbnail
        self.videoId = videoId
        self.browseId = browseId
        self.setVideoId = setVideoId
        self.explicit = explicit
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        kind = try c.decodeIfPresent(String.self, forKey: .kind) ?? "Song"
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? ""
        artists = try c.decodeIfPresent(String.self, forKey: .artists) ?? ""
        artistId = try c.decodeIfPresent(String.self, forKey: .artistId) ?? ""
        album = try c.decodeIfPresent(String.self, forKey: .album) ?? ""
        duration = try c.decodeIfPresent(String.self, forKey: .duration) ?? ""
        subtitle = try c.decodeIfPresent(String.self, forKey: .subtitle) ?? ""
        thumbnail = try c.decodeIfPresent(String.self, forKey: .thumbnail) ?? ""
        videoId = try c.decodeIfPresent(String.self, forKey: .videoId) ?? ""
        browseId = try c.decodeIfPresent(String.self, forKey: .browseId) ?? ""
        setVideoId = try c.decodeIfPresent(String.self, forKey: .setVideoId) ?? ""
        explicit = try c.decodeIfPresent(Bool.self, forKey: .explicit) ?? false
    }

    enum CodingKeys: String, CodingKey {
        case kind, title, artists, album, duration, subtitle, thumbnail, explicit
        case artistId = "artist_id"
        case videoId = "video_id"
        case browseId = "browse_id"
        case setVideoId = "set_video_id"
    }
}

struct MoodChip: Codable, Identifiable {
    var id: String { title + params }
    let title: String
    let params: String
    let selected: Bool
}

struct MoodTile: Codable, Identifiable, Hashable {
    var id: String { title + params }
    let title: String
    let params: String
    let color: UInt32
}

struct MoodGroup: Codable, Identifiable {
    var id: String { title }
    let title: String
    let moods: [MoodTile]
}

struct MusicShelf: Codable, Identifiable {
    var id: String { title }
    let title: String
    let style: String
    let items: [MusicItem]
}

struct MusicFeed: Codable {
    let chips: [MoodChip]
    let shelves: [MusicShelf]
}

struct BrowsePage: Codable {
    let title: String
    let saveId: String
    let items: [MusicItem]

    enum CodingKeys: String, CodingKey {
        case title, items
        case saveId = "save_id"
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? ""
        saveId = try c.decodeIfPresent(String.self, forKey: .saveId) ?? ""
        items = try c.decodeIfPresent([MusicItem].self, forKey: .items) ?? []
    }
}

struct ArtistInfo: Codable {
    let artistId: String
    let name: String
    let banner: String
    let monthlyAudience: String
    let subscribers: String
    let description: String

    enum CodingKeys: String, CodingKey {
        case name, banner, subscribers, description
        case artistId = "artist_id"
        case monthlyAudience = "monthly_audience"
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        artistId = try c.decodeIfPresent(String.self, forKey: .artistId) ?? ""
        name = try c.decode(String.self, forKey: .name)
        banner = try c.decode(String.self, forKey: .banner)
        monthlyAudience = try c.decode(String.self, forKey: .monthlyAudience)
        subscribers = try c.decode(String.self, forKey: .subscribers)
        description = try c.decode(String.self, forKey: .description)
    }
}

struct ArtistPage: Codable {
    let artistId: String
    let name: String
    let banner: String
    let monthlyAudience: String
    let subscribers: String
    let description: String
    let subscribed: Bool
    let topSongs: [MusicItem]
    let topSongsBrowseId: String
    let shelves: [MusicShelf]

    enum CodingKeys: String, CodingKey {
        case name, banner, subscribers, description, subscribed, shelves
        case artistId = "artist_id"
        case monthlyAudience = "monthly_audience"
        case topSongs = "top_songs"
        case topSongsBrowseId = "top_songs_browse_id"
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        artistId = try c.decodeIfPresent(String.self, forKey: .artistId) ?? ""
        name = try c.decodeIfPresent(String.self, forKey: .name) ?? ""
        banner = try c.decodeIfPresent(String.self, forKey: .banner) ?? ""
        monthlyAudience = try c.decodeIfPresent(String.self, forKey: .monthlyAudience) ?? ""
        subscribers = try c.decodeIfPresent(String.self, forKey: .subscribers) ?? ""
        description = try c.decodeIfPresent(String.self, forKey: .description) ?? ""
        subscribed = try c.decodeIfPresent(Bool.self, forKey: .subscribed) ?? false
        topSongs = try c.decodeIfPresent([MusicItem].self, forKey: .topSongs) ?? []
        topSongsBrowseId = try c.decodeIfPresent(String.self, forKey: .topSongsBrowseId) ?? ""
        shelves = try c.decodeIfPresent([MusicShelf].self, forKey: .shelves) ?? []
    }
}

struct LyricsExtras: Codable {
    let roman: [String?]
    let trans: [String?]
}

struct SponsorSegment: Codable, Identifiable, Equatable {
    var id: String { "\(start)-\(end)-\(category)" }
    let start: Double
    let end: Double
    let category: String
    let videoDuration: Double

    enum CodingKeys: String, CodingKey {
        case start, end, category
        case videoDuration = "video_duration"
    }

    func fits(duration: Double) -> Bool {
        videoDuration <= 0 || duration <= 0 || abs(videoDuration - duration) < 3.0
    }
}

struct EqPresetInfo: Codable, Identifiable, Equatable {
    let id: String
    let category: String
    let gains: [Float]

    init(id: String, category: String = "genre", gains: [Float]) {
        self.id = id
        self.category = category
        self.gains = gains
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        category = try c.decodeIfPresent(String.self, forKey: .category) ?? "genre"
        gains = try c.decode([Float].self, forKey: .gains)
    }
}

struct SpacePresetInfo: Codable, Identifiable, Equatable {
    let id: String
    let applePreset: String
    let defaultReverbMix: Float
    let defaultEchoMix: Float
    let echoDelaySecs: Float
    let echoFeedback: Float

    enum CodingKeys: String, CodingKey {
        case id
        case applePreset = "apple_preset"
        case defaultReverbMix = "default_reverb_mix"
        case defaultEchoMix = "default_echo_mix"
        case echoDelaySecs = "echo_delay_secs"
        case echoFeedback = "echo_feedback"
    }
}

struct EqPresetsPayload: Codable {
    let bandFreqs: [Float]
    let bandLabels: [String]
    let minDb: Float
    let maxDb: Float
    let presets: [EqPresetInfo]
    let spaces: [SpacePresetInfo]

    enum CodingKeys: String, CodingKey {
        case presets, spaces
        case bandFreqs = "band_freqs"
        case bandLabels = "band_labels"
        case minDb = "min_db"
        case maxDb = "max_db"
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        bandFreqs = try c.decode([Float].self, forKey: .bandFreqs)
        bandLabels = try c.decode([String].self, forKey: .bandLabels)
        minDb = try c.decode(Float.self, forKey: .minDb)
        maxDb = try c.decode(Float.self, forKey: .maxDb)
        presets = try c.decode([EqPresetInfo].self, forKey: .presets)
        spaces = try c.decodeIfPresent([SpacePresetInfo].self, forKey: .spaces) ?? AcousticSpaceConfig.fallbackSpaces
    }
}

struct EqConfig: Codable, Equatable {
    var enabled: Bool = false
    var presetId: String = "flat"
    var bands: [Float] = Array(repeating: 0, count: 10)
    var preventClipping: Bool = true

    init(
        enabled: Bool = false,
        presetId: String = "flat",
        bands: [Float] = Array(repeating: 0, count: 10),
        preventClipping: Bool = true
    ) {
        self.enabled = enabled
        self.presetId = presetId
        self.bands = Self.normalizedBands(bands)
        self.preventClipping = preventClipping
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        enabled = try c.decodeIfPresent(Bool.self, forKey: .enabled) ?? false
        presetId = try c.decodeIfPresent(String.self, forKey: .presetId) ?? "flat"
        let raw = try c.decodeIfPresent([Float].self, forKey: .bands) ?? []
        bands = Self.normalizedBands(raw)
        preventClipping = try c.decodeIfPresent(Bool.self, forKey: .preventClipping) ?? true
    }

    static func normalizedBands(_ raw: [Float]) -> [Float] {
        if raw.count == 10 { return raw }
        if raw.count == 6 {
            return [
                raw[0],
                raw[0],
                (raw[0] + raw[1]) * 0.5,
                raw[1],
                (raw[1] + raw[2]) * 0.5,
                raw[2],
                (raw[2] + raw[3]) * 0.5,
                raw[3],
                raw[4],
                raw[5],
            ]
        }
        var out = Array(repeating: Float(0), count: 10)
        for i in 0..<min(raw.count, 10) {
            out[i] = raw[i]
        }
        return out
    }

    static let fallbackFreqs: [Float] = [31.25, 62.5, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
    static let fallbackLabels: [String] = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"]
    static let fallbackPresets: [EqPresetInfo] = [
        EqPresetInfo(id: "flat", category: "genre", gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        EqPresetInfo(id: "bass_boost", category: "genre", gains: [6.5, 5.5, 4.0, 2.0, 0.5, 0.0, 0.0, 0.5, 1.0, 1.5]),
        EqPresetInfo(id: "deep_bass", category: "genre", gains: [9.0, 7.5, 4.5, 1.5, -1.0, -0.5, 0.5, 1.5, 2.5, 3.0]),
        EqPresetInfo(id: "treble_boost", category: "genre", gains: [0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 2.0, 4.0, 5.5, 6.5]),
        EqPresetInfo(id: "vocal", category: "genre", gains: [-2.5, -2.0, -1.0, 0.5, 2.5, 4.0, 4.0, 2.5, 0.5, -1.0]),
        EqPresetInfo(id: "pop", category: "genre", gains: [-1.0, 1.5, 2.5, 3.0, 1.5, 0.0, -0.5, 0.5, 1.5, 1.5]),
        EqPresetInfo(id: "rock", category: "genre", gains: [4.5, 3.5, 2.0, 0.0, -1.5, -1.0, 1.5, 3.0, 4.0, 4.5]),
        EqPresetInfo(id: "electronic", category: "genre", gains: [6.0, 4.5, 1.5, 0.0, -2.0, 0.0, 1.5, 3.0, 4.5, 5.5]),
        EqPresetInfo(id: "acoustic", category: "genre", gains: [3.0, 3.0, 2.0, 1.0, 1.0, 1.5, 2.5, 3.0, 2.5, 2.0]),
        EqPresetInfo(id: "classical", category: "genre", gains: [3.0, 2.0, 1.0, 0.0, 0.0, 0.0, -1.0, 1.5, 2.5, 3.5]),
        EqPresetInfo(id: "jazz", category: "genre", gains: [3.0, 2.0, 1.5, 2.0, -1.0, -1.0, 0.5, 1.5, 3.0, 3.5]),
        EqPresetInfo(id: "hip_hop", category: "genre", gains: [6.5, 5.5, 3.0, 1.0, -1.5, -1.0, 1.0, 1.5, 2.5, 3.5]),
        EqPresetInfo(id: "rnb", category: "genre", gains: [5.0, 6.0, 3.5, 0.5, -1.5, 0.0, 1.5, 2.0, 3.0, 3.5]),
        EqPresetInfo(id: "late_night", category: "genre", gains: [5.0, 4.0, 2.0, 0.0, 0.0, 0.0, -0.5, 0.5, 2.5, 3.5]),
        EqPresetInfo(id: "studio_reference", category: "studio", gains: [1.0, 0.5, 0.0, -0.5, 0.0, 0.5, 1.0, 1.5, 1.0, 0.5]),
        EqPresetInfo(id: "karaoke_vocal", category: "studio", gains: [-2.0, -1.5, -0.5, 1.5, 3.5, 4.5, 4.0, 3.0, 1.5, 0.0]),
        EqPresetInfo(id: "airpods_pro", category: "headphone", gains: [2.5, 1.5, -1.0, -1.5, 0.5, 1.0, 2.0, 1.5, 2.5, 3.5]),
        EqPresetInfo(id: "harman_target", category: "headphone", gains: [4.0, 3.0, 1.0, -1.0, 0.0, 0.5, 2.0, 3.0, 2.0, 1.0]),
    ]
}

struct AcousticSpaceConfig: Codable, Equatable {
    var spaceId: String = "off"
    var reverbMix: Float = 0
    var echoMix: Float = 0
    var echoDelaySecs: Float = 0.12
    var echoFeedback: Float = 18

    var isActive: Bool {
        (spaceId != "off" && reverbMix > 0.5) || echoMix > 0.5
    }

    static let fallbackSpaces: [SpacePresetInfo] = [
        SpacePresetInfo(id: "off", applePreset: "none", defaultReverbMix: 0, defaultEchoMix: 0, echoDelaySecs: 0.12, echoFeedback: 18),
        SpacePresetInfo(id: "studio", applePreset: "smallRoom", defaultReverbMix: 22, defaultEchoMix: 0, echoDelaySecs: 0.08, echoFeedback: 12),
        SpacePresetInfo(id: "room", applePreset: "mediumRoom", defaultReverbMix: 30, defaultEchoMix: 0, echoDelaySecs: 0.09, echoFeedback: 14),
        SpacePresetInfo(id: "lounge", applePreset: "mediumChamber", defaultReverbMix: 38, defaultEchoMix: 0, echoDelaySecs: 0.11, echoFeedback: 16),
        SpacePresetInfo(id: "plate", applePreset: "plate", defaultReverbMix: 34, defaultEchoMix: 0, echoDelaySecs: 0.10, echoFeedback: 15),
        SpacePresetInfo(id: "hall", applePreset: "mediumHall", defaultReverbMix: 46, defaultEchoMix: 0, echoDelaySecs: 0.13, echoFeedback: 18),
        SpacePresetInfo(id: "grand_hall", applePreset: "largeHall2", defaultReverbMix: 58, defaultEchoMix: 8, echoDelaySecs: 0.15, echoFeedback: 20),
        SpacePresetInfo(id: "cathedral", applePreset: "cathedral", defaultReverbMix: 66, defaultEchoMix: 10, echoDelaySecs: 0.18, echoFeedback: 24),
        SpacePresetInfo(id: "arena", applePreset: "largeRoom2", defaultReverbMix: 54, defaultEchoMix: 20, echoDelaySecs: 0.11, echoFeedback: 22),
        SpacePresetInfo(id: "karaoke", applePreset: "mediumHall2", defaultReverbMix: 44, defaultEchoMix: 26, echoDelaySecs: 0.145, echoFeedback: 28),
    ]
}

struct OpenAudioStreamInfo: Codable {
    let handle: UInt64
    let sampleRate: UInt32
    let channels: UInt16
    let durationSecs: Double
    let actualStartSecs: Double

    enum CodingKeys: String, CodingKey {
        case handle, channels
        case sampleRate = "sample_rate"
        case durationSecs = "duration_secs"
        case actualStartSecs = "actual_start_secs"
    }
}

enum DspEngineMode: Equatable {
    case inactive
    case streaming
    case offline
    case videoBypass
}

struct ActiveDownload: Identifiable {
    var id: String { item.videoId }
    let item: MusicItem
    var bytesReceived: UInt64
    var totalBytes: UInt64?
    var folderId: String?
    var folderName: String?
    var error: String?

    var fraction: Double? {
        guard let total = totalBytes, total > 0 else { return nil }
        return min(max(Double(bytesReceived) / Double(total), 0.02), 1.0)
    }
}

struct SyncedLine: Codable, Identifiable {
    var id: Double { timeSecs }
    let timeSecs: Double
    let text: String

    enum CodingKeys: String, CodingKey {
        case text
        case timeSecs = "time_secs"
    }
}

struct LyricsData: Codable {
    let lines: [SyncedLine]
    let plain: String
    let source: String

    var isSynced: Bool { !lines.isEmpty }

    func activeIndex(at seconds: Double, offsetMs: Int = 0) -> Int? {
        guard !lines.isEmpty else { return nil }
        let lead = seconds + 0.18 + Double(offsetMs) / 1000.0
        guard lead >= 0 else { return nil }
        var active: Int?
        for (idx, line) in lines.enumerated() where line.timeSecs <= lead {
            active = idx
        }
        return active
    }
}

struct TrackDetails: Codable {
    let artist: ArtistInfo?
    let lyrics: LyricsData?
    let liked: Bool?
}

struct ResolvedStream: Codable {
    let url: String
    let hlsUrl: String?
    let videoHlsUrl: String?
    let mimeType: String
    let bitrate: UInt64
    let durationSecs: Double
    let contentLength: UInt64?
    let userAgent: String
    let loudnessDb: Double?
    let clientId: String?

    enum CodingKeys: String, CodingKey {
        case url, bitrate
        case hlsUrl = "hls_url"
        case videoHlsUrl = "video_hls_url"
        case mimeType = "mime_type"
        case durationSecs = "duration_secs"
        case contentLength = "content_length"
        case userAgent = "user_agent"
        case loudnessDb = "loudness_db"
        case clientId = "client_id"
    }
}

struct HlsDownloadResult: Codable {
    let bytesWritten: UInt64
    let durationSecs: Double

    enum CodingKeys: String, CodingKey {
        case bytesWritten = "bytes_written"
        case durationSecs = "duration_secs"
    }
}

struct DownloadedItem: Codable, Identifiable {
    var id: String { item.videoId }
    let item: MusicItem
    let durationSecs: Double
    let sizeBytes: UInt64
    let folderId: String?
    let folderName: String?

    init(
        item: MusicItem,
        durationSecs: Double,
        sizeBytes: UInt64,
        folderId: String? = nil,
        folderName: String? = nil
    ) {
        self.item = item
        self.durationSecs = durationSecs
        self.sizeBytes = sizeBytes
        self.folderId = folderId
        self.folderName = folderName
    }
}

struct KeptCollection: Codable, Identifiable, Equatable {
    var id: String { browseId }
    let browseId: String
    let title: String
}

struct SavedPlaybackSession: Codable {
    let items: [MusicItem]
    let currentIndex: Int?
    let positionSecs: Double
    let contextTitle: String
}

enum SleepTimerOption: Equatable {
    case off
    case minutes(Int)
    case endOfTrack
}

enum AudioQualityOption: String, CaseIterable, Identifiable {
    case high, medium, low
    var id: String { rawValue }
}

enum SearchFilterOption: String, CaseIterable, Identifiable {
    case songs, videos, albums, artists, playlists
    var id: String { rawValue }
}

enum RepeatOption: String, CaseIterable {
    case off, all, one

    var next: RepeatOption {
        switch self {
        case .off: return .all
        case .all: return .one
        case .one: return .off
        }
    }

    var systemImage: String {
        switch self {
        case .off, .all: return "repeat"
        case .one: return "repeat.1"
        }
    }
}

enum LyricsFontScale: String, CaseIterable, Identifiable, Codable {
    case compact, standard, large
    var id: String { rawValue }

    var activeFontSize: CGFloat {
        switch self {
        case .compact: return 17
        case .standard: return 20
        case .large: return 24
        }
    }

    var inactiveFontSize: CGFloat {
        switch self {
        case .compact: return 14
        case .standard: return 16
        case .large: return 19
        }
    }
}

enum ContentCountry: String, CaseIterable, Identifiable {
    case auto = ""
    case vn = "VN"
    case us = "US"
    case jp = "JP"
    case kr = "KR"
    case tw = "TW"
    case cn = "CN"
    case gb = "GB"
    case sg = "SG"
    case de = "DE"
    case fr = "FR"

    var id: String { rawValue }

    var displayName: String {
        switch self {
        case .auto: return "Auto"
        case .vn: return "Vietnam (VN)"
        case .us: return "United States (US)"
        case .jp: return "Japan (JP)"
        case .kr: return "South Korea (KR)"
        case .tw: return "Taiwan (TW)"
        case .cn: return "China (CN)"
        case .gb: return "United Kingdom (GB)"
        case .sg: return "Singapore (SG)"
        case .de: return "Germany (DE)"
        case .fr: return "France (FR)"
        }
    }
}

struct SpotifyProfile: Codable, Equatable {
    let id: String
    let name: String
    let email: String
    let avatar: String
}

struct SpotifyCollection: Codable, Identifiable, Equatable {
    let id: String
    let kind: String
    let title: String
    let owner: String
    let cover: String
    let trackCount: Int

    enum CodingKeys: String, CodingKey {
        case id, kind, title, owner, cover
        case trackCount = "track_count"
    }
}

struct SpotifyTrack: Codable, Equatable {
    let title: String
    let artists: String
    let album: String
    let durationMs: UInt64
    let cover: String

    enum CodingKeys: String, CodingKey {
        case title, artists, album, cover
        case durationMs = "duration_ms"
    }
}

struct SpotifyPlaylistTracks: Codable {
    let id: String
    let kind: String
    let title: String
    let cover: String
    let tracks: [SpotifyTrack]
}

struct SpotifySyncResult: Codable {
    let playlistId: String
    let playlistTitle: String
    let matchedCount: Int
    let totalCount: Int
    let items: [MusicItem]

    enum CodingKeys: String, CodingKey {
        case items
        case playlistId = "playlist_id"
        case playlistTitle = "playlist_title"
        case matchedCount = "matched_count"
        case totalCount = "total_count"
    }
}

struct PoTokenStatus: Codable, Equatable {
    let active: Bool
    let hasVisitorData: Bool
    let source: String?
    let expiresInSecs: UInt64

    enum CodingKeys: String, CodingKey {
        case active, source
        case hasVisitorData = "has_visitor_data"
        case expiresInSecs = "expires_in_secs"
    }
}

struct ClientHealthStatus: Codable, Equatable, Identifiable {
    let client: String
    let label: String
    let healthy: Bool
    let cooldownRemainingSecs: UInt64
    let consecutiveFailures: UInt32
    let successes: UInt64
    let failures: UInt64
    let lastFailure: String?

    var id: String { client }

    enum CodingKeys: String, CodingKey {
        case client, label, healthy, successes, failures
        case cooldownRemainingSecs = "cooldown_remaining_secs"
        case consecutiveFailures = "consecutive_failures"
        case lastFailure = "last_failure"
    }
}

struct StreamHealthReport: Codable, Equatable {
    let poToken: PoTokenStatus
    let clients: [ClientHealthStatus]

    enum CodingKeys: String, CodingKey {
        case clients
        case poToken = "po_token"
    }
}

// MARK: - Unified Cross-Platform Themes & Seasonal Occasions

struct LocalizedText: Codable, Equatable {
    let en: String
    let vi: String
    let zhHans: String
    let zhHant: String

    enum CodingKeys: String, CodingKey {
        case en, vi
        case zhHans = "zh_hans"
        case zhHant = "zh_hant"
    }

    func localized(for locale: ResolvedLocale) -> String {
        switch locale {
        case .en: return en
        case .vi: return vi
        case .zhHans: return zhHans
        case .zhHant: return zhHant
        }
    }
}

struct ThemePresetSpec: Codable, Identifiable, Equatable {
    let id: String
    let category: String
    let isLight: Bool
    let useDynamicCoverAccent: Bool
    let bgHex: String
    let surfaceHex: String
    let surfaceElevatedHex: String
    let accentHex: String
    let gradientStartHex: String
    let gradientEndHex: String
    let nowPlayingStyle: String
    let glassAlpha: Double
    let lyricGlow: Bool
    let cardRadius: Double
    let name: LocalizedText
    let blurb: LocalizedText

    enum CodingKeys: String, CodingKey {
        case id, category, name, blurb
        case isLight = "is_light"
        case useDynamicCoverAccent = "use_dynamic_cover_accent"
        case bgHex = "bg_hex"
        case surfaceHex = "surface_hex"
        case surfaceElevatedHex = "surface_elevated_hex"
        case accentHex = "accent_hex"
        case gradientStartHex = "gradient_start_hex"
        case gradientEndHex = "gradient_end_hex"
        case nowPlayingStyle = "now_playing_style"
        case glassAlpha = "glass_alpha"
        case lyricGlow = "lyric_glow"
        case cardRadius = "card_radius"
    }

    static let fallbackDefault = ThemePresetSpec(
        id: "cobham_music",
        category: "signature",
        isLight: false,
        useDynamicCoverAccent: false,
        bgHex: "#0E0E11",
        surfaceHex: "#1C1C21",
        surfaceElevatedHex: "#25252C",
        accentHex: "#FF4261",
        gradientStartHex: "#2E1A26",
        gradientEndHex: "#0E0E11",
        nowPlayingStyle: "carousel",
        glassAlpha: 0.20,
        lyricGlow: false,
        cardRadius: 14.0,
        name: LocalizedText(en: "Cobham Music", vi: "Cobham Music", zhHans: "Cobham Music", zhHant: "Cobham Music"),
        blurb: LocalizedText(
            en: "Signature dark obsidian with ambient album-art tint.",
            vi: "Nền đen Obsidian đặc trưng kèm ánh màu động theo bìa nhạc.",
            zhHans: "经典黑曜石深色与专辑封面氛围光。",
            zhHant: "經典黑曜石深色與專輯封面氛圍光。"
        )
    )
}

struct AccentPresetSpec: Codable, Identifiable, Equatable {
    let id: String
    let hex: String
    let isDynamic: Bool
    let name: LocalizedText

    enum CodingKeys: String, CodingKey {
        case id, hex, name
        case isDynamic = "is_dynamic"
    }
}

struct ThemeCatalogPayload: Codable, Equatable {
    let defaultPresetId: String
    let presets: [ThemePresetSpec]
    let accents: [AccentPresetSpec]

    enum CodingKeys: String, CodingKey {
        case presets, accents
        case defaultPresetId = "default_preset_id"
    }
}

struct LunarDate: Codable, Equatable {
    let day: UInt8
    let month: UInt8
    let year: Int32
    let isLeap: Bool

    enum CodingKeys: String, CodingKey {
        case day, month, year
        case isLeap = "is_leap"
    }
}

struct OccasionSpec: Codable, Identifiable, Equatable {
    let id: String
    let kind: String
    let particleKind: String
    let emoji: String
    let colorsHex: [String]
    let accentTintHex: String
    let bannerBgHex: String
    let defaultDensity: Double
    let driftSpeed: Double
    let swayAmplitude: Double
    let showGreetingBanner: Bool
    let name: LocalizedText
    let greeting: LocalizedText

    enum CodingKeys: String, CodingKey {
        case id, kind, emoji, name, greeting
        case particleKind = "particle_kind"
        case colorsHex = "colors_hex"
        case accentTintHex = "accent_tint_hex"
        case bannerBgHex = "banner_bg_hex"
        case defaultDensity = "default_density"
        case driftSpeed = "drift_speed"
        case swayAmplitude = "sway_amplitude"
        case showGreetingBanner = "show_greeting_banner"
    }
}

struct ActiveOccasionResult: Codable, Equatable {
    let occasion: OccasionSpec?
    let lunar: LunarDate
}
