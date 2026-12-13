//! SponsorBlock client (`sponsor.ajay.app`): fetches community-marked non-music,
//! sponsor, self-promotion, and interaction segments for music videos using only the
//! first four hex characters of the SHA-256 hash of `video_id`.

use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::ApiError;
use crate::stream::is_valid_video_id;

const API_BASE: &str = "https://sponsor.ajay.app/api/skipSegments";
const CATEGORIES: &str = r#"["music_offtopic","sponsor","selfpromo","interaction"]"#;

/// A skip window (seconds) inside a video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub category: String,
    pub video_duration: f64,
}

impl Segment {
    /// Returns true if the segment matches a cut of `duration` seconds (or duration was omitted).
    pub fn fits(&self, duration: f64) -> bool {
        self.video_duration <= 0.0 || (self.video_duration - duration).abs() < 3.0
    }
}

#[derive(Deserialize)]
struct RawVideo {
    #[serde(rename = "videoID")]
    video_id: String,
    segments: Vec<RawSegment>,
}

#[derive(Deserialize)]
struct RawSegment {
    segment: [f64; 2],
    #[serde(default)]
    category: String,
    #[serde(rename = "actionType")]
    action: String,
    #[serde(rename = "videoDuration", default)]
    duration: f64,
}

/// Fetches sorted SponsorBlock skip segments for `video_id`.
/// Returns an empty list on HTTP 404 (no segments submitted).
pub fn fetch_segments(
    http: &reqwest::blocking::Client,
    video_id: &str,
) -> Result<Vec<Segment>, ApiError> {
    if !is_valid_video_id(video_id) {
        return Err(ApiError::InvalidId);
    }
    let hash = Sha256::digest(video_id.as_bytes());
    let url = format!("{API_BASE}/{:02x}{:02x}", hash[0], hash[1]);
    let resp = http
        .get(url)
        .query(&[("categories", CATEGORIES), ("actionType", "skip")])
        .send()
        .map_err(|e| ApiError::Network {
            endpoint: "sponsorblock".to_owned(),
            detail: e.to_string(),
        })?;
    if resp.status() == StatusCode::NOT_FOUND {
        return Ok(Vec::new());
    }
    let status = resp.status();
    if !status.is_success() {
        return Err(ApiError::HttpStatus {
            endpoint: "sponsorblock".to_owned(),
            status: status.as_u16(),
            detail: "SponsorBlock request failed".to_owned(),
        });
    }
    let body = resp.text().map_err(|e| ApiError::Parse {
        endpoint: "sponsorblock".to_owned(),
        detail: e.to_string(),
    })?;
    parse_segments(&body, video_id)
}

/// Parses SponsorBlock's prefix array payload and extracts ordered segments for `video_id`.
pub fn parse_segments(body: &str, video_id: &str) -> Result<Vec<Segment>, ApiError> {
    let videos: Vec<RawVideo> = serde_json::from_str(body).map_err(|e| ApiError::Parse {
        endpoint: "sponsorblock".to_owned(),
        detail: e.to_string(),
    })?;
    let mut out: Vec<Segment> = videos
        .into_iter()
        .filter(|v| v.video_id == video_id)
        .flat_map(|v| v.segments)
        .filter(|s| s.action == "skip" && s.segment[1] > s.segment[0] + 0.5)
        .map(|s| Segment {
            start: s.segment[0],
            end: s.segment[1],
            category: s.category,
            video_duration: s.duration,
        })
        .collect();
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_filters_and_sorts_segments() {
        let json = r#"[
            {
                "videoID": "other123",
                "segments": [{"segment": [0.0, 5.0], "category": "sponsor", "actionType": "skip", "videoDuration": 180.0}]
            },
            {
                "videoID": "target99",
                "segments": [
                    {"segment": [150.0, 175.0], "category": "music_offtopic", "actionType": "skip", "videoDuration": 180.0},
                    {"segment": [10.0, 10.2], "category": "sponsor", "actionType": "skip", "videoDuration": 180.0},
                    {"segment": [0.0, 14.5], "category": "music_offtopic", "actionType": "skip", "videoDuration": 180.0},
                    {"segment": [40.0, 50.0], "category": "sponsor", "actionType": "mute", "videoDuration": 180.0}
                ]
            }
        ]"#;
        let segs = parse_segments(json, "target99").unwrap();
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].start, 0.0);
        assert_eq!(segs[0].end, 14.5);
        assert_eq!(segs[1].start, 150.0);
        assert!(segs[0].fits(180.5));
        assert!(!segs[0].fits(240.0));
    }

    #[test]
    fn rejects_invalid_video_id() {
        let http = reqwest::blocking::Client::new();
        assert!(matches!(
            fetch_segments(&http, "../bad"),
            Err(ApiError::InvalidId)
        ));
    }
}
