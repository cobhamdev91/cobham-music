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

    var playable: Bool { !videoId.isEmpty }

    enum CodingKeys: String, CodingKey {
        case kind, title, artists, album, duration, subtitle, thumbnail
        case artistId = "artist_id"
        case videoId = "video_id"
        case browseId = "browse_id"
    }
}

struct MoodChip: Codable, Identifiable {
    var id: String { title + params }
    let title: String
    let params: String
    let selected: Bool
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
    let items: [MusicItem]
}

struct ArtistInfo: Codable {
    let name: String
    let banner: String
    let monthlyAudience: String
    let subscribers: String
    let description: String

    enum CodingKeys: String, CodingKey {
        case name, banner, subscribers, description
        case monthlyAudience = "monthly_audience"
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
    let mimeType: String
    let bitrate: UInt64
    let durationSecs: Double
    let contentLength: UInt64?
    let userAgent: String
    let loudnessDb: Double?

    enum CodingKeys: String, CodingKey {
        case url, bitrate
        case hlsUrl = "hls_url"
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
