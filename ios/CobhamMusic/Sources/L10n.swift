import Foundation

/// App language preference persisted locally on iOS.
enum AppLanguage: String, CaseIterable, Identifiable {
    case auto, en, vi
    var id: String { rawValue }

    var resolvedIsVietnamese: Bool {
        switch self {
        case .vi: return true
        case .en: return false
        case .auto:
            return Locale.preferredLanguages.first?.lowercased().hasPrefix("vi") == true
        }
    }

    var hlCode: String {
        resolvedIsVietnamese ? "vi" : "en"
    }
}

/// Single source of truth for bilingual EN / VI user-facing mobile copy.
struct L10n {
    let vi: Bool

    init(language: AppLanguage) {
        self.vi = language.resolvedIsVietnamese
    }

    var appTitle: String { "Cobham Music" }
    var tabHome: String { vi ? "Trang chủ" : "Home" }
    var tabExplore: String { vi ? "Khám phá" : "Explore" }
    var tabSearch: String { vi ? "Tìm kiếm" : "Search" }
    var tabDownloads: String { vi ? "Đã tải" : "Downloads" }
    var tabSettings: String { vi ? "Cài đặt" : "Settings" }

    var playAll: String { vi ? "Phát tất cả" : "Play all" }
    var playNext: String { vi ? "Phát tiếp theo" : "Play next" }
    var addToQueue: String { vi ? "Thêm vào hàng đợi" : "Add to queue" }
    var downloadOffline: String { vi ? "Tải nghe ngoại tuyến" : "Download offline" }
    var removeDownload: String { vi ? "Xóa bản tải xuống" : "Delete offline file" }
    var offlineBadge: String { vi ? "Ngoại tuyến" : "Offline" }
    var retry: String { vi ? "Thử lại" : "Retry" }

    var searchPrompt: String { vi ? "Bài hát, nghệ sĩ, album…" : "Songs, artists, albums…" }
    var searchEmpty: String {
        vi ? "Nhập tên bài hát, nghệ sĩ hoặc album để bắt đầu nghe." : "Search songs, artists, or albums to start listening."
    }
    var noResults: String { vi ? "Không tìm thấy kết quả phù hợp." : "No matching results." }

    var filterSongs: String { vi ? "Bài hát" : "Songs" }
    var filterVideos: String { vi ? "Video" : "Videos" }
    var filterAlbums: String { vi ? "Album" : "Albums" }
    var filterArtists: String { vi ? "Nghệ sĩ" : "Artists" }
    var filterPlaylists: String { vi ? "Playlist" : "Playlists" }

    var downloadsTitle: String { vi ? "Nhạc đã tải xuống" : "Downloads" }
    var downloadsEmptyTitle: String { vi ? "Chưa có nhạc ngoại tuyến" : "No offline tracks yet" }
    var downloadsEmptyBody: String {
        vi
            ? "Bấm biểu tượng tải xuống trên màn hình Đang phát để lưu bài hát nghe không cần mạng."
            : "Tap the download button in Now Playing to save tracks for offline playback."
    }

    var playingFrom: String { vi ? "Đang phát từ" : "Playing from" }
    var tabCover: String { vi ? "Đang phát" : "Playing" }
    var tabLyrics: String { vi ? "Lời bài hát" : "Lyrics" }
    var tabUpNext: String { vi ? "Tiếp theo" : "Up next" }
    var syncedBadge: String { vi ? "Đồng bộ" : "Synced" }
    var noLyrics: String { vi ? "Chưa có lời bài hát cho bài này." : "No lyrics available for this track." }
    var queueEmpty: String { vi ? "Hàng đợi trống." : "Queue is empty." }
    var loading: String { vi ? "Đang tải…" : "Loading…" }

    var settingsAudioSection: String { vi ? "Âm thanh" : "Audio" }
    var settingsQuality: String { vi ? "Chất lượng phát & tải" : "Streaming & download quality" }
    var settingsQualityHint: String {
        vi
            ? "Áp dụng cho luồng phát và bản tải mới. Nhạc đã tải luôn phát trực tiếp từ máy."
            : "Applies to new streams and downloads. Offline tracks always play straight from disk."
    }
    var settingsLanguageSection: String { vi ? "Ngôn ngữ" : "Language" }
    var langAuto: String { vi ? "Theo hệ thống" : "System default" }
    var langEn: String { "English" }
    var langVi: String { "Tiếng Việt" }

    var settingsAccountSection: String { vi ? "Tài khoản YouTube Music (tùy chọn)" : "YouTube Music Account (optional)" }
    var settingsCookiePlaceholder: String { "SAPISID=…; __Secure-3PAPISID=…" }
    var settingsCookieHint: String {
        vi
            ? "Tùy chọn: dán Cookie phiên YouTube Music để lấy gợi ý cá nhân hóa. Chỉ lưu cục bộ trên iPhone."
            : "Optional: paste your YouTube Music session Cookie for personalized mixes. Stored only on your iPhone."
    }
    var clearCookie: String { vi ? "Xóa Cookie" : "Clear Cookie" }

    var settingsPrivacySection: String { vi ? "Quyền riêng tư & Pháp lý" : "Privacy & Policy" }
    var settingsUpdatesSection: String { vi ? "Cập nhật không dây (SideStore)" : "Wireless Updates (SideStore)" }
    var checkForUpdates: String { vi ? "Kiểm tra bản mới" : "Check for updates" }
    var checkingUpdates: String { vi ? "Đang kiểm tra…" : "Checking…" }
    var upToDate: String { vi ? "Bạn đang dùng bản mới nhất" : "You're up to date" }
    var updateAvailableTitle: String { vi ? "Có bản cập nhật mới" : "Update available" }
    var updateViaSideStore: String { vi ? "Cập nhật qua SideStore" : "Update via SideStore" }
    var addSourceToSideStore: String { vi ? "Thêm nguồn Cobham Music vào SideStore" : "Add Cobham Music source to SideStore" }
    var downloadIpaDirectly: String { vi ? "Tải trực tiếp file .ipa" : "Download .ipa directly" }
    var updatesHint: String {
        vi
            ? "Mỗi lần GitHub Actions build xong bản mới, SideStore sẽ tự nhận để bạn bấm Update qua Wi-Fi mà không cần cắm cáp USB."
            : "Whenever GitHub Actions finishes a new build, SideStore automatically picks it up so you can update over Wi-Fi without USB."
    }
    var privacySummary: String {
        vi
            ? "Không theo dõi, không quảng cáo, không thu thập dữ liệu. Toàn bộ cài đặt và nhạc tải ngoại tuyến chỉ nằm trong bộ nhớ ứng dụng trên iPhone của bạn."
            : "Zero telemetry, zero tracking, zero analytics. All preferences and offline downloads remain strictly inside your iPhone's app sandbox."
    }

    func filterLabel(_ filter: SearchFilterOption) -> String {
        switch filter {
        case .songs: return filterSongs
        case .videos: return filterVideos
        case .albums: return filterAlbums
        case .artists: return filterArtists
        case .playlists: return filterPlaylists
        }
    }

    func qualityLabel(_ q: AudioQualityOption) -> String {
        switch q {
        case .high: return vi ? "Cao (AAC tốt nhất)" : "High (best AAC)"
        case .medium: return vi ? "Trung bình (128 kbps)" : "Medium (128 kbps)"
        case .low: return vi ? "Tiết kiệm (~48 kbps)" : "Data saver (~48 kbps)"
        }
    }

    func downloadsSummary(count: Int, formattedSize: String) -> String {
        if vi {
            return "\(count) bài hát • \(formattedSize) trên máy"
        }
        return "\(count) \(count == 1 ? "track" : "tracks") • \(formattedSize) on device"
    }

    func trackCount(_ count: Int) -> String {
        if vi { return "\(count) mục" }
        return "\(count) \(count == 1 ? "item" : "items")"
    }
}
