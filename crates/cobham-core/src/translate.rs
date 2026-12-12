//! Lyric line romanization and translation with disk caching.
//!
//! Queries Unison's batch translate endpoint first (returning both translation
//! and romanization in one call), then falls back to Google Translate's keyless
//! endpoints for any missing lines. Results are cached on disk per track and target language.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::lyrics;

const UNISON_TRANSLATE: &str = "https://unison.betterlyrics.org/translate";
const ENDPOINTS: [(&str, &str); 2] = [
    ("https://translate.googleapis.com/translate_a/single", "gtx"),
    (
        "https://clients5.google.com/translate_a/single",
        "dict-chrome-ex",
    ),
];
const BATCH_SEPARATOR: &str = "\n\n;\n\n";

/// Per-line romanization and translation strings aligned by index with source lyric lines.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsExtras {
    pub roman: Vec<Option<String>>,
    pub trans: Vec<Option<String>>,
}

pub fn cache_dir() -> PathBuf {
    lyrics::cache_dir().join("translations")
}

/// Fetches (or loads from disk cache) romanization and translation for `lines` into `target`.
pub fn fetch_extras(
    http: &reqwest::blocking::Client,
    cache_key: &str,
    lines: &[String],
    target: &str,
) -> Option<LyricsExtras> {
    fetch_extras_in(&cache_dir(), http, cache_key, lines, target)
}

pub fn fetch_extras_in(
    dir: &Path,
    http: &reqwest::blocking::Client,
    cache_key: &str,
    lines: &[String],
    target: &str,
) -> Option<LyricsExtras> {
    let target = target.trim();
    if lines.is_empty() || target.is_empty() {
        return None;
    }

    let file = dir.join(format!(
        "{}.json",
        safe_name(&format!("{cache_key}_{target}"))
    ));
    if let Some(cached) = fs::read(&file)
        .ok()
        .and_then(|b| serde_json::from_slice::<LyricsExtras>(&b).ok())
        && cached.roman.len() == lines.len()
        && cached.trans.len() == lines.len()
    {
        return Some(cached);
    }

    let mut uniq: Vec<&str> = Vec::new();
    for line in lines
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && *l != "♪")
    {
        if !uniq.contains(&line) {
            uniq.push(line);
        }
    }
    if uniq.is_empty() {
        return None;
    }

    let mut roman: Vec<Option<String>> = vec![None; uniq.len()];
    let mut trans: Vec<Option<String>> = vec![None; uniq.len()];
    let mut complete = true;

    if let Ok(rows) = fetch_unison(http, &uniq, target) {
        for (i, (t, r)) in rows.into_iter().enumerate() {
            if let Some(t) = t.filter(|t| !t.eq_ignore_ascii_case(uniq[i])) {
                trans[i] = Some(t);
            }
            if let Some(r) = r.filter(|r| non_latin(uniq[i]) && !r.eq_ignore_ascii_case(uniq[i])) {
                roman[i] = Some(r);
            }
        }
    }

    let need_roman: Vec<usize> = (0..uniq.len())
        .filter(|&i| roman[i].is_none() && non_latin(uniq[i]))
        .collect();
    if !need_roman.is_empty() {
        let texts: Vec<&str> = need_roman.iter().map(|&i| uniq[i]).collect();
        let rl = romanization_language(None, &texts);
        match fetch_google_romanize(http, &texts, &rl) {
            Ok(out) => {
                for (k, &i) in need_roman.iter().enumerate() {
                    roman[i] = out
                        .get(k)
                        .cloned()
                        .flatten()
                        .filter(|r| !r.eq_ignore_ascii_case(uniq[i]));
                }
            }
            Err(e) => {
                complete = false;
                log::warn!("romanization failed: {e}");
            }
        }
    }

    let need_trans: Vec<usize> = (0..uniq.len()).filter(|&i| trans[i].is_none()).collect();
    if !need_trans.is_empty() {
        let mut order = need_trans;
        order.sort_by_key(|&i| !non_latin(uniq[i]));
        let texts: Vec<&str> = order.iter().map(|&i| uniq[i]).collect();
        match fetch_google_translate(http, &texts, target) {
            Ok(out) => {
                for (k, &i) in order.iter().enumerate() {
                    trans[i] = out
                        .get(k)
                        .cloned()
                        .flatten()
                        .filter(|t| !t.eq_ignore_ascii_case(uniq[i]));
                }
            }
            Err(e) => {
                complete = false;
                log::warn!("translation failed: {e}");
            }
        }
    }

    let pick = |table: &[Option<String>], l: &str| {
        uniq.iter()
            .position(|u| *u == l.trim())
            .and_then(|i| table[i].clone())
    };
    let extras = LyricsExtras {
        roman: lines.iter().map(|l| pick(&roman, l)).collect(),
        trans: lines.iter().map(|l| pick(&trans, l)).collect(),
    };
    if complete
        && (extras.roman.iter().any(Option::is_some) || extras.trans.iter().any(Option::is_some))
    {
        let _ = fs::create_dir_all(dir);
        let tmp = dir.join(format!(
            ".{}.json.tmp",
            safe_name(&format!("{cache_key}_{target}"))
        ));
        if let Ok(json) = serde_json::to_vec(&extras)
            && fs::write(&tmp, json).is_ok()
        {
            let _ = fs::rename(tmp, file);
        }
    }
    Some(extras)
}

type UnisonRow = (Option<String>, Option<String>);

fn fetch_unison(
    http: &reqwest::blocking::Client,
    lines: &[&str],
    target: &str,
) -> Result<Vec<UnisonRow>, String> {
    let body = serde_json::json!({ "lines": lines, "to": target });
    let v: Value = http
        .post(UNISON_TRANSLATE)
        .json(&body)
        .timeout(Duration::from_secs(12))
        .send()
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;
    parse_unison_rows(&v, lines.len())
}

fn parse_unison_rows(v: &Value, expected_len: usize) -> Result<Vec<UnisonRow>, String> {
    let rows = v["lines"].as_array().ok_or_else(|| {
        v["error"]
            .as_str()
            .unwrap_or("missing lines in unison response")
            .to_owned()
    })?;
    if rows.len() != expected_len {
        return Err(format!(
            "unison answered {} lines for {}",
            rows.len(),
            expected_len
        ));
    }
    Ok(rows
        .iter()
        .map(|r| {
            let needs = r["needsTranslation"].as_bool().unwrap_or(true);
            let t = r["translation"]
                .as_str()
                .filter(|_| needs)
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            let ro = r["romanization"]
                .as_str()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            (t, ro)
        })
        .collect())
}

fn call_google(
    http: &reqwest::blocking::Client,
    query: &[(&str, &str)],
    text: &str,
) -> Result<Value, String> {
    let mut last_err = String::from("no translation endpoints");
    for (url, client) in ENDPOINTS {
        let mut q = vec![("client", client)];
        q.extend_from_slice(query);
        let resp = match http
            .post(url)
            .query(&q)
            .form(&[("q", text)])
            .timeout(Duration::from_secs(12))
            .send()
        {
            Ok(r) => r,
            Err(e) => {
                last_err = e.to_string();
                continue;
            }
        };
        match resp.error_for_status() {
            Ok(ok) => return ok.json().map_err(|e| e.to_string()),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn fetch_google_romanize(
    http: &reqwest::blocking::Client,
    lines: &[&str],
    lang: &str,
) -> Result<Vec<Option<String>>, String> {
    let mut sep = "0000".to_owned();
    while lines.iter().any(|l| l.contains(&sep)) {
        sep.push('0');
    }
    let latn = format!("{lang}-Latn");
    let joined = lines.join(&format!(" {sep} "));
    let v = call_google(
        http,
        &[("sl", lang), ("tl", &latn), ("dt", "t"), ("dt", "rm")],
        &joined,
    )?;
    let mut full = String::new();
    for part in v[0].as_array().into_iter().flatten() {
        if let Some(r) = part[3].as_str().or_else(|| part[2].as_str()) {
            full.push_str(r);
        }
    }
    let out: Vec<Option<String>> = full
        .split(sep.as_str())
        .map(|s| Some(s.trim().to_owned()).filter(|s| !s.is_empty()))
        .collect();
    if out.len() != lines.len() {
        return Err(format!(
            "romanization split into {} parts, expected {}",
            out.len(),
            lines.len()
        ));
    }
    Ok(out)
}

fn fetch_google_translate(
    http: &reqwest::blocking::Client,
    lines: &[&str],
    target: &str,
) -> Result<Vec<Option<String>>, String> {
    let joined = lines.join(BATCH_SEPARATOR);
    let v = call_google(
        http,
        &[("sl", "auto"), ("tl", target), ("dt", "t")],
        &joined,
    )?;
    let text: String = v[0]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s[0].as_str())
        .collect();
    let mut out: Vec<String> = text.split(BATCH_SEPARATOR).map(str::to_owned).collect();
    if out.len() < lines.len() {
        let semi: Vec<String> = text
            .split(';')
            .filter(|l| !l.trim().is_empty())
            .map(str::to_owned)
            .collect();
        let nl: Vec<String> = text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_owned)
            .collect();
        if semi.len() == lines.len() {
            out = semi;
        } else if nl.len() == lines.len() {
            out = nl;
        } else if out.len() == 1 && lines.len() > 1 {
            return Err(format!(
                "translation failed to split: expected {}, got 1",
                lines.len()
            ));
        }
    }
    Ok((0..lines.len())
        .map(|i| {
            out.get(i)
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .collect())
}

fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn same_lang(a: &str, b: &str) -> bool {
    let base = |s: &str| {
        s.split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    base(a) == base(b)
}

const ROMANIZATION_LANGUAGES: &[&str] = &[
    "ja", "ko", "zh", "ru", "hi", "ar", "th", "el", "he", "bn", "ta", "te", "ml", "kn", "gu", "pa",
    "si", "my", "ka", "km", "lo", "uk", "bg", "sr", "fa", "ur",
];

fn romanization_language(lang: Option<&str>, lines: &[&str]) -> String {
    if let Some(l) = lang.filter(|l| ROMANIZATION_LANGUAGES.iter().any(|r| same_lang(l, r))) {
        return l.to_owned();
    }
    let mut tally: Vec<(&str, usize)> = Vec::new();
    for l in lines {
        if let Some(d) = script_language(l) {
            match tally.iter_mut().find(|(k, _)| *k == d) {
                Some((_, n)) => *n += 1,
                None => tally.push((d, 1)),
            }
        }
    }
    tally
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map_or("auto".to_owned(), |(k, _)| k.to_owned())
}

/// Detects the primary non-Latin script language in `s`.
#[allow(clippy::single_range_in_vec_init)]
pub fn script_language(s: &str) -> Option<&'static str> {
    let has = |r: &[std::ops::RangeInclusive<u32>]| {
        s.chars()
            .any(|c| r.iter().any(|rng| rng.contains(&(c as u32))))
    };
    let table: &[(&[std::ops::RangeInclusive<u32>], &str)] = &[
        (
            &[
                0x3040..=0x309F,
                0x30A0..=0x30FF,
                0x31F0..=0x31FF,
                0xFF66..=0xFF9F,
            ],
            "ja",
        ),
        (&[0xAC00..=0xD7AF, 0x1100..=0x11FF, 0x3130..=0x318F], "ko"),
        (
            &[
                0x4E00..=0x9FFF,
                0x3400..=0x4DBF,
                0xF900..=0xFAFF,
                0x20000..=0x2A6DF,
            ],
            "zh",
        ),
        (&[0x0400..=0x04FF, 0x0500..=0x052F], "ru"),
        (&[0x0900..=0x097F], "hi"),
        (&[0x0600..=0x06FF, 0x0750..=0x077F], "ar"),
        (&[0x0E00..=0x0E7F], "th"),
        (&[0x0370..=0x03FF], "el"),
        (&[0x0590..=0x05FF], "he"),
        (&[0x0980..=0x09FF], "bn"),
        (&[0x0B80..=0x0BFF], "ta"),
        (&[0x0C00..=0x0C7F], "te"),
        (&[0x0D00..=0x0D7F], "ml"),
        (&[0x0C80..=0x0CFF], "kn"),
        (&[0x0A80..=0x0AFF], "gu"),
        (&[0x0A00..=0x0A7F], "pa"),
        (&[0x0D80..=0x0DFF], "si"),
        (&[0x1000..=0x109F], "my"),
        (&[0x10A0..=0x10FF], "ka"),
        (&[0x1780..=0x17FF], "km"),
        (&[0x0E80..=0x0EFF], "lo"),
    ];
    table.iter().find(|(r, _)| has(r)).map(|(_, l)| *l)
}

/// Returns true when `s` contains alphabetic characters outside Latin scripts.
pub fn non_latin(s: &str) -> bool {
    s.chars().any(|c| {
        c.is_alphabetic()
            && !matches!(
                c as u32,
                0..=0x024F | 0x1E00..=0x1EFF | 0x2C60..=0x2C7F | 0xA720..=0xA7FF | 0xFF21..=0xFF5A
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_scripts_and_non_latin() {
        assert!(!non_latin("Hello world"));
        assert!(!non_latin("Sơn Tùng M-TP"));
        assert!(non_latin("夜に駆ける"));
        assert!(non_latin("사랑해"));
        assert_eq!(script_language("夜に駆ける"), Some("ja"));
        assert_eq!(script_language("사랑해"), Some("ko"));
        assert_eq!(romanization_language(None, &["夜に駆ける"]), "ja");
    }

    #[test]
    fn parses_unison_rows() {
        let json = serde_json::json!({
            "lines": [
                { "translation": "Running into the night", "romanization": "Yoru ni kakeru", "needsTranslation": true },
                { "translation": "Hello", "needsTranslation": false }
            ]
        });
        let rows = parse_unison_rows(&json, 2).unwrap();
        assert_eq!(
            rows[0],
            (
                Some("Running into the night".to_owned()),
                Some("Yoru ni kakeru".to_owned())
            )
        );
        assert_eq!(rows[1], (None, None));
    }

    #[test]
    fn loads_cached_extras_without_network() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("cobham_translate_test_{nonce}"));
        fs::create_dir_all(&dir).unwrap();

        let expected = LyricsExtras {
            roman: vec![Some("Yoru ni kakeru".to_owned()), None],
            trans: vec![
                Some("Running into the night".to_owned()),
                Some("Again".to_owned()),
            ],
        };
        let cache_file = dir.join("vid123_vi.json");
        fs::write(&cache_file, serde_json::to_vec(&expected).unwrap()).unwrap();

        let http = reqwest::blocking::Client::new();
        let lines = vec!["夜に駆ける".to_owned(), "Again".to_owned()];
        let loaded = fetch_extras_in(&dir, &http, "vid123", &lines, "vi").unwrap();
        assert_eq!(loaded, expected);

        let _ = fs::remove_dir_all(&dir);
    }
}
