//! Single source of truth for all user-visible text and error localization.
//!
//! `tr` performs an exhaustive match on `(Locale, Text)`, so any missing string
//! is caught at compile time.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::api::Filter;
use crate::error::{ApiError, AudioError, PlayerError, StreamError};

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
    NavSearch,
    NavLiked,
    NavQueue,
    NavSettings,

    FilterSongs,
    FilterVideos,
    FilterAlbums,
    FilterArtists,
    FilterPlaylists,

    SearchPlaceholder,
    SearchButtonTip,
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
}

/// Looks up the localized string for `text`.
pub fn tr(locale: Locale, text: Text) -> &'static str {
    use Text::*;
    match (locale, text) {
        (_, AppTitle) => "Cobham Music",

        (Locale::En, NavSearch) => "Search",
        (Locale::Vi, NavSearch) => "Tìm kiếm",
        (Locale::En, NavLiked) => "Liked songs",
        (Locale::Vi, NavLiked) => "Bài đã thích",
        (Locale::En, NavQueue) => "Queue",
        (Locale::Vi, NavQueue) => "Hàng đợi",
        (Locale::En, NavSettings) => "Settings",
        (Locale::Vi, NavSettings) => "Cài đặt",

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
        (Locale::En, SearchButtonTip) => "Search",
        (Locale::Vi, SearchButtonTip) => "Tìm kiếm",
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
            "Space  play / pause\nLeft / Right  seek 5 s\nShift + Left / Right  prev / next\nCtrl + F  search"
        }
        (Locale::Vi, ShortcutsHint) => {
            "Space  phát / tạm dừng\nTrái / Phải  tua 5 giây\nShift + Trái / Phải  trước / tiếp\nCtrl + F  tìm kiếm"
        }
        (Locale::En, AudioUnavailablePrefix) => "Audio unavailable",
        (Locale::Vi, AudioUnavailablePrefix) => "Không thể mở âm thanh",
        (Locale::En, SaveFailedPrefix) => "Could not save",
        (Locale::Vi, SaveFailedPrefix) => "Không thể lưu",
        (Locale::En, LikeNeedSignIn) => "Sign in with a cookie in Settings to like songs.",
        (Locale::Vi, LikeNeedSignIn) => "Hãy dán cookie trong Cài đặt để thích bài hát.",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_texts_non_empty_in_both_locales() {
        let all = [
            Text::AppTitle,
            Text::NavSearch,
            Text::NavLiked,
            Text::NavQueue,
            Text::NavSettings,
            Text::FilterSongs,
            Text::FilterVideos,
            Text::FilterAlbums,
            Text::FilterArtists,
            Text::FilterPlaylists,
            Text::SearchPlaceholder,
            Text::SearchButtonTip,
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
