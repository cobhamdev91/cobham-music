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
    var tabLibrary: String { vi ? "Thư viện" : "Library" }
    var tabDownloads: String { vi ? "Đã tải" : "Downloads" }
    var tabSettings: String { vi ? "Cài đặt" : "Settings" }

    var playAll: String { vi ? "Phát tất cả" : "Play all" }
    var downloadAll: String { vi ? "Tải tất cả" : "Download all" }
    var playNext: String { vi ? "Phát tiếp theo" : "Play next" }
    var addToQueue: String { vi ? "Thêm vào hàng đợi" : "Add to queue" }
    var downloadOffline: String { vi ? "Tải nghe ngoại tuyến" : "Download offline" }
    var removeDownload: String { vi ? "Xóa bản tải xuống" : "Delete offline file" }
    var offlineBadge: String { vi ? "Ngoại tuyến" : "Offline" }
    var retry: String { vi ? "Thử lại" : "Retry" }
    var cancel: String { vi ? "Hủy" : "Cancel" }

    var searchPrompt: String { vi ? "Bài hát, nghệ sĩ, album…" : "Songs, artists, albums…" }
    var searchEmpty: String {
        vi ? "Nhập tên bài hát, nghệ sĩ hoặc album để bắt đầu nghe." : "Search songs, artists, or albums to start listening."
    }
    var recentSearches: String { vi ? "Tìm kiếm gần đây" : "Recent searches" }
    var clearHistory: String { vi ? "Xóa" : "Clear" }
    var noResults: String { vi ? "Không tìm thấy kết quả phù hợp." : "No matching results." }

    var filterSongs: String { vi ? "Bài hát" : "Songs" }
    var filterVideos: String { vi ? "Video" : "Videos" }
    var filterAlbums: String { vi ? "Album" : "Albums" }
    var filterArtists: String { vi ? "Nghệ sĩ" : "Artists" }
    var filterPlaylists: String { vi ? "Playlist" : "Playlists" }

    var librarySignedOutTitle: String { vi ? "Thư viện YouTube Music" : "Your YouTube Music Library" }
    var librarySignedOutBody: String {
        vi
            ? "Đăng nhập bằng Google ngay trong ứng dụng để đồng bộ Bài đã thích, Playlist, Album và Lịch sử nghe."
            : "Sign in with Google in-app to access Liked Songs, Playlists, Saved Albums, and Listening History."
    }
    var signInWithGoogle: String { vi ? "Đăng nhập bằng Google" : "Sign in with Google" }
    var signInGoogleTitle: String { vi ? "Đăng nhập YouTube Music" : "Sign in to YouTube Music" }
    var signInWebHint: String {
        vi
            ? "Đăng nhập tài khoản Google của bạn. Cookie được lưu an toàn trong iOS Keychain."
            : "Sign in to your Google account. Session cookies are stored securely in the iOS Keychain."
    }
    var signInDoneBtn: String { vi ? "Hoàn tất" : "Done" }
    var signInNotReadyYet: String {
        vi
            ? "Chưa thấy phiên đăng nhập YouTube Music. Hãy đăng nhập xong rồi bấm Hoàn tất."
            : "No YouTube Music session detected yet. Complete sign-in then tap Done."
    }
    var likedSongsTitle: String { vi ? "Bài hát đã thích" : "Liked Songs" }
    var likedSongsSubtitle: String { vi ? "Đồng bộ với tài khoản YouTube Music" : "Synced with YouTube Music" }
    var libraryHistory: String { vi ? "Lịch sử" : "History" }
    var libraryLoadFailed: String { vi ? "Không tải được thư viện. Kiểm tra kết nối hoặc đăng nhập lại." : "Could not load library. Check connection or sign in again." }
    var signOut: String { vi ? "Đăng xuất" : "Sign out" }
    var signedInAs: String { vi ? "Đang đăng nhập" : "Signed in" }
    var likeRequiresSignIn: String { vi ? "Hãy đăng nhập trong Thư viện hoặc Cài đặt để thích bài hát." : "Sign in from Library or Settings to like songs." }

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
    var tabArtist: String { vi ? "Nghệ sĩ" : "Artist" }
    var translateLyrics: String { vi ? "Dịch lời" : "Translate" }
    var romanizeLyrics: String { vi ? "Phiên âm" : "Romanize" }
    var downloadingTitle: String { vi ? "Đang tải xuống" : "Downloading" }
    var artistTopSongs: String { vi ? "Bài hát nổi bật" : "Top songs" }
    var aboutArtist: String { vi ? "Giới thiệu nghệ sĩ" : "About the artist" }
    var relatedTitle: String { vi ? "Liên quan" : "Related" }
    var shuffleLabel: String { vi ? "Trộn bài" : "Shuffle" }
    var radioLabel: String { "Radio" }
    var showAllLabel: String { vi ? "Xem tất cả" : "Show all" }
    var subscribersLabel: String { vi ? "người đăng ký" : "subscribers" }
    var syncedBadge: String { vi ? "Đồng bộ" : "Synced" }
    var noLyrics: String { vi ? "Chưa có lời bài hát cho bài này." : "No lyrics available for this track." }
    var queueEmpty: String { vi ? "Hàng đợi trống." : "Queue is empty." }
    var loading: String { vi ? "Đang tải…" : "Loading…" }
    var sleepTimerTitle: String { vi ? "Hẹn giờ tắt nhạc" : "Sleep Timer" }
    var sleepOff: String { vi ? "Tắt" : "Off" }
    var sleepEndOfTrack: String { vi ? "Hết bài hiện tại" : "End of track" }
    var playbackSpeedTitle: String { vi ? "Tốc độ phát" : "Playback speed" }
    var normalizeVolumeLabel: String { vi ? "Chuẩn hóa âm lượng" : "Volume normalization" }
    var normalizeVolumeHint: String {
        vi
            ? "Tự động cân bằng âm lượng giữa bài hát nhỏ và to theo chuẩn YouTube."
            : "Automatically balances loudness across quiet and loud tracks."
    }
    var lyricsOffsetLabel: String { vi ? "Độ trễ lời" : "Sync offset" }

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

    var settingsAccountSection: String { vi ? "Tài khoản YouTube Music" : "YouTube Music Account" }
    var settingsCookiePlaceholder: String { "SAPISID=…; __Secure-3PAPISID=…" }
    var settingsCookieHint: String {
        vi
            ? "Lưu an toàn trong iOS Keychain (không sao lưu đám mây). Bạn có thể đăng nhập trực tiếp bằng Google hoặc dán Cookie thủ công."
            : "Stored securely in the iOS Keychain (device-only). Sign in with Google directly or paste a Cookie manually."
    }
    var manualCookieLabel: String { vi ? "Hoặc dán Cookie thủ công" : "Or paste Cookie manually" }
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
            ? "Không theo dõi, không quảng cáo, không thu thập dữ liệu. Phiên đăng nhập nằm trong iOS Keychain và nhạc ngoại tuyến chỉ nằm trên iPhone của bạn."
            : "Zero telemetry, zero tracking, zero analytics. Session credentials stay in the iOS Keychain and offline downloads remain strictly on your iPhone."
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

    func sleepMinutesLabel(_ mins: Int) -> String {
        vi ? "\(mins) phút" : "\(mins) min"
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
