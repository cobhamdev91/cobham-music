import Foundation

enum ResolvedLocale {
    case en, vi, zhHans, zhHant
}

/// App language preference persisted locally on iOS (4 core locales matching Desktop v0.4.1+).
enum AppLanguage: String, CaseIterable, Identifiable {
    case auto, en, vi, zhHans = "zh-CN", zhHant = "zh-TW"
    var id: String { rawValue }

    var resolvedLocale: ResolvedLocale {
        switch self {
        case .en: return .en
        case .vi: return .vi
        case .zhHans: return .zhHans
        case .zhHant: return .zhHant
        case .auto:
            let pref = Locale.preferredLanguages.first?.lowercased() ?? "en"
            if pref.hasPrefix("vi") { return .vi }
            if pref.contains("hant") || pref.contains("zh-tw") || pref.contains("zh-hk") { return .zhHant }
            if pref.hasPrefix("zh") { return .zhHans }
            return .en
        }
    }

    var hlCode: String {
        switch resolvedLocale {
        case .en: return "en"
        case .vi: return "vi"
        case .zhHans: return "zh-CN"
        case .zhHant: return "zh-TW"
        }
    }

    var displayName: String {
        switch self {
        case .auto: return "Auto"
        case .en: return "English"
        case .vi: return "Tiếng Việt"
        case .zhHans: return "简体中文"
        case .zhHant: return "繁體中文"
        }
    }
}

/// Single source of truth for EN / VI / 简体中文 / 繁體中文 mobile copy.
struct L10n {
    let locale: ResolvedLocale

    init(language: AppLanguage) {
        self.locale = language.resolvedLocale
    }

    private func t(_ en: String, vi: String, zhHans: String, zhHant: String) -> String {
        switch locale {
        case .en: return en
        case .vi: return vi
        case .zhHans: return zhHans
        case .zhHant: return zhHant
        }
    }

    var appTitle: String { "Cobham Music" }
    var tabHome: String { t("Home", vi: "Trang chủ", zhHans: "首页", zhHant: "首頁") }
    var tabExplore: String { t("Explore", vi: "Khám phá", zhHans: "探索", zhHant: "探索") }
    var tabSearch: String { t("Search", vi: "Tìm kiếm", zhHans: "搜索", zhHant: "搜尋") }
    var tabLibrary: String { t("Library", vi: "Thư viện", zhHans: "媒体库", zhHant: "媒體庫") }
    var tabDownloads: String { t("Downloads", vi: "Đã tải", zhHans: "已下载", zhHant: "已下載") }
    var tabSettings: String { t("Settings", vi: "Cài đặt", zhHans: "设置", zhHant: "設定") }

    var playAll: String { t("Play all", vi: "Phát tất cả", zhHans: "全部播放", zhHant: "全部播放") }
    var downloadAll: String { t("Download all", vi: "Tải tất cả", zhHans: "全部下载", zhHant: "全部下載") }
    var playNext: String { t("Play next", vi: "Phát tiếp theo", zhHans: "下一首播放", zhHant: "下一首播放") }
    var addToQueue: String { t("Add to queue", vi: "Thêm vào hàng đợi", zhHans: "添加到队列", zhHant: "加入佇列") }
    var downloadOffline: String { t("Download offline", vi: "Tải nghe ngoại tuyến", zhHans: "离线下载", zhHant: "離線下載") }
    var removeDownload: String { t("Delete offline file", vi: "Xóa bản tải xuống", zhHans: "删除离线文件", zhHant: "刪除離線檔案") }
    var offlineBadge: String { t("Offline", vi: "Ngoại tuyến", zhHans: "离线", zhHant: "離線") }
    var retry: String { t("Retry", vi: "Thử lại", zhHans: "重试", zhHant: "重試") }
    var cancel: String { t("Cancel", vi: "Hủy", zhHans: "取消", zhHant: "取消") }
    var saveLabel: String { t("Save", vi: "Lưu", zhHans: "保存", zhHant: "儲存") }
    var doneLabel: String { t("Done", vi: "Xong", zhHans: "完成", zhHant: "完成") }
    var deleteLabel: String { t("Delete", vi: "Xóa", zhHans: "删除", zhHant: "刪除") }
    var editLabel: String { t("Edit", vi: "Sửa", zhHans: "编辑", zhHant: "編輯") }
    var closeLabel: String { t("Close", vi: "Đóng", zhHans: "关闭", zhHant: "關閉") }

    var searchPrompt: String { t("Songs, artists, albums…", vi: "Bài hát, nghệ sĩ, album…", zhHans: "歌曲、歌手、专辑…", zhHant: "歌曲、歌手、專輯…") }
    var searchEmpty: String {
        t("Search songs, artists, or albums to start listening.", vi: "Nhập tên bài hát, nghệ sĩ hoặc album để bắt đầu nghe.", zhHans: "输入歌曲、歌手或专辑开始收听。", zhHant: "輸入歌曲、歌手或專輯開始聆聽。")
    }
    var recentSearches: String { t("Recent searches", vi: "Tìm kiếm gần đây", zhHans: "最近搜索", zhHant: "最近搜尋") }
    var clearHistory: String { t("Clear", vi: "Xóa", zhHans: "清除", zhHant: "清除") }
    var noResults: String { t("No matching results.", vi: "Không tìm thấy kết quả phù hợp.", zhHans: "未找到匹配结果。", zhHant: "找不到相符結果。") }

    var filterSongs: String { t("Songs", vi: "Bài hát", zhHans: "歌曲", zhHant: "歌曲") }
    var filterVideos: String { t("Videos", vi: "Video", zhHans: "视频", zhHant: "影片") }
    var filterAlbums: String { t("Albums", vi: "Album", zhHans: "专辑", zhHant: "專輯") }
    var filterArtists: String { t("Artists", vi: "Nghệ sĩ", zhHans: "歌手", zhHant: "歌手") }
    var filterPlaylists: String { t("Playlists", vi: "Playlist", zhHans: "歌单", zhHant: "播放清單") }
    var filterPodcasts: String { t("Podcasts", vi: "Podcast", zhHans: "播客", zhHant: "Podcast") }
    var filterUploads: String { t("Uploads", vi: "Đã tải lên", zhHans: "已上传", zhHant: "已上傳") }
    var moodsGenresTitle: String { t("Moods & genres", vi: "Tâm trạng & thể loại", zhHans: "心情与流派", zhHant: "心情與類型") }

    var librarySignedOutTitle: String { t("Your YouTube Music Library", vi: "Thư viện YouTube Music", zhHans: "YouTube Music 媒体库", zhHant: "YouTube Music 媒體庫") }
    var librarySignedOutBody: String {
        t(
            "Sign in with Google in-app to access Liked Songs, Playlists, Saved Albums, Artists, Podcasts, and History.",
            vi: "Đăng nhập bằng Google để đồng bộ Bài đã thích, Playlist, Album, Nghệ sĩ, Podcast và Lịch sử nghe.",
            zhHans: "在应用内登录 Google 即可同步喜欢的歌曲、歌单、专辑、歌手、播客和播放历史。",
            zhHant: "在應用程式內登入 Google 即可同步喜歡的歌曲、播放清單、專輯、歌手、Podcast 與歷史紀錄。"
        )
    }
    var signInWithGoogle: String { t("Sign in with Google", vi: "Đăng nhập bằng Google", zhHans: "使用 Google 登录", zhHant: "使用 Google 登入") }
    var signInGoogleTitle: String { t("Sign in to YouTube Music", vi: "Đăng nhập YouTube Music", zhHans: "登录 YouTube Music", zhHant: "登入 YouTube Music") }
    var signInWebHint: String {
        t("Sign in to your Google account. Session cookies are stored securely in the iOS Keychain.", vi: "Đăng nhập tài khoản Google của bạn. Cookie được lưu an toàn trong iOS Keychain.", zhHans: "请登录您的 Google 账号。Cookie 将安全保存在 iOS 钥匙串中。", zhHant: "請登入您的 Google 帳號。Cookie 將安全儲存在 iOS 鑰匙圈中。")
    }
    var signInDoneBtn: String { doneLabel }
    var signInNotReadyYet: String {
        t("No YouTube Music session detected yet. Complete sign-in then tap Done.", vi: "Chưa thấy phiên đăng nhập YouTube Music. Hãy đăng nhập xong rồi bấm Xong.", zhHans: "尚未检测到登录会话，完成登录后点击“完成”。", zhHant: "尚未偵測到登入工作階段，完成登入後請點選「完成」。")
    }
    var likedSongsTitle: String { t("Liked Songs", vi: "Bài hát đã thích", zhHans: "喜欢的歌曲", zhHant: "喜歡的歌曲") }
    var likedSongsSubtitle: String { t("Synced with YouTube Music", vi: "Đồng bộ với tài khoản YouTube Music", zhHans: "与 YouTube Music 同步", zhHant: "與 YouTube Music 同步") }
    var libraryHistory: String { t("History", vi: "Lịch sử", zhHans: "历史", zhHant: "歷史") }
    var libraryLoadFailed: String {
        t("Could not load library. Check connection or sign in again.", vi: "Không tải được thư viện. Kiểm tra kết nối hoặc đăng nhập lại.", zhHans: "无法加载媒体库，请检查网络或重新登录。", zhHant: "無法載入媒體庫，請檢查網路或重新登入。")
    }
    var signOut: String { t("Sign out", vi: "Đăng xuất", zhHans: "退出登录", zhHant: "登出") }
    var signedInAs: String { t("Signed in", vi: "Đang đăng nhập", zhHans: "已登录", zhHant: "已登入") }
    var likeRequiresSignIn: String { t("Sign in from Library or Settings first.", vi: "Hãy đăng nhập trong Thư viện hoặc Cài đặt trước.", zhHans: "请先在媒体库或设置中登录。", zhHant: "請先在媒體庫或設定中登入。") }

    // Playlist & Collection actions
    var newPlaylistLabel: String { t("New playlist", vi: "Tạo playlist mới", zhHans: "新建歌单", zhHant: "建立播放清單") }
    var playlistTitleLabel: String { t("Playlist title", vi: "Tên playlist", zhHans: "歌单标题", zhHant: "播放清單名稱") }
    var playlistDescLabel: String { t("Description", vi: "Mô tả", zhHans: "简介", zhHant: "簡介") }
    var editPlaylistLabel: String { t("Edit playlist", vi: "Sửa playlist", zhHans: "编辑歌单", zhHant: "編輯播放清單") }
    var deletePlaylistLabel: String { t("Delete playlist", vi: "Xóa playlist", zhHans: "删除歌单", zhHant: "刪除播放清單") }
    var deletePlaylistConfirm: String {
        t("Delete this playlist from your YouTube Music account?", vi: "Xóa playlist này khỏi tài khoản YouTube Music?", zhHans: "确认从 YouTube Music 账号中删除此歌单？", zhHant: "確定要從 YouTube Music 帳號中刪除此播放清單嗎？")
    }
    var addToPlaylistLabel: String { t("Add to playlist", vi: "Thêm vào playlist", zhHans: "添加到歌单", zhHant: "加入播放清單") }
    var removeFromPlaylistLabel: String { t("Remove from playlist", vi: "Gỡ khỏi playlist", zhHans: "从歌单移除", zhHant: "從播放清單移除") }
    var subscribeLabel: String { t("Subscribe", vi: "Đăng ký", zhHans: "订阅", zhHant: "訂閱") }
    var subscribedLabel: String { t("Subscribed", vi: "Đã đăng ký", zhHans: "已订阅", zhHant: "已訂閱") }
    var saveToLibraryLabel: String { t("Save to library", vi: "Lưu vào thư viện", zhHans: "收藏到媒体库", zhHant: "收藏至媒體庫") }
    var savedInLibraryLabel: String { t("Saved", vi: "Đã lưu", zhHans: "已收藏", zhHant: "已收藏") }
    var keepDownloadedLabel: String { t("Keep downloaded", vi: "Luôn tải mới tự động", zhHans: "自动保持离线下载", zhHant: "自動保持離線下載") }

    var downloadsTitle: String { t("Downloads", vi: "Nhạc đã tải xuống", zhHans: "已下载", zhHant: "已下載") }
    var downloadsEmptyTitle: String { t("No offline tracks yet", vi: "Chưa có nhạc ngoại tuyến", zhHans: "暂无离线歌曲", zhHant: "尚無離線歌曲") }
    var downloadsEmptyBody: String {
        t("Tap the download button in Now Playing to save tracks for offline playback.", vi: "Bấm biểu tượng tải xuống trên màn hình Đang phát để lưu bài hát nghe không cần mạng.", zhHans: "点击播放界面的下载按钮即可保存歌曲离线收听。", zhHant: "點選播放畫面的下載按鈕即可儲存歌曲離線聆聽。")
    }
    var allDownloadsFolder: String { t("All tracks", vi: "Tất cả bài hát", zhHans: "全部歌曲", zhHant: "所有歌曲") }
    var searchDownloadsPrompt: String { t("Filter offline tracks…", vi: "Tìm trong nhạc đã tải…", zhHans: "筛选已下载歌曲…", zhHant: "篩選已下載歌曲…") }

    var playingFrom: String { t("Playing from", vi: "Đang phát từ", zhHans: "正在播放", zhHant: "正在播放") }
    var tabCover: String { t("Playing", vi: "Đang phát", zhHans: "正在播放", zhHant: "正在播放") }
    var tabLyrics: String { t("Lyrics", vi: "Lời bài hát", zhHans: "歌词", zhHant: "歌詞") }
    var tabUpNext: String { t("Up next", vi: "Tiếp theo", zhHans: "接下来", zhHant: "接下來") }
    var queueTitle: String { t("Queue", vi: "Danh sách phát", zhHans: "播放队列", zhHant: "播放佇列") }
    var actionsTitle: String { t("Actions", vi: "Thao tác", zhHans: "操作", zhHant: "操作") }
    var airplayLabel: String { "AirPlay" }
    var downloadTrackLabel: String { t("Download", vi: "Tải về", zhHans: "下载", zhHant: "下載") }
    var downloadedRemoveLabel: String { t("Remove download", vi: "Đã tải về (Xóa)", zhHans: "移除下载", zhHant: "移除下載") }
    var sleepModeLabel: String { t("Sleep mode", vi: "Chế độ ngủ", zhHans: "睡眠定时", zhHant: "睡眠定時") }
    var signInRequiredShort: String { t("Sign in to add to playlists", vi: "Đăng nhập để thêm vào playlist", zhHans: "登录后可添加到歌单", zhHant: "登入後可加入播放清單") }
    var tabArtist: String { t("Artist", vi: "Nghệ sĩ", zhHans: "歌手", zhHant: "歌手") }
    var audioModeLabel: String { t("Audio", vi: "Âm thanh", zhHans: "音频", zhHant: "音訊") }
    var videoModeLabel: String { t("Video", vi: "Video", zhHans: "视频", zhHant: "影片") }
    var translateLyrics: String { t("Translate", vi: "Dịch lời", zhHans: "翻译", zhHant: "翻譯") }
    var romanizeLyrics: String { t("Romanize", vi: "Phiên âm", zhHans: "注音", zhHant: "注音") }
    var downloadingTitle: String { t("Downloading", vi: "Đang tải xuống", zhHans: "正在下载", zhHant: "正在下載") }
    var artistTopSongs: String { t("Top songs", vi: "Bài hát nổi bật", zhHans: "热门歌曲", zhHant: "熱門歌曲") }
    var aboutArtist: String { t("About the artist", vi: "Giới thiệu nghệ sĩ", zhHans: "歌手简介", zhHant: "歌手簡介") }
    var relatedTitle: String { t("Related", vi: "Liên quan", zhHans: "相关内容", zhHant: "相關內容") }
    var shuffleLabel: String { t("Shuffle", vi: "Trộn bài", zhHans: "随机播放", zhHant: "隨機播放") }
    var radioLabel: String { "Radio" }
    var showAllLabel: String { t("Show all", vi: "Xem tất cả", zhHans: "查看全部", zhHant: "查看全部") }
    var subscribersLabel: String { t("subscribers", vi: "người đăng ký", zhHans: "位订阅者", zhHant: "位訂閱者") }
    var syncedBadge: String { t("Synced", vi: "Đồng bộ", zhHans: "同步", zhHant: "同步") }
    var fullscreenLyrics: String { t("Full screen", vi: "Toàn màn hình", zhHans: "全屏", zhHant: "全螢幕") }
    var noLyrics: String { t("No lyrics available for this track.", vi: "Chưa có lời bài hát cho bài này.", zhHans: "暂无该歌曲歌词。", zhHant: "暫無此歌曲歌詞。") }
    var queueEmpty: String { t("Queue is empty.", vi: "Hàng đợi trống.", zhHans: "播放队列为空。", zhHant: "播放佇列為空。") }
    var loading: String { t("Loading…", vi: "Đang tải…", zhHans: "加载中…", zhHant: "載入中…") }
    var sleepTimerTitle: String { t("Sleep Timer", vi: "Hẹn giờ tắt nhạc", zhHans: "睡眠定时", zhHant: "睡眠定時") }
    var sleepOff: String { t("Off", vi: "Tắt", zhHans: "关闭", zhHant: "關閉") }
    var sleepEndOfTrack: String { t("End of track", vi: "Hết bài hiện tại", zhHans: "播完当前歌曲", zhHant: "播完目前歌曲") }
    var playbackSpeedTitle: String { t("Playback speed", vi: "Tốc độ phát", zhHans: "播放速度", zhHant: "播放速度") }
    var pitchTransposeLabel: String { t("Transpose (pitch)", vi: "Đổi tông (cao độ)", zhHans: "升降调（音高）", zhHant: "升降調（音高）") }
    var equalizerLabel: String { t("Sound & Equalizer", vi: "Âm thanh & Equalizer", zhHans: "音效与均衡器", zhHant: "音效與等化器") }
    var eqSectionTitle: String { t("10-Band Equalizer", vi: "Equalizer 10 băng tần", zhHans: "10 段均衡器", zhHant: "10 段等化器") }
    var acousticSpaceTitle: String { t("Acoustic Space", vi: "Không gian âm thanh", zhHans: "声场空间", zhHant: "音場空間") }
    var reverbDepthLabel: String { t("Reverb depth", vi: "Độ vang (Reverb)", zhHans: "混响深度", zhHant: "殘響深度") }
    var echoDelayLabel: String { t("Stage echo", vi: "Tiếng vọng (Echo)", zhHans: "舞台回声", zhHant: "舞台回音") }
    var preventClippingLabel: String { t("Prevent clipping (auto preamp)", vi: "Chống rè âm (tự động cân bằng)", zhHans: "防削波失真（自动前级）", zhHant: "防削波失真（自動前級）") }
    var dspStatusStreaming: String { t("Pro DSP Active · Live Stream", vi: "Pro DSP đang hoạt động · Trực tuyến", zhHans: "Pro DSP 已启用 · 实时串流", zhHant: "Pro DSP 已啟用 · 即時串流") }
    var dspStatusOffline: String { t("Pro DSP Active · Offline", vi: "Pro DSP đang hoạt động · Ngoại tuyến", zhHans: "Pro DSP 已启用 · 离线文件", zhHant: "Pro DSP 已啟用 · 離線檔案") }
    var dspStatusVideoBypass: String { t("Switch to Audio mode to hear DSP", vi: "Chuyển sang chế độ Âm thanh để nghe hiệu ứng", zhHans: "切换到音频模式以启用音效", zhHant: "切換至音訊模式以啟用音效") }
    var dspStatusInactive: String { t("Direct Playback (Effects Off)", vi: "Phát trực tiếp (Hiệu ứng đang tắt)", zhHans: "直通播放（音效已关闭）", zhHant: "直通播放（音效已關閉）") }
    var eqCategoryAll: String { t("All", vi: "Tất cả", zhHans: "全部", zhHant: "全部") }
    var eqCategoryGenre: String { t("Genres", vi: "Thể loại", zhHans: "曲风", zhHant: "曲風") }
    var eqCategoryStudio: String { t("Studio & Singing", vi: "Phòng thu & Hát", zhHans: "录音棚与演唱", zhHant: "錄音室與演唱") }
    var eqCategoryHeadphone: String { t("Headphones", vi: "Tai nghe", zhHans: "耳机调音", zhHant: "耳機調音") }
    var eqPresetLabel: String { t("EQ Preset", vi: "Chế độ EQ", zhHans: "均衡器预设", zhHant: "等化器預設") }
    var resetLabel: String { t("Reset", vi: "Đặt lại", zhHans: "重置", zhHant: "重設") }
    var normalizeVolumeLabel: String { t("Volume normalization", vi: "Chuẩn hóa âm lượng", zhHans: "音量标准化", zhHant: "音量標準化") }
    var normalizeVolumeHint: String {
        t("Automatically balances loudness across quiet and loud tracks.", vi: "Tự động cân bằng âm lượng giữa bài hát nhỏ và to theo chuẩn YouTube.", zhHans: "自动平衡不同歌曲之间的音量差异。", zhHant: "自動平衡不同歌曲之間的音量差異。")
    }
    var sponsorBlockLabel: String { t("Skip non-music (SponsorBlock)", vi: "Bỏ qua đoạn nói chuyện MV (SponsorBlock)", zhHans: "跳过 MV 非音乐片段 (SponsorBlock)", zhHant: "跳過 MV 非音樂片段 (SponsorBlock)") }
    var skippedSegmentToast: String { t("Skipped non-music section", vi: "Đã bỏ qua đoạn ngoài nhạc", zhHans: "已跳过非音乐片段", zhHant: "已跳過非音樂片段") }
    var lyricsOffsetLabel: String { t("Sync offset", vi: "Độ trễ lời", zhHans: "歌词同步偏移", zhHant: "歌詞同步偏移") }
    var lyricsLookLabel: String { t("Lyrics appearance", vi: "Kiểu chữ lời bài hát", zhHans: "歌词外观", zhHant: "歌詞外觀") }
    var lyricsFontSizeLabel: String { t("Font size", vi: "Cỡ chữ", zhHans: "字体大小", zhHant: "字體大小") }
    var lyricsCenteredLabel: String { t("Center align lyrics", vi: "Căn giữa lời bài hát", zhHans: "歌词居中对齐", zhHant: "歌詞置中對齊") }

    var settingsAudioSection: String { t("Audio & DSP", vi: "Âm thanh & Hiệu ứng", zhHans: "音频与音效", zhHant: "音訊與音效") }
    var settingsQuality: String { t("Streaming & download quality", vi: "Chất lượng phát & tải", zhHans: "播放与下载音质", zhHant: "串流與下載音質") }
    var settingsQualityHint: String {
        t("Applies to new streams and downloads. Offline tracks always play straight from disk.", vi: "Áp dụng cho luồng phát và bản tải mới. Nhạc đã tải luôn phát trực tiếp từ máy.", zhHans: "适用于新播放和下载。离线歌曲直接从本地播放。", zhHant: "適用於新播放與下載。離線歌曲直接從本機播放。")
    }
    var settingsLanguageSection: String { t("Language, Region & Theme", vi: "Ngôn ngữ, Quốc gia & Giao diện", zhHans: "语言、地区与外观", zhHant: "語言、地區與外觀") }
    var uiLanguageLabel: String { t("App language", vi: "Ngôn ngữ ứng dụng", zhHans: "应用语言", zhHant: "應用程式語言") }
    var contentCountryLabel: String { t("Content country", vi: "Quốc gia nội dung", zhHans: "内容地区", zhHant: "內容地區") }
    var accentColorLabel: String { t("Accent theme", vi: "Màu nhấn giao diện", zhHans: "主题强调色", zhHant: "主題強調色") }

    var settingsAccountSection: String { t("YouTube Music Account", vi: "Tài khoản YouTube Music", zhHans: "YouTube Music 账号", zhHant: "YouTube Music 帳號") }
    var settingsCookiePlaceholder: String { "SAPISID=…; __Secure-3PAPISID=…" }
    var settingsCookieHint: String {
        t("Stored securely in the iOS Keychain (device-only). Sign in with Google directly or paste a Cookie manually.", vi: "Lưu an toàn trong iOS Keychain (không sao lưu đám mây). Bạn có thể đăng nhập bằng Google hoặc dán Cookie thủ công.", zhHans: "安全保存在设备本地钥匙串中。可直接登录 Google 或手动粘贴 Cookie。", zhHant: "安全儲存在裝置本機鑰匙圈中。可直接登入 Google 或手動貼上 Cookie。")
    }
    var manualCookieLabel: String { t("Or paste Cookie manually", vi: "Hoặc dán Cookie thủ công", zhHans: "或手动粘贴 Cookie", zhHant: "或手動貼上 Cookie") }
    var clearCookie: String { t("Clear Cookie", vi: "Xóa Cookie", zhHans: "清除 Cookie", zhHant: "清除 Cookie") }

    var settingsPrivacySection: String { t("Privacy & Policy", vi: "Quyền riêng tư & Pháp lý", zhHans: "隐私与政策", zhHant: "隱私與政策") }
    var settingsUpdatesSection: String { t("Wireless Updates (SideStore)", vi: "Cập nhật không dây (SideStore)", zhHans: "无线更新 (SideStore)", zhHant: "無線更新 (SideStore)") }
    var checkForUpdates: String { t("Check for updates", vi: "Kiểm tra bản mới", zhHans: "检查更新", zhHant: "檢查更新") }
    var checkingUpdates: String { t("Checking…", vi: "Đang kiểm tra…", zhHans: "正在检查…", zhHant: "正在檢查…") }
    var upToDate: String { t("You're up to date", vi: "Bạn đang dùng bản mới nhất", zhHans: "已是最新版本", zhHant: "已是最新版本") }
    var updateAvailableTitle: String { t("Update available", vi: "Có bản cập nhật mới", zhHans: "发现新版本", zhHant: "有可用更新") }
    var updateViaSideStore: String { t("Update via SideStore", vi: "Cập nhật qua SideStore", zhHans: "通过 SideStore 更新", zhHant: "透過 SideStore 更新") }
    var addSourceToSideStore: String { t("Add Cobham Music source to SideStore", vi: "Thêm nguồn Cobham Music vào SideStore", zhHans: "将源添加到 SideStore", zhHant: "將來源加入 SideStore") }
    var downloadIpaDirectly: String { t("Download .ipa directly", vi: "Tải trực tiếp file .ipa", zhHans: "直接下载 .ipa", zhHant: "直接下載 .ipa") }
    var updatesHint: String {
        t("Whenever GitHub Actions finishes a new build, SideStore automatically picks it up so you can update over Wi-Fi without USB.", vi: "Mỗi lần GitHub Actions build xong bản mới, SideStore sẽ tự nhận để bạn bấm Update qua Wi-Fi mà không cần cắm cáp USB.", zhHans: "GitHub Actions 构建完成后，SideStore 将自动发现新版本供您 Wi-Fi 更新。", zhHant: "GitHub Actions 建置完成後，SideStore 將自動偵測新版本供您透過 Wi-Fi 更新。")
    }
    var privacySummary: String {
        t("Zero telemetry, zero tracking, zero analytics. Session credentials stay in the iOS Keychain and offline downloads remain strictly on your iPhone.", vi: "Không theo dõi, không quảng cáo, không thu thập dữ liệu. Phiên đăng nhập nằm trong iOS Keychain và nhạc ngoại tuyến chỉ nằm trên iPhone của bạn.", zhHans: "零遥测、零追踪、零统计。登录凭据仅保存在本地钥匙串，离线歌曲仅存储在您的 iPhone 中。", zhHant: "零遙測、零追蹤、零分析。登入憑證僅儲存於本機鑰匙圈，離線歌曲僅保留於您的 iPhone。")
    }

    // Structured PC-style Settings Groups & Pages
    var settingsSearchPrompt: String { t("Search settings…", vi: "Tìm kiếm cài đặt…", zhHans: "搜索设置…", zhHant: "搜尋設定…") }
    var groupListening: String { t("Listening", vi: "Nghe nhạc", zhHans: "收听", zhHant: "聆聽") }
    var groupLook: String { t("Look", vi: "Giao diện", zhHans: "外观", zhHant: "外觀") }
    var groupAccounts: String { t("Accounts", vi: "Tài khoản", zhHans: "账号", zhHant: "帳號") }
    var groupApp: String { t("App", vi: "Ứng dụng", zhHans: "应用", zhHant: "應用程式") }

    var catPlayback: String { t("Playback", vi: "Phát nhạc", zhHans: "播放", zhHant: "播放") }
    var catSound: String { t("Sound", vi: "Âm thanh", zhHans: "声音", zhHant: "音效") }
    var catEqualizer: String { "Equalizer & Pitch" }
    var catLyrics: String { t("Lyrics", vi: "Lời bài hát", zhHans: "歌词", zhHant: "歌詞") }
    var catVideos: String { t("Music Videos", vi: "Music Video", zhHans: "音乐视频", zhHant: "音樂影片") }
    var catContent: String { t("Content & Ratings", vi: "Nội dung & Phân loại", zhHans: "内容与分级", zhHant: "內容與分級") }
    var catThemes: String { t("Themes & Appearance", vi: "Chủ đề & Hiển thị", zhHans: "主题与外观", zhHant: "主題與外觀") }
    var catAccount: String { t("YouTube Music", vi: "Tài khoản YouTube Music", zhHans: "YouTube Music 账号", zhHant: "YouTube Music 帳號") }
    var catConnections: String { t("Connections (ListenBrainz)", vi: "Kết nối (ListenBrainz)", zhHans: "连接 (ListenBrainz)", zhHant: "連線 (ListenBrainz)") }
    var catGeneral: String { t("General", vi: "Cài đặt chung", zhHans: "通用", zhHant: "一般") }
    var catDownloads: String { t("Downloads & Storage", vi: "Tải xuống & Bộ nhớ", zhHans: "下载与存储", zhHant: "下載與儲存空間") }
    var catUpdates: String { t("Wireless Updates", vi: "Cập nhật không dây", zhHans: "无线更新", zhHant: "無線更新") }
    var catAbout: String { t("About & Privacy", vi: "Giới thiệu & Pháp lý", zhHans: "关于与隐私", zhHant: "關於與隱私") }

    var autoplayLabel: String { t("Autoplay radio at end of queue", vi: "Tự động phát tiếp (Autoplay)", zhHans: "队列结束自动播放电台", zhHant: "佇列結束自動播放電台") }
    var restoreSessionLabel: String { t("Restore previous queue on launch", vi: "Khôi phục hàng đợi khi mở app", zhHans: "启动时恢复上次队列", zhHant: "啟動時恢復上次佇列") }
    var preferVideoLabel: String { t("Prefer Video MV mode when available", vi: "Tự bật Video MV khi bài có hình", zhHans: "可用时优先播放 MV 视频", zhHant: "可用時優先播放 MV 影片") }
    var hideExplicitLabel: String { t("Hide explicit songs from lists", vi: "Ẩn bài hát gắn nhãn Explicit (18+)", zhHans: "隐藏含露骨内容歌曲", zhHant: "隱藏含成人內容歌曲") }
    var backgroundStyleLabel: String { t("Background theme", vi: "Nền giao diện", zhHans: "背景风格", zhHant: "背景風格") }
    var miniPlayerLyricsLabel: String { t("Show live lyrics in Mini Player", vi: "Hiện lời đang hát trên thanh phát nhỏ", zhHans: "在迷你播放器显示实时歌词", zhHant: "於迷你播放器顯示即時歌詞") }
    var ambientGlowLabel: String { t("Ambient artwork color glow", vi: "Hiệu ứng màu nền theo ảnh bìa", zhHans: "专辑封面环境光晕", zhHant: "專輯封面環境光暈") }

    var listenBrainzTokenLabel: String { t("ListenBrainz user token", vi: "Mã token ListenBrainz", zhHans: "ListenBrainz 用户令牌", zhHant: "ListenBrainz 使用者權杖") }
    var listenBrainzHint: String {
        t("Submit listens to ListenBrainz when a track plays past half its length. Stored locally in iOS Keychain.", vi: "Tự động ghi nhận lượt nghe lên ListenBrainz khi phát qua 50% bài. Token lưu an toàn trong Keychain.", zhHans: "播放超过一半时自动上报到 ListenBrainz，令牌保存在钥匙串中。", zhHant: "播放超過一半時自動回傳至 ListenBrainz，權杖安全儲存於鑰匙圈。")
    }
    var verifyAndSaveLabel: String { t("Verify & Save", vi: "Kiểm tra & Lưu", zhHans: "验证并保存", zhHant: "驗證並儲存") }
    var connectedAsLabel: String { t("Connected as", vi: "Đã kết nối:", zhHans: "已连接：", zhHant: "已連線：") }
    var disconnectLabel: String { t("Disconnect", vi: "Ngắt kết nối", zhHans: "断开连接", zhHant: "中斷連線") }

    var offlineFilesLabel: String { t("Offline downloads", vi: "Nhạc đã tải xuống", zhHans: "离线歌曲", zhHant: "離線歌曲") }
    var streamCacheLabel: String { t("Stream audio cache (EQ/DSP)", vi: "Bộ nhớ đệm audio (EQ/Pitch)", zhHans: "串流音频缓存 (EQ/DSP)", zhHant: "串流音訊快取 (EQ/DSP)") }
    var clearStreamCacheLabel: String { t("Clear stream cache", vi: "Xóa bộ nhớ đệm audio", zhHans: "清除音频缓存", zhHant: "清除音訊快取") }
    var clearAllDownloadsLabel: String { t("Delete all offline downloads", vi: "Xóa toàn bộ nhạc ngoại tuyến", zhHans: "删除全部离线下载", zhHant: "刪除全部離線下載") }
    var keptPlaylistsSection: String { t("Pinned playlists & albums", vi: "Danh sách đang tự động tải mới", zhHans: "保持离线同步列表", zhHant: "保持離線同步清單") }

    func backgroundStyleName(_ style: BackgroundStyle) -> String {
        switch style {
        case .obsidian: return "Obsidian"
        case .midnight: return "Midnight"
        case .oled: return "OLED Black"
        }
    }

    // Unified Themes & Seasonal Atmosphere
    var themePresetsSection: String { t("Theme presets", vi: "Bộ giao diện (14 mẫu)", zhHans: "主题预设 (14 款)", zhHant: "主題預設 (14 款)") }
    var appearanceModeLabel: String { t("Appearance", vi: "Chế độ sáng / tối", zhHans: "外观模式", zhHant: "外觀模式") }
    var appearanceSystem: String { t("System", vi: "Hệ thống", zhHans: "跟随系统", zhHant: "跟隨系統") }
    var appearanceDark: String { t("Dark", vi: "Tối", zhHans: "深色", zhHant: "深色") }
    var appearanceLight: String { t("Light", vi: "Sáng", zhHans: "浅色", zhHant: "淺色") }

    func appearanceModeName(_ mode: AppearanceMode) -> String {
        switch mode {
        case .system: return appearanceSystem
        case .dark: return appearanceDark
        case .light: return appearanceLight
        }
    }

    var dynamicCoverAccentLabel: String { t("Dynamic cover accent", vi: "Màu nhấn động theo bìa nhạc", zhHans: "跟随封面动态主题色", zhHant: "跟隨封面動態主題色") }
    var nowPlayingStyleLabel: String { t("Now Playing style", vi: "Phong cách màn hình Đang phát", zhHans: "正在播放样式", zhHant: "正在播放樣式") }
    func nowPlayingStyleName(_ style: NowPlayingStyleOption) -> String {
        switch style {
        case .carousel: return t("Carousel", vi: "Bìa lướt ngang", zhHans: "封面轮播", zhHant: "封面輪播")
        case .vinyl: return t("Spinning Vinyl", vi: "Đĩa than xoay", zhHans: "旋转黑胶", zhHant: "旋轉黑膠")
        case .fullbleed: return t("Fullbleed", vi: "Tràn viền", zhHans: "全屏封面", zhHant: "全螢幕封面")
        case .lyricsFocus: return t("Lyrics Focus", vi: "Tập trung lời", zhHans: "歌词焦点", zhHant: "歌詞焦點")
        }
    }

    var seasonalSectionTitle: String { t("Seasonal & Holiday Effects", vi: "Hiệu ứng Mùa & Lễ hội", zhHans: "季节与节日氛围", zhHant: "季節與節日氛圍") }
    var seasonalModeLabel: String { t("Atmosphere mode", vi: "Chế độ hiệu ứng", zhHans: "氛围模式", zhHant: "氛圍模式") }
    func seasonalModeName(_ mode: SeasonalModeOption) -> String {
        switch mode {
        case .auto: return t("Auto", vi: "Tự động", zhHans: "自动", zhHant: "自動")
        case .manual: return t("Manual", vi: "Tự chọn", zhHans: "手动", zhHant: "手動")
        case .off: return t("Off", vi: "Tắt", zhHans: "关闭", zhHant: "關閉")
        }
    }

    var seasonalPreviewLabel: String { t("Live preview & pin occasion", vi: "Chọn / xem thử mùa & ngày lễ", zhHans: "选择/预览季节与节日", zhHant: "選擇/預覽季節與節日") }
    var seasonalIntensityLabel: String { t("Effect intensity", vi: "Mật độ hiệu ứng", zhHans: "粒子密度", zhHant: "粒子密度") }
    func effectIntensityName(_ intensity: EffectIntensityOption) -> String {
        switch intensity {
        case .subtle: return t("Subtle", vi: "Nhẹ nhàng", zhHans: "轻柔", zhHant: "輕柔")
        case .medium: return t("Medium", vi: "Vừa phải", zhHans: "适中", zhHant: "適中")
        case .vivid: return t("Vivid", vi: "Rực rỡ", zhHans: "绚丽", zhHant: "絢麗")
        }
    }

    var birthdayToggleLabel: String { t("Celebrate my birthday", vi: "Hiệu ứng chúc mừng sinh nhật", zhHans: "开启生日庆祝效果", zhHant: "開啟生日慶祝效果") }
    var birthdayMonthLabel: String { t("Month", vi: "Tháng", zhHans: "月", zhHant: "月") }
    var birthdayDayLabel: String { t("Day", vi: "Ngày", zhHans: "日", zhHant: "日") }
    var birthdayPrivacyHint: String {
        t("Stored only on this device. On your birthday, Cobham Music greets you with confetti.", vi: "Chỉ lưu cục bộ trên máy, không gửi đi đâu. Đúng ngày sinh nhật app sẽ bung pháo giấy chúc mừng bạn.", zhHans: "仅保存在本机，不会上传。生日当天应用将为你飘落庆祝彩纸。", zhHant: "僅儲存於本機，絕不上傳。生日當天將為你飄落慶祝彩紙。")
    }
    var lunarTodayLabel: String { t("VN Lunar Calendar", vi: "Âm lịch hôm nay", zhHans: "今日农历", zhHant: "今日農曆") }

    // Multi-Account Switcher
    var switchAccountTitle: String { t("Switch account", vi: "Chuyển đổi tài khoản", zhHans: "切换账号", zhHant: "切換帳號") }
    var switchAccountDesc: String {
        t(
            "Keep multiple Google accounts signed in and switch between them instantly.",
            vi: "Lưu nhiều tài khoản Google và chuyển đổi qua lại tức thì.",
            zhHans: "保留多个已登录的 Google 账号并即时切换。",
            zhHant: "保留多個已登入的 Google 帳號並即時切換。"
        )
    }
    var addAccountLabel: String { t("Add account", vi: "Thêm tài khoản", zhHans: "添加账号", zhHant: "新增帳號") }
    var switchAccountBtn: String { t("Switch", vi: "Chuyển", zhHans: "切换", zhHant: "切換") }
    var activeAccountBadge: String { t("Active", vi: "Đang dùng", zhHans: "当前使用", zhHant: "使用中") }
    var removeAccountLabel: String { t("Remove account", vi: "Xóa tài khoản", zhHans: "移除账号", zhHant: "移除帳號") }
    var pasteCookiesBtn: String { t("Paste cookies", vi: "Dán cookie", zhHans: "粘贴 Cookie", zhHant: "貼上 Cookie") }

    var appIconSectionTitle: String {
        t("App Icon", vi: "Biểu tượng ứng dụng", zhHans: "应用图标", zhHant: "應用程式圖示")
    }

    var seasonalHomeIconSection: String {
        t(
            "Seasonal & Holiday Home Screen Icons (Cobham)",
            vi: "Biểu tượng Mùa & Lễ hội màn hình chính (Cobham)",
            zhHans: "主屏幕季节与节日图标 (Cobham)",
            zhHant: "主畫面季節與節日圖示 (Cobham)"
        )
    }

    var applyCurrentSeasonalHomeIcon: String {
        t(
            "Use current seasonal icon on Home Screen",
            vi: "Áp dụng logo mùa hiện tại lên Màn hình chính",
            zhHans: "将当前节日图标设为桌面图标",
            zhHant: "將目前節日圖示設為主畫面圖示"
        )
    }

    var seasonalHomeIconIosHint: String {
        t(
            "iOS asks for confirmation whenever the Home Screen icon changes. In-app logos always update automatically with Seasonal Mode.",
            vi: "iOS yêu cầu xác nhận mỗi khi đổi icon màn hình chính. Logo bên trong app luôn tự cập nhật theo Hiệu ứng Mùa & Lễ hội.",
            zhHans: "iOS 每次更换主屏幕图标时都会弹出系统确认提示；应用内图标会随季节模式自动更新。",
            zhHant: "iOS 每次更換主畫面圖示時都會顯示系統確認提示；應用內圖示會隨季節模式自動更新。"
        )
    }

    var appIconUnsupportedError: String {
        t(
            "Alternate icons are not supported on this device.",
            vi: "Thiết bị này không hỗ trợ đổi biểu tượng ứng dụng.",
            zhHans: "当前设备不支持更换应用图标。",
            zhHant: "此裝置不支援更換應用程式圖示。"
        )
    }

    func appIconName(_ option: AppIconOption) -> String {
        switch option {
        case .cobham: return "Cobham"
        case .crimson: return t("Crimson", vi: "Đỏ thẫm", zhHans: "绯红", zhHant: "緋紅")
        case .pearl: return t("Pearl", vi: "Ngọc trai", zhHans: "珍珠白", zhHant: "珍珠白")
        case .copper: return t("Copper", vi: "Đồng ấm", zhHans: "暖铜", zhHant: "暖銅")
        case .emerald: return t("Emerald", vi: "Ngọc lục", zhHans: "翡翠", zhHant: "翡翠")
        case .graphite: return t("Graphite", vi: "Titan", zhHans: "石墨钛", zhHant: "石墨鈦")
        case .amber: return t("Amber", vi: "Hổ phách", zhHans: "琥珀", zhHant: "琥珀")
        case .ocean: return t("Ocean", vi: "Đại dương", zhHans: "海洋", zhHant: "海洋")
        case .aurora: return t("Aurora", vi: "Cực quang", zhHans: "极光", zhHant: "極光")
        case .sunset: return t("Sunset", vi: "Hoàng hôn", zhHans: "日落", zhHant: "日落")
        }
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
        case .high: return t("High (best AAC)", vi: "Cao (AAC tốt nhất)", zhHans: "高音质 (最佳 AAC)", zhHant: "高音質 (最佳 AAC)")
        case .medium: return t("Medium (128 kbps)", vi: "Trung bình (128 kbps)", zhHans: "标准 (128 kbps)", zhHant: "標準 (128 kbps)")
        case .low: return t("Data saver (~48 kbps)", vi: "Tiết kiệm (~48 kbps)", zhHans: "省流量 (~48 kbps)", zhHant: "省流量 (~48 kbps)")
        }
    }

    func eqPresetName(_ id: String) -> String {
        switch id {
        case "flat": return t("Flat", vi: "Mặc định", zhHans: "原声", zhHant: "原聲")
        case "bass_boost": return t("Bass Boost", vi: "Tăng Bass", zhHans: "重低音", zhHant: "重低音")
        case "deep_bass": return t("Deep Bass", vi: "Siêu trầm", zhHans: "超重低音", zhHant: "超重低音")
        case "treble_boost": return t("Treble Boost", vi: "Tăng Treble", zhHans: "高音增强", zhHant: "高音加強")
        case "vocal": return t("Vocal", vi: "Giọng hát", zhHans: "人声", zhHant: "人聲")
        case "electronic": return t("Electronic", vi: "Điện tử (EDM)", zhHans: "电子", zhHant: "電子")
        case "rock": return "Rock"
        case "pop": return "Pop"
        case "acoustic": return "Acoustic"
        case "classical": return t("Classical", vi: "Cổ điển", zhHans: "古典", zhHant: "古典")
        case "jazz": return "Jazz"
        case "hip_hop": return "Hip-Hop"
        case "rnb": return "R&B"
        case "late_night": return t("Late Night", vi: "Nghe đêm", zhHans: "深夜", zhHant: "深夜")
        case "studio_reference": return t("Studio", vi: "Phòng thu", zhHans: "录音棚", zhHant: "錄音室")
        case "karaoke_vocal": return t("Karaoke", vi: "Hát Karaoke", zhHans: "KTV 人声", zhHant: "KTV 人聲")
        case "airpods_pro": return "AirPods Pro"
        case "harman_target": return t("Harman", vi: "Chuẩn Harman", zhHans: "哈曼曲线", zhHant: "哈曼曲線")
        case "custom": return t("Custom", vi: "Tùy chỉnh", zhHans: "自定义", zhHant: "自訂")
        default: return id
        }
    }

    func spacePresetName(_ id: String) -> String {
        switch id {
        case "off": return t("Dry (Off)", vi: "Nguyên bản", zhHans: "原声（关）", zhHant: "原聲（關）")
        case "studio": return t("Studio", vi: "Phòng thu", zhHans: "录音棚", zhHant: "錄音室")
        case "room": return t("Cozy Room", vi: "Phòng kín", zhHans: "小房间", zhHant: "小房間")
        case "lounge": return t("Lounge", vi: "Phòng trà", zhHans: "音乐吧", zhHant: "音樂吧")
        case "plate": return t("Studio Plate", vi: "Vang đĩa", zhHans: "板式混响", zhHant: "板式殘響")
        case "hall": return t("Concert Hall", vi: "Hội trường", zhHans: "音乐厅", zhHant: "音樂廳")
        case "grand_hall": return t("Grand Hall", vi: "Đại sảnh", zhHans: "大礼堂", zhHant: "大禮堂")
        case "cathedral": return t("Cathedral", vi: "Nhà thờ", zhHans: "大教堂", zhHant: "大教堂")
        case "arena": return t("Live Stadium", vi: "Sân vận động", zhHans: "演唱会场", zhHant: "演唱會場")
        case "karaoke": return t("Karaoke Stage", vi: "Sân khấu Karaoke", zhHans: "KTV 舞台", zhHant: "KTV 舞台")
        default: return id
        }
    }

    func spacePresetIcon(_ id: String) -> String {
        switch id {
        case "off": return "speaker.wave.2"
        case "studio": return "mic.fill"
        case "room": return "house.fill"
        case "lounge": return "cup.and.saucer.fill"
        case "plate": return "record.circle.fill"
        case "hall": return "theatermasks.fill"
        case "grand_hall": return "building.columns.fill"
        case "cathedral": return "sparkles"
        case "arena": return "music.mic"
        case "karaoke": return "music.quarternote.3"
        default: return "waveform"
        }
    }

    func sleepMinutesLabel(_ mins: Int) -> String {
        t("\(mins) min", vi: "\(mins) phút", zhHans: "\(mins) 分钟", zhHant: "\(mins) 分鐘")
    }

    func downloadsSummary(count: Int, formattedSize: String) -> String {
        switch locale {
        case .vi: return "\(count) bài hát • \(formattedSize) trên máy"
        case .zhHans: return "\(count) 首歌曲 • \(formattedSize) 本地空间"
        case .zhHant: return "\(count) 首歌曲 • \(formattedSize) 本機空間"
        case .en: return "\(count) \(count == 1 ? "track" : "tracks") • \(formattedSize) on device"
        }
    }

    func trackCount(_ count: Int) -> String {
        switch locale {
        case .vi: return "\(count) mục"
        case .zhHans: return "\(count) 项"
        case .zhHant: return "\(count) 項"
        case .en: return "\(count) \(count == 1 ? "item" : "items")"
        }
    }
}
