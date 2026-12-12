//! Structured domain errors.
//!
//! Core modules return these typed errors instead of user-facing strings; the
//! UI translates them through [`crate::i18n`] so copy stays centralized.

use std::fmt;

/// Errors returned by the YouTube Music API client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    NotSignedIn,
    InvalidId,
    HttpStatus {
        endpoint: String,
        status: u16,
        detail: String,
    },
    Network {
        endpoint: String,
        detail: String,
    },
    Parse {
        endpoint: String,
        detail: String,
    },
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSignedIn => f.write_str("not signed in"),
            Self::InvalidId => f.write_str("invalid YouTube Music ID"),
            Self::HttpStatus {
                endpoint,
                status,
                detail,
            } => {
                write!(f, "{endpoint}: HTTP {status}: {detail}")
            }
            Self::Network { endpoint, detail } => write!(f, "{endpoint} network error: {detail}"),
            Self::Parse { endpoint, detail } => write!(f, "{endpoint} parse error: {detail}"),
        }
    }
}

impl std::error::Error for ApiError {}

/// Errors returned while resolving or downloading an audio stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamError {
    InvalidVideoId,
    YtdlpNotFound,
    YtdlpFailed(String),
    UnexpectedOutput(String),
    Download { status: Option<u16>, detail: String },
    EmptyStream,
    Cancelled,
}

impl fmt::Display for StreamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVideoId => f.write_str("invalid video ID"),
            Self::YtdlpNotFound => f.write_str("yt-dlp is not installed"),
            Self::YtdlpFailed(msg) => write!(f, "yt-dlp: {msg}"),
            Self::UnexpectedOutput(msg) => write!(f, "unexpected yt-dlp output: {msg}"),
            Self::Download {
                status: Some(code),
                detail,
            } => write!(f, "HTTP {code}: {detail}"),
            Self::Download {
                status: None,
                detail,
            } => write!(f, "download error: {detail}"),
            Self::EmptyStream => f.write_str("empty audio stream"),
            Self::Cancelled => f.write_str("download cancelled"),
        }
    }
}

impl std::error::Error for StreamError {}

/// Errors returned by the audio device, decoder or playback controller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioError {
    DeviceUnavailable(String),
    ThreadDied,
    UnsupportedFormat(String),
    NoAudioTrack,
    UnknownSampleRate,
    NoDecoder(String),
    SeekFailed(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceUnavailable(e) => write!(f, "no audio output: {e}"),
            Self::ThreadDied => f.write_str("audio thread terminated"),
            Self::UnsupportedFormat(e) => write!(f, "unsupported audio: {e}"),
            Self::NoAudioTrack => f.write_str("no audio track"),
            Self::UnknownSampleRate => f.write_str("unknown sample rate"),
            Self::NoDecoder(e) => write!(f, "no decoder: {e}"),
            Self::SeekFailed(e) => write!(f, "seek failed: {e}"),
        }
    }
}

impl std::error::Error for AudioError {}

/// Playback-level errors surfaced to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerError {
    Stream(StreamError),
    Audio(AudioError),
    Autoplay(ApiError),
}

impl fmt::Display for PlayerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stream(e) => e.fmt(f),
            Self::Audio(e) => e.fmt(f),
            Self::Autoplay(e) => write!(f, "autoplay: {e}"),
        }
    }
}

impl std::error::Error for PlayerError {}

/// Errors returned while importing a YouTube Music session from a browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    InvalidBrowserSpec,
    YtdlpNotFound,
    ExportFailed(String),
    NoYoutubeSession,
    Io(String),
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBrowserSpec => f.write_str("invalid browser specification"),
            Self::YtdlpNotFound => f.write_str("yt-dlp is not installed"),
            Self::ExportFailed(msg) => write!(f, "browser cookie import failed: {msg}"),
            Self::NoYoutubeSession => {
                f.write_str("no signed-in YouTube Music session found in that browser")
            }
            Self::Io(msg) => write!(f, "temporary cookie file error: {msg}"),
        }
    }
}

impl std::error::Error for AuthError {}
