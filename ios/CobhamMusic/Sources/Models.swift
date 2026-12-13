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
    let gains: [Float]
}

struct EqPresetsPayload: Codable {
    let bandFreqs: [Float]
    let bandLabels: [String]
    let minDb: Float
    let maxDb: Float
    let presets: [EqPresetInfo]

    enum CodingKeys: String, CodingKey {
        case presets
        case bandFreqs = "band_freqs"
        case bandLabels = "band_labels"
        case minDb = "min_db"
        case maxDb = "max_db"
    }
}

struct EqConfig: Codable, Equatable {
    var enabled: Bool = false
    var presetId: String = "flat"
    var bands: [Float] = [0, 0, 0, 0, 0, 0]

    static let fallbackFreqs: [Float] = [60, 230, 910, 3600, 7500, 14000]
    static let fallbackLabels: [String] = ["60", "230", "910", "3.6k", "7.5k", "14k"]
    static let fallbackPresets: [EqPresetInfo] = [
        EqPresetInfo(id: "flat", gains: [0, 0, 0, 0, 0, 0]),
        EqPresetInfo(id: "bass_boost", gains: [6.5, 4.0, 0.0, -0.5, 1.0, 1.5]),
        EqPresetInfo(id: "vocal", gains: [-2.0, -1.0, 2.5, 4.5, 2.5, 0.5]),
        EqPresetInfo(id: "electronic", gains: [5.5, 3.0, -1.0, 2.0, 4.0, 4.5]),
        EqPresetInfo(id: "rock", gains: [4.5, 2.0, -1.5, 2.5, 4.0, 3.0]),
        EqPresetInfo(id: "pop", gains: [-1.0, 2.0, 3.5, 2.5, 0.5, -1.0]),
        EqPresetInfo(id: "acoustic", gains: [2.5, 1.5, 1.0, 2.0, 3.0, 2.0]),
        EqPresetInfo(id: "late_night", gains: [3.5, 2.0, 0.5, -1.5, -3.5, -5.0]),
    ]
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

    enum CodingKeys: String, CodingKey {
        case url, bitrate
        case hlsUrl = "hls_url"
        case videoHlsUrl = "video_hls_url"
        case mimeType = "mime_type"
        case durationSecs = "duration_secs"
        case contentLength = "content_length"
        case userAgent = "user_agent"
        case loudnessDb = "loudness_db"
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
