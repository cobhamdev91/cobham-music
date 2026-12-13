//! Single source of truth for all user-visible text and error localization.
//!
//! `tr` performs an exhaustive match on `(Locale, Text)`, so any missing string
//! is caught at compile time.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::api::Filter;
use crate::eq::EqPreset;
use crate::error::{ApiError, AudioError, AuthError, PlayerError, StreamError};
use crate::stream::AudioQuality;

/// Language preference stored in configuration.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Auto,
    En,
    Vi,
}

/// Active display locale.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Locale {
    En,
    Vi,
}

impl Locale {
    /// Two-letter `hl` language code passed to YouTube Music's InnerTube API.
    pub fn hl_code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Vi => "vi",
        }
    }
}

impl Language {
    pub const ALL: [Self; 3] = [Self::Auto, Self::En, Self::Vi];

    pub fn resolve(self) -> Locale {
        match self {
            Self::En => Locale::En,
            Self::Vi => Locale::Vi,
            Self::Auto => detect_locale(),
        }
    }
}

fn detect_locale() -> Locale {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var)
            && !val.is_empty()
            && val != "C"
            && val != "POSIX"
        {
            if val.to_ascii_lowercase().starts_with("vi") {
                return Locale::Vi;
            }
            return Locale::En;
        }
    }
    Locale::En
}

/// Every static string shown in the UI.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Text {
    AppTitle,
    NavHome,
    NavExplore,
    NavLiked,
    NavDownloads,
    NavQueue,
    NavSettings,

    RefreshTip,
    YourPlaylists,
    SignInButton,
    SignOutButton,
    SignInDialogTitle,
    SignInFromBrowser,
    SignInManualCookie,
    SignInBrowserHint,
    SignInImporting,
    SignInToSeePlaylists,
    SignOutTip,
    OpenYtmTip,

    FilterSongs,
    FilterVideos,
    FilterAlbums,
    FilterArtists,
    FilterPlaylists,

    SearchPlaceholder,
    SearchEmptyHint,
    LikedTitle,
    PlayAll,
    BackTip,
    PlayNextTip,
    EnqueueTip,
    RemoveTip,
    ClearQueue,
    QueueEmpty,
    NothingHere,

    NothingPlaying,
    Loading,
    Autoplay,
    AutoplayTip,
    PlayTip,
    PauseTip,
    PrevTip,
    NextTip,
    ShuffleTip,
    RepeatTip,
    RepeatOneTip,
    LikeTip,
    UnlikeTip,
    RightPanelTip,
    LyricsBtnTip,
    QueueBtnTip,
    ExpandPlayerTip,
    CollapsePlayerTip,
    FullscreenTip,
    ExitFullscreenTip,
    SyncedLyricsBadge,
    MuteTip,
    UnmuteTip,
    PlayingFromPrefix,
    EqBtnTip,
    MiniPlayerTip,
    ExitMiniPlayerTip,
    DownloadTip,
    DownloadedTip,
    DownloadingTip,
    RemoveDownloadTip,

    EqTitle,
    EqEnable,
    EqReset,
    EqPresetFlat,
    EqPresetBass,
    EqPresetDeepBass,
    EqPresetTreble,
    EqPresetVocal,
    EqPresetElectronic,
    EqPresetRock,
    EqPresetPop,
    EqPresetAcoustic,
    EqPresetClassical,
    EqPresetJazz,
    EqPresetHipHop,
    EqPresetRnB,
    EqPresetLateNight,
    EqPresetStudio,
    EqPresetKaraoke,
    EqPresetAirPodsPro,
    EqPresetHarman,
    EqPresetCustom,

    AudioQualityLabel,
    QualityHigh,
    QualityMedium,
    QualityLow,
    QualityHint,
    OpenEqualizerBtn,

    DownloadsTitle,
    DownloadsEmpty,
    OfflineBadge,
    DownloadSavedNotice,
    DownloadFailedPrefix,

    PanelNowPlaying,
    PanelUpNext,
    PanelLyrics,
    PanelCloseTip,
    AboutArtist,
    NextInQueue,
    OpenQueue,
    ShowLyrics,
    NoLyrics,
    NoArtistInfo,
    NoUpcoming,
    SubscribersLabel,

    SettingsTitle,
    AccountLabel,
    StatusSignedIn,
    StatusSignedOut,
    LanguageLabel,
    LangAuto,
    LangEn,
    LangVi,
    CookieLabel,
    CookieHint,
    YtdlpLabel,
    YtdlpHint,
    SaveButton,
    SavedSignedIn,
    SavedNoSapisid,
    SavedSignedOut,

    ShortcutsHint,
    AudioUnavailablePrefix,
    SaveFailedPrefix,
    LikeNeedSignIn,

    NormalizeVolumeLabel,
    NormalizeVolumeHint,
    PlaybackSpeedLabel,
    SleepTimerLabel,
    SleepTimerOff,
    SleepTimerEndOfTrack,
    LyricsOffsetTip,

    TranslateLyrics,
    RomanizeLyrics,
    LyricsTargetLang,
    TranslateAuto,
    DownloadingSection,
    CancelDownloadTip,
    RetryBtn,
    DownloadAllBtn,
    ArtistTopSongs,
    OpenArtistPage,
    ShuffleBtn,
    StartRadioBtn,
    RelatedTitle,
    NoRelated,
    ShowAllBtn,
    NavLibrary,
    TabAlbums,
    TabArtists,
    TabHistory,
    PlayingFromLabel,
    RemoveSelectedBtn,
    SelectModeBtn,
    DoneBtn,
    PinOnTopTip,
    UnpinOnTopTip,
    GoToArtistTip,
    FilterInListHint,
}

/// Looks up the localized string for `text`.
pub fn tr(locale: Locale, text: Text) -> &'static str {
    use Text::*;
    match (locale, text) {
        (_, AppTitle) => "Cobham Music",

        (Locale::En, NavHome) => "Home",
        (Locale::Vi, NavHome) => "Trang chủ",
        (Locale::En, NavExplore) => "Explore",
        (Locale::Vi, NavExplore) => "Khám phá",
        (Locale::En, NavLiked) => "Liked songs",
        (Locale::Vi, NavLiked) => "Bài đã thích",
        (Locale::En, NavDownloads) => "Downloads",
        (Locale::Vi, NavDownloads) => "Đã tải xuống",
        (Locale::En, NavQueue) => "Queue",
        (Locale::Vi, NavQueue) => "Hàng đợi",
        (Locale::En, NavSettings) => "Settings",
        (Locale::Vi, NavSettings) => "Cài đặt",

        (Locale::En, RefreshTip) => "Refresh",
        (Locale::Vi, RefreshTip) => "Làm mới",
        (Locale::En, YourPlaylists) => "YOUR PLAYLISTS",
        (Locale::Vi, YourPlaylists) => "PLAYLIST CỦA BẠN",
        (Locale::En, SignInButton) => "Sign in",
        (Locale::Vi, SignInButton) => "Đăng nhập",
        (Locale::En, SignOutButton) => "Sign out",
        (Locale::Vi, SignOutButton) => "Đăng xuất",
        (Locale::En, SignInDialogTitle) => "Sign in to YouTube Music",
        (Locale::Vi, SignInDialogTitle) => "Đăng nhập YouTube Music",
        (Locale::En, SignInFromBrowser) => "From browser",
        (Locale::Vi, SignInFromBrowser) => "Từ trình duyệt",
        (Locale::En, SignInManualCookie) => "Paste cookie",
        (Locale::Vi, SignInManualCookie) => "Dán cookie",
        (Locale::En, SignInBrowserHint) => {
            "Pick a browser where you are already signed in to music.youtube.com. \
             Cobham Music imports only your YouTube session cookies and saves them locally (mode 0600)."
        }
        (Locale::Vi, SignInBrowserHint) => {
            "Chọn trình duyệt bạn đã đăng nhập sẵn music.youtube.com. \
             Cobham Music chỉ nhập cookie phiên YouTube và lưu cục bộ trên máy (quyền 0600)."
        }
        (Locale::En, SignInImporting) => "Importing session from browser…",
        (Locale::Vi, SignInImporting) => "Đang nhập phiên đăng nhập từ trình duyệt…",
        (Locale::En, SignInToSeePlaylists) => "Sign in to see your playlists",
        (Locale::Vi, SignInToSeePlaylists) => "Đăng nhập để xem playlist của bạn",
        (Locale::En, SignOutTip) => "Sign out",
        (Locale::Vi, SignOutTip) => "Đăng xuất",
        (Locale::En, OpenYtmTip) => "Open music.youtube.com",
        (Locale::Vi, OpenYtmTip) => "Mở music.youtube.com",

        (Locale::En, FilterSongs) => "Songs",
        (Locale::Vi, FilterSongs) => "Bài hát",
        (Locale::En, FilterVideos) => "Videos",
        (Locale::Vi, FilterVideos) => "Video",
        (Locale::En, FilterAlbums) => "Albums",
        (Locale::Vi, FilterAlbums) => "Album",
        (Locale::En, FilterArtists) => "Artists",
        (Locale::Vi, FilterArtists) => "Nghệ sĩ",
        (Locale::En, FilterPlaylists) => "Playlists",
        (Locale::Vi, FilterPlaylists) => "Danh sách phát",

        (Locale::En, SearchPlaceholder) => "Search songs, albums, artists…",
        (Locale::Vi, SearchPlaceholder) => "Tìm bài hát, album, nghệ sĩ…",
        (Locale::En, SearchEmptyHint) => "Search YouTube Music to start listening",
        (Locale::Vi, SearchEmptyHint) => "Tìm kiếm trên YouTube Music để bắt đầu nghe",
        (Locale::En, LikedTitle) => "Liked songs",
        (Locale::Vi, LikedTitle) => "Bài đã thích",
        (Locale::En, PlayAll) => "Play all",
        (Locale::Vi, PlayAll) => "Phát tất cả",
        (Locale::En, BackTip) => "Back",
        (Locale::Vi, BackTip) => "Quay lại",
        (Locale::En, PlayNextTip) => "Play next",
        (Locale::Vi, PlayNextTip) => "Phát tiếp theo",
        (Locale::En, EnqueueTip) => "Add to queue",
        (Locale::Vi, EnqueueTip) => "Thêm vào hàng đợi",
        (Locale::En, RemoveTip) => "Remove from queue",
        (Locale::Vi, RemoveTip) => "Xóa khỏi hàng đợi",
        (Locale::En, ClearQueue) => "Clear",
        (Locale::Vi, ClearQueue) => "Xóa hết",
        (Locale::En, QueueEmpty) => "The queue is empty. Add songs from search.",
        (Locale::Vi, QueueEmpty) => "Hàng đợi trống. Hãy thêm bài từ tìm kiếm.",
        (Locale::En, NothingHere) => "Nothing here.",
        (Locale::Vi, NothingHere) => "Không có gì ở đây.",

        (Locale::En, NothingPlaying) => "Nothing playing",
        (Locale::Vi, NothingPlaying) => "Chưa phát bài nào",
        (Locale::En, Loading) => "Loading…",
        (Locale::Vi, Loading) => "Đang tải…",
        (Locale::En, Autoplay) => "Autoplay",
        (Locale::Vi, Autoplay) => "Tự động phát",
        (Locale::En, AutoplayTip) => "When the queue ends, keep playing similar songs",
        (Locale::Vi, AutoplayTip) => "Khi hết hàng đợi, tự động phát các bài tương tự",
        (Locale::En, PlayTip) => "Play (Space)",
        (Locale::Vi, PlayTip) => "Phát (Space)",
        (Locale::En, PauseTip) => "Pause (Space)",
        (Locale::Vi, PauseTip) => "Tạm dừng (Space)",
        (Locale::En, PrevTip) => "Previous (Shift+Left)",
        (Locale::Vi, PrevTip) => "Bài trước (Shift+Trái)",
        (Locale::En, NextTip) => "Next (Shift+Right)",
        (Locale::Vi, NextTip) => "Bài tiếp (Shift+Phải)",
        (Locale::En, ShuffleTip) => "Shuffle",
        (Locale::Vi, ShuffleTip) => "Phát ngẫu nhiên",
        (Locale::En, RepeatTip) => "Repeat",
        (Locale::Vi, RepeatTip) => "Lặp lại",
        (Locale::En, RepeatOneTip) => "Repeat one",
        (Locale::Vi, RepeatOneTip) => "Lặp lại 1 bài",
        (Locale::En, LikeTip) => "Like song",
        (Locale::Vi, LikeTip) => "Thích bài hát",
        (Locale::En, UnlikeTip) => "Remove like",
        (Locale::Vi, UnlikeTip) => "Bỏ thích",
        (Locale::En, RightPanelTip) => "Now playing panel",
        (Locale::Vi, RightPanelTip) => "Bảng Đang phát",
        (Locale::En, LyricsBtnTip) => "Lyrics",
        (Locale::Vi, LyricsBtnTip) => "Lời bài hát",
        (Locale::En, QueueBtnTip) => "Queue",
        (Locale::Vi, QueueBtnTip) => "Hàng đợi",
        (Locale::En, ExpandPlayerTip) => "Open full Now Playing view",
        (Locale::Vi, ExpandPlayerTip) => "Mở màn hình Đang phát toàn cửa sổ",
        (Locale::En, CollapsePlayerTip) => "Close Now Playing view (Esc)",
        (Locale::Vi, CollapsePlayerTip) => "Đóng màn hình Đang phát (Esc)",
        (Locale::En, FullscreenTip) => "Fullscreen (F11)",
        (Locale::Vi, FullscreenTip) => "Toàn màn hình (F11)",
        (Locale::En, ExitFullscreenTip) => "Exit fullscreen (F11)",
        (Locale::Vi, ExitFullscreenTip) => "Thoát toàn màn hình (F11)",
        (Locale::En, SyncedLyricsBadge) => "Synced",
        (Locale::Vi, SyncedLyricsBadge) => "Đồng bộ",
        (Locale::En, MuteTip) => "Mute",
        (Locale::Vi, MuteTip) => "Tắt tiếng",
        (Locale::En, UnmuteTip) => "Unmute",
        (Locale::Vi, UnmuteTip) => "Bật tiếng",
        (Locale::En, PlayingFromPrefix) => "Playing from",
        (Locale::Vi, PlayingFromPrefix) => "Đang phát từ",
        (Locale::En, EqBtnTip) => "Equalizer",
        (Locale::Vi, EqBtnTip) => "Bộ chỉnh âm (EQ)",
        (Locale::En, MiniPlayerTip) => "Mini player (Ctrl+M)",
        (Locale::Vi, MiniPlayerTip) => "Trình phát thu nhỏ (Ctrl+M)",
        (Locale::En, ExitMiniPlayerTip) => "Return to full window (Ctrl+M)",
        (Locale::Vi, ExitMiniPlayerTip) => "Quay lại cửa sổ đầy đủ (Ctrl+M)",
        (Locale::En, DownloadTip) => "Download for offline listening",
        (Locale::Vi, DownloadTip) => "Tải xuống nghe ngoại tuyến",
        (Locale::En, DownloadedTip) => "Saved offline (click to remove)",
        (Locale::Vi, DownloadedTip) => "Đã lưu ngoại tuyến (bấm để xóa)",
        (Locale::En, DownloadingTip) => "Downloading…",
        (Locale::Vi, DownloadingTip) => "Đang tải xuống…",
        (Locale::En, RemoveDownloadTip) => "Delete offline file",
        (Locale::Vi, RemoveDownloadTip) => "Xóa bản tải xuống",

        (Locale::En, EqTitle) => "Equalizer",
        (Locale::Vi, EqTitle) => "Bộ chỉnh âm (Equalizer)",
        (Locale::En, EqEnable) => "Enable equalizer",
        (Locale::Vi, EqEnable) => "Bật bộ chỉnh âm",
        (Locale::En, EqReset) => "Reset",
        (Locale::Vi, EqReset) => "Đặt lại",
        (Locale::En, EqPresetFlat) => "Flat",
        (Locale::Vi, EqPresetFlat) => "Mặc định",
        (Locale::En, EqPresetBass) => "Bass Boost",
        (Locale::Vi, EqPresetBass) => "Tăng Bass",
        (Locale::En, EqPresetDeepBass) => "Deep Bass",
        (Locale::Vi, EqPresetDeepBass) => "Siêu trầm",
        (Locale::En, EqPresetTreble) => "Treble Boost",
        (Locale::Vi, EqPresetTreble) => "Tăng Treble",
        (Locale::En, EqPresetVocal) => "Vocal",
        (Locale::Vi, EqPresetVocal) => "Giọng hát",
        (Locale::En, EqPresetElectronic) => "Electronic",
        (Locale::Vi, EqPresetElectronic) => "Điện tử",
        (Locale::En, EqPresetRock) => "Rock",
        (Locale::Vi, EqPresetRock) => "Rock",
        (Locale::En, EqPresetPop) => "Pop",
        (Locale::Vi, EqPresetPop) => "Pop",
        (Locale::En, EqPresetAcoustic) => "Acoustic",
        (Locale::Vi, EqPresetAcoustic) => "Acoustic",
        (Locale::En, EqPresetClassical) => "Classical",
        (Locale::Vi, EqPresetClassical) => "Cổ điển",
        (Locale::En, EqPresetJazz) => "Jazz",
        (Locale::Vi, EqPresetJazz) => "Jazz",
        (Locale::En, EqPresetHipHop) => "Hip-Hop",
        (Locale::Vi, EqPresetHipHop) => "Hip-Hop",
        (Locale::En, EqPresetRnB) => "R&B",
        (Locale::Vi, EqPresetRnB) => "R&B",
        (Locale::En, EqPresetLateNight) => "Late Night",
        (Locale::Vi, EqPresetLateNight) => "Đêm khuya",
        (Locale::En, EqPresetStudio) => "Studio Reference",
        (Locale::Vi, EqPresetStudio) => "Phòng thu",
        (Locale::En, EqPresetKaraoke) => "Karaoke Vocal",
        (Locale::Vi, EqPresetKaraoke) => "Hát Karaoke",
        (Locale::En, EqPresetAirPodsPro) => "AirPods Pro",
        (Locale::Vi, EqPresetAirPodsPro) => "AirPods Pro",
        (Locale::En, EqPresetHarman) => "Harman Target",
        (Locale::Vi, EqPresetHarman) => "Chuẩn Harman",
        (Locale::En, EqPresetCustom) => "Custom",
        (Locale::Vi, EqPresetCustom) => "Tùy chỉnh",

        (Locale::En, AudioQualityLabel) => "Audio quality",
        (Locale::Vi, AudioQualityLabel) => "Chất lượng âm thanh",
        (Locale::En, QualityHigh) => "High (best AAC)",
        (Locale::Vi, QualityHigh) => "Cao (AAC tốt nhất)",
        (Locale::En, QualityMedium) => "Medium (128 kbps)",
        (Locale::Vi, QualityMedium) => "Trung bình (128 kbps)",
        (Locale::En, QualityLow) => "Data saver (~48 kbps)",
        (Locale::Vi, QualityLow) => "Tiết kiệm dữ liệu (~48 kbps)",
        (Locale::En, QualityHint) => {
            "Applies to new streams and downloads. Downloaded songs always play straight from disk."
        }
        (Locale::Vi, QualityHint) => {
            "Áp dụng cho luồng phát và bản tải mới. Bài đã tải luôn phát trực tiếp từ máy không cần mạng."
        }
        (Locale::En, OpenEqualizerBtn) => "Open Equalizer",
        (Locale::Vi, OpenEqualizerBtn) => "Mở bộ chỉnh âm (EQ)",

        (Locale::En, DownloadsTitle) => "Downloads",
        (Locale::Vi, DownloadsTitle) => "Nhạc đã tải xuống",
        (Locale::En, DownloadsEmpty) => {
            "No offline tracks yet. Click the download icon on any playing song to save it for offline playback."
        }
        (Locale::Vi, DownloadsEmpty) => {
            "Chưa có bài nhạc ngoại tuyến nào. Bấm biểu tượng tải xuống trên bài đang phát để lưu nghe không cần mạng."
        }
        (Locale::En, OfflineBadge) => "Offline",
        (Locale::Vi, OfflineBadge) => "Ngoại tuyến",
        (Locale::En, DownloadSavedNotice) => "Saved for offline playback.",
        (Locale::Vi, DownloadSavedNotice) => "Đã lưu để nghe ngoại tuyến.",
        (Locale::En, DownloadFailedPrefix) => "Download failed",
        (Locale::Vi, DownloadFailedPrefix) => "Tải xuống thất bại",

        (Locale::En, PanelNowPlaying) => "Now playing",
        (Locale::Vi, PanelNowPlaying) => "Đang phát",
        (Locale::En, PanelUpNext) => "Up next",
        (Locale::Vi, PanelUpNext) => "Tiếp theo",
        (Locale::En, PanelLyrics) => "Lyrics",
        (Locale::Vi, PanelLyrics) => "Lời bài hát",
        (Locale::En, PanelCloseTip) => "Close panel",
        (Locale::Vi, PanelCloseTip) => "Đóng bảng",
        (Locale::En, AboutArtist) => "About the artist",
        (Locale::Vi, AboutArtist) => "Giới thiệu nghệ sĩ",
        (Locale::En, NextInQueue) => "Next in queue",
        (Locale::Vi, NextInQueue) => "Tiếp theo trong hàng đợi",
        (Locale::En, OpenQueue) => "Open queue",
        (Locale::Vi, OpenQueue) => "Mở hàng đợi",
        (Locale::En, ShowLyrics) => "Show lyrics",
        (Locale::Vi, ShowLyrics) => "Xem lời đầy đủ",
        (Locale::En, NoLyrics) => "No lyrics available for this song.",
        (Locale::Vi, NoLyrics) => "Chưa có lời bài hát cho bài này.",
        (Locale::En, NoArtistInfo) => "No artist details available.",
        (Locale::Vi, NoArtistInfo) => "Chưa có thông tin nghệ sĩ.",
        (Locale::En, NoUpcoming) => "No upcoming songs in the queue.",
        (Locale::Vi, NoUpcoming) => "Không có bài tiếp theo trong hàng đợi.",
        (Locale::En, SubscribersLabel) => "subscribers",
        (Locale::Vi, SubscribersLabel) => "người đăng ký",

        (Locale::En, SettingsTitle) => "Settings",
        (Locale::Vi, SettingsTitle) => "Cài đặt",
        (Locale::En, AccountLabel) => "Account",
        (Locale::Vi, AccountLabel) => "Tài khoản",
        (Locale::En, StatusSignedIn) => "Signed in (cookie)",
        (Locale::Vi, StatusSignedIn) => "Đã đăng nhập (cookie)",
        (Locale::En, StatusSignedOut) => "Not signed in",
        (Locale::Vi, StatusSignedOut) => "Chưa đăng nhập",
        (Locale::En, LanguageLabel) => "Language",
        (Locale::Vi, LanguageLabel) => "Ngôn ngữ",
        (Locale::En, LangAuto) => "System default",
        (Locale::Vi, LangAuto) => "Theo hệ thống",
        (Locale::En, LangEn) => "English",
        (Locale::Vi, LangEn) => "English",
        (Locale::En, LangVi) => "Tiếng Việt",
        (Locale::Vi, LangVi) => "Tiếng Việt",
        (Locale::En, CookieLabel) => "YouTube Music cookie",
        (Locale::Vi, CookieLabel) => "Cookie YouTube Music",
        (Locale::En, CookieHint) => "SAPISID=…; __Secure-3PAPISID=…; …",
        (Locale::Vi, CookieHint) => "SAPISID=…; __Secure-3PAPISID=…; …",
        (Locale::En, YtdlpLabel) => "Extra yt-dlp arguments",
        (Locale::Vi, YtdlpLabel) => "Tham số yt-dlp bổ sung",
        (Locale::En, YtdlpHint) => "--cookies-from-browser firefox",
        (Locale::Vi, YtdlpHint) => "--cookies-from-browser firefox",
        (Locale::En, SaveButton) => "Save",
        (Locale::Vi, SaveButton) => "Lưu",
        (Locale::En, SavedSignedIn) => "Saved. Signed in with your cookie.",
        (Locale::Vi, SavedSignedIn) => "Đã lưu. Đã đăng nhập bằng cookie.",
        (Locale::En, SavedNoSapisid) => {
            "Saved, but the cookie has no SAPISID, so you are not signed in."
        }
        (Locale::Vi, SavedNoSapisid) => {
            "Đã lưu, nhưng cookie thiếu SAPISID nên chưa đăng nhập được."
        }
        (Locale::En, SavedSignedOut) => "Saved. Using YouTube Music without an account.",
        (Locale::Vi, SavedSignedOut) => "Đã lưu. Đang dùng không cần tài khoản.",

        (Locale::En, ShortcutsHint) => {
            "Space  play / pause\nLeft / Right  seek 5 s\nShift + Left / Right  prev / next\nCtrl + F  search\nF11  fullscreen player\nCtrl + M  mini player\nEsc  exit fullscreen / collapse"
        }
        (Locale::Vi, ShortcutsHint) => {
            "Space  phát / tạm dừng\nTrái / Phải  tua 5 giây\nShift + Trái / Phải  trước / tiếp\nCtrl + F  tìm kiếm\nF11  toàn màn hình\nCtrl + M  trình phát thu nhỏ\nEsc  thoát toàn màn hình / thu gọn"
        }
        (Locale::En, AudioUnavailablePrefix) => "Audio unavailable",
        (Locale::Vi, AudioUnavailablePrefix) => "Không thể mở âm thanh",
        (Locale::En, SaveFailedPrefix) => "Could not save",
        (Locale::Vi, SaveFailedPrefix) => "Không thể lưu",
        (Locale::En, LikeNeedSignIn) => "Sign in with a cookie in Settings to like songs.",
        (Locale::Vi, LikeNeedSignIn) => "Hãy dán cookie trong Cài đặt để thích bài hát.",

        (Locale::En, NormalizeVolumeLabel) => "Volume normalization",
        (Locale::Vi, NormalizeVolumeLabel) => "Chuẩn hóa âm lượng",
        (Locale::En, NormalizeVolumeHint) => {
            "Balance loudness automatically across quiet and loud tracks."
        }
        (Locale::Vi, NormalizeVolumeHint) => {
            "Tự động cân bằng âm lượng giữa các bài hát nhỏ và to."
        }
        (Locale::En, PlaybackSpeedLabel) => "Playback speed",
        (Locale::Vi, PlaybackSpeedLabel) => "Tốc độ phát",
        (Locale::En, SleepTimerLabel) => "Sleep timer",
        (Locale::Vi, SleepTimerLabel) => "Hẹn giờ tắt nhạc",
        (Locale::En, SleepTimerOff) => "Off",
        (Locale::Vi, SleepTimerOff) => "Tắt",
        (Locale::En, SleepTimerEndOfTrack) => "End of track",
        (Locale::Vi, SleepTimerEndOfTrack) => "Hết bài này",
        (Locale::En, LyricsOffsetTip) => "Sync offset",
        (Locale::Vi, LyricsOffsetTip) => "Chỉnh độ trễ lời",

        (Locale::En, TranslateLyrics) => "Translate",
        (Locale::Vi, TranslateLyrics) => "Dịch lời",
        (Locale::En, RomanizeLyrics) => "Romanize",
        (Locale::Vi, RomanizeLyrics) => "Phiên âm",
        (Locale::En, LyricsTargetLang) => "Lyrics translation language",
        (Locale::Vi, LyricsTargetLang) => "Ngôn ngữ dịch lời bài hát",
        (Locale::En, TranslateAuto) => "Auto (App language)",
        (Locale::Vi, TranslateAuto) => "Tự động (Theo app)",
        (Locale::En, DownloadingSection) => "Downloading",
        (Locale::Vi, DownloadingSection) => "Đang tải xuống",
        (Locale::En, CancelDownloadTip) => "Cancel download",
        (Locale::Vi, CancelDownloadTip) => "Hủy tải xuống",
        (Locale::En, RetryBtn) => "Retry",
        (Locale::Vi, RetryBtn) => "Thử lại",
        (Locale::En, DownloadAllBtn) => "Download all",
        (Locale::Vi, DownloadAllBtn) => "Tải tất cả",
        (Locale::En, ArtistTopSongs) => "Top songs",
        (Locale::Vi, ArtistTopSongs) => "Bài hát nổi bật",
        (Locale::En, OpenArtistPage) => "Open artist page",
        (Locale::Vi, OpenArtistPage) => "Mở trang nghệ sĩ",
        (Locale::En, ShuffleBtn) => "Shuffle",
        (Locale::Vi, ShuffleBtn) => "Trộn bài",
        (Locale::En, StartRadioBtn) => "Radio",
        (Locale::Vi, StartRadioBtn) => "Phát Radio",
        (Locale::En, RelatedTitle) => "Related",
        (Locale::Vi, RelatedTitle) => "Liên quan",
        (Locale::En, NoRelated) => "No related tracks available.",
        (Locale::Vi, NoRelated) => "Chưa có gợi ý liên quan.",
        (Locale::En, ShowAllBtn) => "Show all",
        (Locale::Vi, ShowAllBtn) => "Xem tất cả",
        (Locale::En, NavLibrary) => "Library",
        (Locale::Vi, NavLibrary) => "Thư viện",
        (Locale::En, TabAlbums) => "Albums",
        (Locale::Vi, TabAlbums) => "Album",
        (Locale::En, TabArtists) => "Artists",
        (Locale::Vi, TabArtists) => "Nghệ sĩ",
        (Locale::En, TabHistory) => "History",
        (Locale::Vi, TabHistory) => "Lịch sử",
        (Locale::En, PlayingFromLabel) => "Playing from",
        (Locale::Vi, PlayingFromLabel) => "Đang phát từ",
        (Locale::En, RemoveSelectedBtn) => "Remove selected",
        (Locale::Vi, RemoveSelectedBtn) => "Xóa đã chọn",
        (Locale::En, SelectModeBtn) => "Select",
        (Locale::Vi, SelectModeBtn) => "Chọn",
        (Locale::En, DoneBtn) => "Done",
        (Locale::Vi, DoneBtn) => "Xong",
        (Locale::En, PinOnTopTip) => "Pin on top",
        (Locale::Vi, PinOnTopTip) => "Ghim trên cùng",
        (Locale::En, UnpinOnTopTip) => "Unpin from top",
        (Locale::Vi, UnpinOnTopTip) => "Bỏ ghim trên cùng",
        (Locale::En, GoToArtistTip) => "Open artist",
        (Locale::Vi, GoToArtistTip) => "Mở trang nghệ sĩ",
        (Locale::En, FilterInListHint) => "Filter tracks...",
        (Locale::Vi, FilterInListHint) => "Lọc nhanh bài hát...",
    }
}

pub fn tr_filter(locale: Locale, filter: Filter) -> &'static str {
    let key = match filter {
        Filter::Songs => Text::FilterSongs,
        Filter::Videos => Text::FilterVideos,
        Filter::Albums => Text::FilterAlbums,
        Filter::Artists => Text::FilterArtists,
        Filter::Playlists => Text::FilterPlaylists,
    };
    tr(locale, key)
}

pub fn tr_language(locale: Locale, lang: Language) -> &'static str {
    match lang {
        Language::Auto => tr(locale, Text::LangAuto),
        Language::En => tr(locale, Text::LangEn),
        Language::Vi => tr(locale, Text::LangVi),
    }
}

pub fn tr_quality(locale: Locale, q: AudioQuality) -> &'static str {
    match q {
        AudioQuality::High => tr(locale, Text::QualityHigh),
        AudioQuality::Medium => tr(locale, Text::QualityMedium),
        AudioQuality::Low => tr(locale, Text::QualityLow),
    }
}

pub fn tr_eq_preset(locale: Locale, preset: EqPreset) -> &'static str {
    let key = match preset {
        EqPreset::Flat => Text::EqPresetFlat,
        EqPreset::BassBoost => Text::EqPresetBass,
        EqPreset::DeepBass => Text::EqPresetDeepBass,
        EqPreset::TrebleBoost => Text::EqPresetTreble,
        EqPreset::Vocal => Text::EqPresetVocal,
        EqPreset::Electronic => Text::EqPresetElectronic,
        EqPreset::Rock => Text::EqPresetRock,
        EqPreset::Pop => Text::EqPresetPop,
        EqPreset::Acoustic => Text::EqPresetAcoustic,
        EqPreset::Classical => Text::EqPresetClassical,
        EqPreset::Jazz => Text::EqPresetJazz,
        EqPreset::HipHop => Text::EqPresetHipHop,
        EqPreset::RnB => Text::EqPresetRnB,
        EqPreset::LateNight => Text::EqPresetLateNight,
        EqPreset::StudioReference => Text::EqPresetStudio,
        EqPreset::KaraokeVocal => Text::EqPresetKaraoke,
        EqPreset::AirPodsPro => Text::EqPresetAirPodsPro,
        EqPreset::HarmanTarget => Text::EqPresetHarman,
        EqPreset::Custom => Text::EqPresetCustom,
    };
    tr(locale, key)
}

pub fn format_downloads_summary(locale: Locale, count: usize, size: &str) -> String {
    match locale {
        Locale::En => format!(
            "{count} {} • {size} on disk",
            if count == 1 { "track" } else { "tracks" }
        ),
        Locale::Vi => format!("{count} bài hát • {size} trên máy"),
    }
}

pub fn format_search_title(locale: Locale, filter: Filter, query: &str) -> String {
    let f = tr_filter(locale, filter);
    match locale {
        Locale::En => format!("{f} for “{query}”"),
        Locale::Vi => format!("{f} cho “{query}”"),
    }
}

pub fn format_queue_title(locale: Locale, count: usize) -> String {
    format!("{} ({count})", tr(locale, Text::NavQueue))
}

pub fn format_cookie_help(locale: Locale, config_path: &Path) -> String {
    let p = config_path.display();
    match locale {
        Locale::En => format!(
            "Open music.youtube.com signed in, press F12 › Network, select any request to \
             music.youtube.com and copy its whole “Cookie” request header here. \
             It is stored only in {p}."
        ),
        Locale::Vi => format!(
            "Mở music.youtube.com đã đăng nhập, nhấn F12 › Network, chọn một yêu cầu tới \
             music.youtube.com và dán toàn bộ giá trị “Cookie” vào đây. \
             Chỉ lưu trên máy tại {p}."
        ),
    }
}

pub fn format_ytdlp_help(locale: Locale) -> &'static str {
    match locale {
        Locale::En => {
            "Optional, e.g. --cookies-from-browser firefox (helps with age-restricted songs)."
        }
        Locale::Vi => {
            "Tùy chọn, ví dụ --cookies-from-browser firefox (hỗ trợ bài giới hạn độ tuổi)."
        }
    }
}

pub fn tr_api_error(locale: Locale, err: &ApiError) -> String {
    match (locale, err) {
        (Locale::En, ApiError::NotSignedIn) => {
            "Not signed in. Paste your music.youtube.com cookie in Settings.".into()
        }
        (Locale::Vi, ApiError::NotSignedIn) => {
            "Chưa đăng nhập. Hãy dán cookie music.youtube.com trong Cài đặt.".into()
        }
        (Locale::En, ApiError::InvalidId) => "Invalid YouTube Music ID.".into(),
        (Locale::Vi, ApiError::InvalidId) => "Mã YouTube Music không hợp lệ.".into(),
        (
            Locale::En,
            ApiError::HttpStatus {
                endpoint,
                status,
                detail,
            },
        ) => {
            format!("{endpoint}: HTTP {status} ({detail})")
        }
        (
            Locale::Vi,
            ApiError::HttpStatus {
                endpoint,
                status,
                detail,
            },
        ) => {
            format!("Lỗi {endpoint} (HTTP {status}): {detail}")
        }
        (Locale::En, ApiError::Network { endpoint, detail }) => {
            format!("Request to {endpoint} failed: {detail}")
        }
        (Locale::Vi, ApiError::Network { endpoint, detail }) => {
            format!("Không kết nối được tới {endpoint}: {detail}")
        }
        (Locale::En, ApiError::Parse { endpoint, detail }) => {
            format!("Unexpected response from {endpoint}: {detail}")
        }
        (Locale::Vi, ApiError::Parse { endpoint, detail }) => {
            format!("Phản hồi lạ từ {endpoint}: {detail}")
        }
    }
}

pub fn tr_stream_error(locale: Locale, err: &StreamError) -> String {
    match (locale, err) {
        (Locale::En, StreamError::InvalidVideoId) => "Invalid video ID.".into(),
        (Locale::Vi, StreamError::InvalidVideoId) => "Mã bài hát không hợp lệ.".into(),
        (Locale::En, StreamError::YtdlpNotFound) => "yt-dlp is not installed.".into(),
        (Locale::Vi, StreamError::YtdlpNotFound) => "Chưa cài yt-dlp trên máy.".into(),
        (_, StreamError::YtdlpFailed(msg)) => format!("yt-dlp: {msg}"),
        (Locale::En, StreamError::UnexpectedOutput(msg)) => {
            format!("Unexpected yt-dlp output: {msg}")
        }
        (Locale::Vi, StreamError::UnexpectedOutput(msg)) => {
            format!("Đầu ra yt-dlp không hợp lệ: {msg}")
        }
        (
            Locale::En,
            StreamError::Download {
                status: Some(code),
                detail,
            },
        ) => {
            format!("Download failed (HTTP {code}): {detail}")
        }
        (
            Locale::Vi,
            StreamError::Download {
                status: Some(code),
                detail,
            },
        ) => {
            format!("Tải nhạc thất bại (HTTP {code}): {detail}")
        }
        (
            Locale::En,
            StreamError::Download {
                status: None,
                detail,
            },
        ) => {
            format!("Download failed: {detail}")
        }
        (
            Locale::Vi,
            StreamError::Download {
                status: None,
                detail,
            },
        ) => {
            format!("Tải nhạc thất bại: {detail}")
        }
        (Locale::En, StreamError::EmptyStream) => "YouTube returned an empty audio stream.".into(),
        (Locale::Vi, StreamError::EmptyStream) => "YouTube trả về luồng âm thanh rỗng.".into(),
        (Locale::En, StreamError::Cancelled) => "Download cancelled.".into(),
        (Locale::Vi, StreamError::Cancelled) => "Đã hủy tải xuống.".into(),
    }
}

pub fn tr_audio_error(locale: Locale, err: &AudioError) -> String {
    match (locale, err) {
        (Locale::En, AudioError::DeviceUnavailable(e)) => format!("No audio output device: {e}"),
        (Locale::Vi, AudioError::DeviceUnavailable(e)) => {
            format!("Không tìm thấy thiết bị âm thanh: {e}")
        }
        (Locale::En, AudioError::ThreadDied) => "Audio thread stopped unexpectedly.".into(),
        (Locale::Vi, AudioError::ThreadDied) => "Luồng âm thanh đã dừng đột ngột.".into(),
        (Locale::En, AudioError::UnsupportedFormat(e)) => format!("Unsupported audio format: {e}"),
        (Locale::Vi, AudioError::UnsupportedFormat(e)) => {
            format!("Định dạng âm thanh không hỗ trợ: {e}")
        }
        (Locale::En, AudioError::NoAudioTrack) => "No audio track found in stream.".into(),
        (Locale::Vi, AudioError::NoAudioTrack) => "Không tìm thấy luồng âm thanh.".into(),
        (Locale::En, AudioError::UnknownSampleRate) => "Unknown sample rate.".into(),
        (Locale::Vi, AudioError::UnknownSampleRate) => "Không rõ tần số lấy mẫu.".into(),
        (Locale::En, AudioError::NoDecoder(e)) => format!("Cannot open decoder: {e}"),
        (Locale::Vi, AudioError::NoDecoder(e)) => format!("Không khởi tạo được bộ giải mã: {e}"),
        (Locale::En, AudioError::SeekFailed(e)) => format!("Seek failed: {e}"),
        (Locale::Vi, AudioError::SeekFailed(e)) => format!("Tua thất bại: {e}"),
    }
}

pub fn tr_player_error(locale: Locale, err: &PlayerError) -> String {
    match err {
        PlayerError::Stream(e) => tr_stream_error(locale, e),
        PlayerError::Audio(e) => tr_audio_error(locale, e),
        PlayerError::Autoplay(e) => {
            let prefix = tr(locale, Text::Autoplay);
            format!("{prefix}: {}", tr_api_error(locale, e))
        }
    }
}

pub fn tr_auth_error(locale: Locale, err: &AuthError) -> String {
    match (locale, err) {
        (Locale::En, AuthError::InvalidBrowserSpec) => "Invalid browser selection.".into(),
        (Locale::Vi, AuthError::InvalidBrowserSpec) => "Lựa chọn trình duyệt không hợp lệ.".into(),
        (Locale::En, AuthError::YtdlpNotFound) => "yt-dlp is not installed.".into(),
        (Locale::Vi, AuthError::YtdlpNotFound) => "Chưa cài yt-dlp trên máy.".into(),
        (Locale::En, AuthError::ExportFailed(msg)) => {
            format!("Could not read browser cookies: {msg}")
        }
        (Locale::Vi, AuthError::ExportFailed(msg)) => {
            format!("Không đọc được cookie trình duyệt: {msg}")
        }
        (Locale::En, AuthError::NoYoutubeSession) => {
            "No signed-in YouTube Music account found in that browser. \
             Open music.youtube.com in it and sign in first."
                .into()
        }
        (Locale::Vi, AuthError::NoYoutubeSession) => {
            "Không tìm thấy tài khoản YouTube Music đã đăng nhập trong trình duyệt này. \
             Hãy mở music.youtube.com trên trình duyệt đó và đăng nhập trước."
                .into()
        }
        (Locale::En, AuthError::Io(msg)) => format!("Could not access temp cookie file: {msg}"),
        (Locale::Vi, AuthError::Io(msg)) => format!("Lỗi tệp cookie tạm: {msg}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_texts_non_empty_in_both_locales() {
        let all = [
            Text::AppTitle,
            Text::NavHome,
            Text::NavExplore,
            Text::NavLiked,
            Text::NavDownloads,
            Text::NavQueue,
            Text::NavSettings,
            Text::RefreshTip,
            Text::YourPlaylists,
            Text::SignInButton,
            Text::SignOutButton,
            Text::SignInDialogTitle,
            Text::SignInFromBrowser,
            Text::SignInManualCookie,
            Text::SignInBrowserHint,
            Text::SignInImporting,
            Text::SignInToSeePlaylists,
            Text::SignOutTip,
            Text::OpenYtmTip,
            Text::FilterSongs,
            Text::FilterVideos,
            Text::FilterAlbums,
            Text::FilterArtists,
            Text::FilterPlaylists,
            Text::SearchPlaceholder,
            Text::SearchEmptyHint,
            Text::LikedTitle,
            Text::PlayAll,
            Text::BackTip,
            Text::PlayNextTip,
            Text::EnqueueTip,
            Text::RemoveTip,
            Text::ClearQueue,
            Text::QueueEmpty,
            Text::NothingHere,
            Text::NothingPlaying,
            Text::Loading,
            Text::Autoplay,
            Text::AutoplayTip,
            Text::PlayTip,
            Text::PauseTip,
            Text::PrevTip,
            Text::NextTip,
            Text::ShuffleTip,
            Text::RepeatTip,
            Text::RepeatOneTip,
            Text::LikeTip,
            Text::UnlikeTip,
            Text::RightPanelTip,
            Text::LyricsBtnTip,
            Text::QueueBtnTip,
            Text::ExpandPlayerTip,
            Text::CollapsePlayerTip,
            Text::FullscreenTip,
            Text::ExitFullscreenTip,
            Text::SyncedLyricsBadge,
            Text::MuteTip,
            Text::UnmuteTip,
            Text::PlayingFromPrefix,
            Text::EqBtnTip,
            Text::MiniPlayerTip,
            Text::ExitMiniPlayerTip,
            Text::DownloadTip,
            Text::DownloadedTip,
            Text::DownloadingTip,
            Text::RemoveDownloadTip,
            Text::EqTitle,
            Text::EqEnable,
            Text::EqReset,
            Text::EqPresetFlat,
            Text::EqPresetBass,
            Text::EqPresetDeepBass,
            Text::EqPresetTreble,
            Text::EqPresetVocal,
            Text::EqPresetElectronic,
            Text::EqPresetRock,
            Text::EqPresetPop,
            Text::EqPresetAcoustic,
            Text::EqPresetClassical,
            Text::EqPresetJazz,
            Text::EqPresetHipHop,
            Text::EqPresetRnB,
            Text::EqPresetLateNight,
            Text::EqPresetStudio,
            Text::EqPresetKaraoke,
            Text::EqPresetAirPodsPro,
            Text::EqPresetHarman,
            Text::EqPresetCustom,
            Text::AudioQualityLabel,
            Text::QualityHigh,
            Text::QualityMedium,
            Text::QualityLow,
            Text::QualityHint,
            Text::OpenEqualizerBtn,
            Text::DownloadsTitle,
            Text::DownloadsEmpty,
            Text::OfflineBadge,
            Text::DownloadSavedNotice,
            Text::DownloadFailedPrefix,
            Text::PanelNowPlaying,
            Text::PanelUpNext,
            Text::PanelLyrics,
            Text::PanelCloseTip,
            Text::AboutArtist,
            Text::NextInQueue,
            Text::OpenQueue,
            Text::ShowLyrics,
            Text::NoLyrics,
            Text::NoArtistInfo,
            Text::NoUpcoming,
            Text::SubscribersLabel,
            Text::SettingsTitle,
            Text::AccountLabel,
            Text::StatusSignedIn,
            Text::StatusSignedOut,
            Text::LanguageLabel,
            Text::LangAuto,
            Text::LangEn,
            Text::LangVi,
            Text::CookieLabel,
            Text::CookieHint,
            Text::YtdlpLabel,
            Text::YtdlpHint,
            Text::SaveButton,
            Text::SavedSignedIn,
            Text::SavedNoSapisid,
            Text::SavedSignedOut,
            Text::ShortcutsHint,
            Text::AudioUnavailablePrefix,
            Text::SaveFailedPrefix,
            Text::LikeNeedSignIn,
        ];
        for t in all {
            assert!(!tr(Locale::En, t).is_empty(), "empty En for {t:?}");
            assert!(!tr(Locale::Vi, t).is_empty(), "empty Vi for {t:?}");
        }
    }

    #[test]
    fn translates_structured_errors() {
        let e = PlayerError::Autoplay(ApiError::NotSignedIn);
        assert!(tr_player_error(Locale::Vi, &e).contains("Chưa đăng nhập"));
        assert!(tr_player_error(Locale::En, &e).contains("Not signed in"));
    }
}
