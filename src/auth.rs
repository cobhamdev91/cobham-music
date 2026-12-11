//! Browser session import for YouTube Music sign-in.
//!
//! Uses `yt-dlp --cookies-from-browser` to read cookies from a browser the user
//! explicitly picks into a private `0600` temporary file, extracts only
//! YouTube Music cookies, and removes the temporary file immediately.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::AuthError;

/// A browser choice presented in the Sign-in dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowserOption {
    pub label: String,
    /// Value passed to `yt-dlp --cookies-from-browser <spec>`.
    pub spec: String,
    /// True if a profile directory was found on this machine.
    pub detected: bool,
}

/// Detects browsers installed on this machine across Linux, macOS and Windows,
/// putting detected ones first.
pub fn detect_browsers() -> Vec<BrowserOption> {
    let home = directories::UserDirs::new().map(|u| u.home_dir().to_path_buf());
    let config_dir = directories::BaseDirs::new().map(|b| b.config_dir().to_path_buf());
    let data_local = directories::BaseDirs::new().map(|b| b.data_local_dir().to_path_buf());

    let mut options = Vec::new();
    let mut push = |label: &str, spec: String, detected: bool| {
        options.push(BrowserOption {
            label: label.to_owned(),
            spec,
            detected,
        });
    };

    #[cfg(target_os = "macos")]
    {
        let app_sup = home.as_ref().map(|h| h.join("Library/Application Support"));
        let has = |rel: &str| app_sup.as_ref().is_some_and(|b| b.join(rel).is_dir());
        push("Safari", "safari".into(), true);
        push("Firefox", "firefox".into(), has("Firefox"));
        push("Google Chrome", "chrome".into(), has("Google/Chrome"));
        push("Brave", "brave".into(), has("BraveSoftware/Brave-Browser"));
        push("Microsoft Edge", "edge".into(), has("Microsoft Edge"));
        push("Vivaldi", "vivaldi".into(), has("Vivaldi"));
        push("Chromium", "chromium".into(), has("Chromium"));
    }

    #[cfg(target_os = "windows")]
    {
        let has_local = |rel: &str| data_local.as_ref().is_some_and(|b| b.join(rel).is_dir());
        let has_roam = |rel: &str| config_dir.as_ref().is_some_and(|b| b.join(rel).is_dir());
        push("Firefox", "firefox".into(), has_roam("Mozilla/Firefox"));
        if let Some(ref local) = data_local {
            let coccoc = local.join("CocCoc/Browser/User Data");
            if coccoc.is_dir() {
                push("Cốc Cốc", format!("chrome:{}", coccoc.display()), true);
            }
        }
        push(
            "Google Chrome",
            "chrome".into(),
            has_local("Google/Chrome/User Data"),
        );
        push(
            "Microsoft Edge",
            "edge".into(),
            has_local("Microsoft/Edge/User Data"),
        );
        push(
            "Brave",
            "brave".into(),
            has_local("BraveSoftware/Brave-Browser/User Data"),
        );
        push("Vivaldi", "vivaldi".into(), has_local("Vivaldi/User Data"));
        push(
            "Chromium",
            "chromium".into(),
            has_local("Chromium/User Data"),
        );
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = data_local;
        let firefox_found = home
            .as_ref()
            .is_some_and(|h| h.join(".mozilla/firefox").is_dir())
            || config_dir
                .as_ref()
                .is_some_and(|c| c.join("mozilla/firefox").is_dir());
        push("Firefox", "firefox".into(), firefox_found);

        if let Some(cfg) = &config_dir {
            let coccoc = cfg.join("coccoc-browser");
            if coccoc.is_dir() {
                push("Cốc Cốc", format!("chrome:{}", coccoc.display()), true);
            }
            push(
                "Brave",
                "brave".into(),
                cfg.join("BraveSoftware/Brave-Browser").is_dir(),
            );
            push(
                "Google Chrome",
                "chrome".into(),
                cfg.join("google-chrome").is_dir(),
            );
            push("Chromium", "chromium".into(), cfg.join("chromium").is_dir());
            push(
                "Microsoft Edge",
                "edge".into(),
                cfg.join("microsoft-edge").is_dir(),
            );
            push("Vivaldi", "vivaldi".into(), cfg.join("vivaldi").is_dir());
        } else {
            push("Brave", "brave".into(), false);
            push("Google Chrome", "chrome".into(), false);
            push("Chromium", "chromium".into(), false);
            push("Microsoft Edge", "edge".into(), false);
        }
    }

    // Put detected browsers first while preserving relative order.
    options.sort_by_key(|b| !b.detected);
    options
}

/// Validates that a browser spec contains no whitespace or control characters.
pub fn is_valid_browser_spec(spec: &str) -> bool {
    !spec.is_empty()
        && spec.len() <= 256
        && !spec.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Reports whether a `Cookie` header contains a Google YouTube session cookie.
pub fn has_sapisid(cookie: &str) -> bool {
    cookie.split(';').any(|part| {
        part.trim()
            .split_once('=')
            .is_some_and(|(k, v)| matches!(k, "SAPISID" | "__Secure-3PAPISID") && !v.is_empty())
    })
}

/// Extracts only non-expired YouTube / YouTube Music cookies from a Netscape
/// `cookies.txt` file and formats them as an HTTP `Cookie` header.
pub fn parse_netscape_youtube_cookies(text: &str, now_secs: u64) -> String {
    // Store `(priority, value)` so `music.youtube.com` overrides `.youtube.com`.
    let mut cookies: BTreeMap<String, (u8, String)> = BTreeMap::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let line = if let Some(rest) = line.strip_prefix("#HttpOnly_") {
            rest
        } else if line.starts_with('#') {
            continue;
        } else {
            line
        };

        let mut cols = line.split('\t');
        let (
            Some(domain),
            Some(_flag),
            Some(_path),
            Some(_secure),
            Some(exp),
            Some(name),
            Some(val),
        ) = (
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
            cols.next(),
        )
        else {
            continue;
        };

        let domain_lc = domain.to_ascii_lowercase();
        let priority = match domain_lc.as_str() {
            "music.youtube.com" | ".music.youtube.com" => 2,
            ".youtube.com" | "youtube.com" => 1,
            _ => continue,
        };

        if let Ok(expires) = exp.parse::<u64>()
            && expires > 0
            && expires < now_secs
        {
            continue;
        }
        if name.is_empty() || val.is_empty() {
            continue;
        }

        let replace = cookies
            .get(name)
            .is_none_or(|(prev_prio, _)| priority >= *prev_prio);
        if replace {
            cookies.insert(name.to_owned(), (priority, val.to_owned()));
        }
    }

    cookies
        .into_iter()
        .map(|(k, (_, v))| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn create_private_temp_file() -> Result<TempFileGuard, AuthError> {
    let dir = directories::ProjectDirs::from("", "", "cobham-music")
        .map(|d| d.cache_dir().to_path_buf())
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&dir).map_err(|e| AuthError::Io(e.to_string()))?;

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let path = dir.join(format!("import-{}-{stamp}.cookies", std::process::id()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.open(&path).map_err(|e| AuthError::Io(e.to_string()))?;
    Ok(TempFileGuard(path))
}

fn read_cookie_file(path: &Path) -> Result<String, AuthError> {
    let raw = std::fs::read_to_string(path).map_err(|e| AuthError::Io(e.to_string()))?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let header = parse_netscape_youtube_cookies(&raw, now);
    if !has_sapisid(&header) {
        return Err(AuthError::NoYoutubeSession);
    }
    Ok(header)
}

/// Imports a YouTube Music session cookie from the selected browser via `yt-dlp`.
pub fn import_from_browser(spec: &str) -> Result<String, AuthError> {
    if !is_valid_browser_spec(spec) {
        return Err(AuthError::InvalidBrowserSpec);
    }
    let tmp = create_private_temp_file()?;

    // Run a lightweight simulate call so yt-dlp extracts browser cookies and
    // flushes them to `--cookies` on exit without downloading media.
    let out = match Command::new("yt-dlp")
        .args(["--cookies-from-browser", spec, "--cookies"])
        .arg(&tmp.0)
        .args([
            "--skip-download",
            "--no-playlist",
            "--no-warnings",
            "--simulate",
            "--",
            "https://music.youtube.com/watch?v=L9igl6Q7LM4",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(AuthError::YtdlpNotFound);
        }
        Err(e) => return Err(AuthError::ExportFailed(e.to_string())),
    };

    // Even if yt-dlp printed a warning or exited non-zero on the video check,
    // it may still have saved valid cookies; try reading first.
    if let Ok(cookie) = read_cookie_file(&tmp.0) {
        return Ok(cookie);
    }

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let last = stderr
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("unknown error");
        return Err(AuthError::ExportFailed(last.to_owned()));
    }
    Err(AuthError::NoYoutubeSession)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_active_youtube_cookies_and_prefers_music_subdomain() {
        let jar = "\
# Netscape HTTP Cookie File
.example.com\tTRUE\t/\tTRUE\t9999999999\tSECRET\tshould_not_leak
.youtube.com\tTRUE\t/\tTRUE\t9999999999\tSAPISID\troot_sid
#HttpOnly_.youtube.com\tTRUE\t/\tTRUE\t9999999999\t__Secure-3PAPISID\thttp_only_sid
music.youtube.com\tFALSE\t/\tTRUE\t9999999999\tSAPISID\tmusic_sid
.youtube.com\tTRUE\t/\tTRUE\t100\tEXPIRED\told_val
";
        let header = parse_netscape_youtube_cookies(jar, 1_000);
        assert!(!header.contains("should_not_leak"));
        assert!(!header.contains("EXPIRED"));
        assert!(header.contains("SAPISID=music_sid"));
        assert!(header.contains("__Secure-3PAPISID=http_only_sid"));
        assert!(has_sapisid(&header));
    }

    #[test]
    fn browser_spec_validation_rejects_spaces_and_control_chars() {
        assert!(is_valid_browser_spec("firefox"));
        assert!(is_valid_browser_spec(
            "chrome:/home/user/.config/coccoc-browser"
        ));
        assert!(!is_valid_browser_spec(""));
        assert!(!is_valid_browser_spec("firefox --exec bad"));
        assert!(!is_valid_browser_spec("brave\n"));
    }
}
