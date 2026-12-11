import CobhamFFI
import Foundation

enum CoreBridgeError: LocalizedError {
    case nullResponse
    case rust(String)

    var errorDescription: String? {
        switch self {
        case .nullResponse: return "Rust core returned an empty response."
        case .rust(let message): return message
        }
    }
}

/// Async Swift bridge calling the statically linked `cobham-ios-ffi` Rust core.
enum CoreBridge {
    private static func decode<T: Decodable>(_ rawPtr: UnsafeMutablePointer<CChar>?) throws -> T {
        guard let rawPtr else { throw CoreBridgeError.nullResponse }
        defer { cobham_free_string(rawPtr) }
        let json = String(cString: rawPtr)
        let env = try JSONDecoder().decode(FFIEnvelope<T>.self, from: Data(json.utf8))
        if let value = env.ok {
            return value
        }
        throw CoreBridgeError.rust(env.error ?? "Unknown core error")
    }

    static func home(cookie: String = "", lang: String = "en", moodParams: String = "") async throws -> MusicFeed {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_home(cookie, lang, moodParams))
        }.value
    }

    static func explore(cookie: String = "", lang: String = "en") async throws -> MusicFeed {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_explore(cookie, lang))
        }.value
    }

    static func search(query: String, filter: String = "songs", cookie: String = "", lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_search(cookie, lang, query, filter))
        }.value
    }

    static func browse(browseId: String, cookie: String = "", lang: String = "en") async throws -> BrowsePage {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_browse(cookie, lang, browseId))
        }.value
    }

    static func radio(videoId: String, cookie: String = "", lang: String = "en") async throws -> [MusicItem] {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_radio(cookie, lang, videoId))
        }.value
    }

    static func trackDetails(item: MusicItem, cookie: String = "", lang: String = "en") async throws -> TrackDetails {
        try await Task.detached(priority: .utility) {
            try decode(
                cobham_track_details(
                    cookie,
                    lang,
                    item.videoId,
                    item.title,
                    item.artists,
                    item.artistId,
                    item.duration
                )
            )
        }.value
    }

    static func resolveStream(videoId: String, quality: AudioQualityOption) async throws -> ResolvedStream {
        try await Task.detached(priority: .userInitiated) {
            try decode(cobham_resolve_stream(videoId, quality.rawValue))
        }.value
    }
}
