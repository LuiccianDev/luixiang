//! Hardened LRCLIB synced lyrics client over HTTPS (`rustls-tls`) with strict host allowlist,
//! redirect rejection, size ceiling, UTF-8-safe query cleanup, and LRC timestamp parser.

use std::io::Read;
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const ALLOWED_LRCLIB_HOSTS: [&str; 1] = ["lrclib.net"];
pub const MAX_LYRICS_BODY_BYTES: usize = 256 * 1024;
const USER_AGENT: &str = "LuixiangDesktopNotch/0.1.0 (Windows)";
const LYRICS_REQUEST_TIMEOUT: Duration = Duration::from_secs(7);

const STRIP_BRACKET_TAGS: [&str; 21] = [
    "official music video",
    "official lyric video",
    "official visualizer",
    "official video",
    "official audio",
    "music video",
    "lyric video",
    "video oficial",
    "audio oficial",
    "lyrics",
    "lyric",
    "letra",
    "audio",
    "en vivo",
    "live",
    "visualizer",
    "remastered",
    "hd",
    "4k",
    "mv",
    "m/v",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLineDto {
    pub timestamp_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricsLookupResult {
    pub lines: Vec<LyricLineDto>,
    pub is_synced: bool,
}

pub fn percent_encode_query(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~');
        if unreserved {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        }
    }
    out
}

pub fn validate_https_allowlist_url(url: &str, allowed_hosts: &[&str]) -> Result<String, String> {
    let trimmed = url.trim();
    let rest = trimmed
        .strip_prefix("https://")
        .ok_or_else(|| "Only HTTPS URLs are permitted".to_string())?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err("Invalid HTTPS authority".to_string());
    }
    let host = authority
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if allowed_hosts.iter().any(|allowed| host == *allowed) {
        Ok(trimmed.to_string())
    } else {
        Err(format!("Host '{host}' is not on the LRCLIB allowlist"))
    }
}

fn clean_artist(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let suffix = " - topic";
    let cleaned = match trimmed.len().checked_sub(suffix.len()) {
        Some(prefix_len)
            if prefix_len > 0
                && trimmed.is_char_boundary(prefix_len)
                && trimmed[prefix_len..].eq_ignore_ascii_case(suffix) =>
        {
            trimmed[..prefix_len].trim()
        }
        _ => trimmed,
    };
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
    }
}

fn strip_one_trailing_tag(input: &str, open: char, close: char) -> Option<&str> {
    if !input.ends_with(close) {
        return None;
    }
    let open_idx = input.rfind(open)?;
    let inner = input[open_idx + open.len_utf8()..input.len() - close.len_utf8()].trim();
    let matches_noise = STRIP_BRACKET_TAGS
        .iter()
        .any(|tag| inner.eq_ignore_ascii_case(tag));
    if matches_noise {
        Some(&input[..open_idx])
    } else {
        None
    }
}

fn strip_title_suffixes(raw: &str) -> String {
    let mut s = raw.trim();
    if let Some((left, _)) = s.split_once('|') {
        let left_trimmed = left.trim();
        if !left_trimmed.is_empty() {
            s = left_trimmed;
        }
    }

    loop {
        let trimmed = s.trim_end();
        let next = strip_one_trailing_tag(trimmed, '(', ')')
            .or_else(|| strip_one_trailing_tag(trimmed, '[', ']'));
        match next {
            Some(shorter) if !shorter.trim().is_empty() => s = shorter.trim_end(),
            _ => return trimmed.to_string(),
        }
    }
}

pub fn split_embedded_artist_title(title: &str) -> Option<(String, String)> {
    let cleaned = strip_title_suffixes(title);
    for sep in [" - ", " – ", " — "] {
        if let Some((left, right)) = cleaned.split_once(sep) {
            let candidate_artist = clean_artist(left)?;
            let candidate_title = strip_title_suffixes(right);
            if !candidate_title.is_empty() {
                return Some((candidate_title, candidate_artist));
            }
        }
    }
    None
}

pub fn clean_track_query(title: &str, artist: Option<&str>) -> (String, Option<String>) {
    let mut cleaned_artist = artist.and_then(clean_artist);
    let mut cleaned_title = strip_title_suffixes(title);

    if cleaned_artist.is_none() {
        if let Some((embedded_title, embedded_artist)) = split_embedded_artist_title(&cleaned_title)
        {
            cleaned_artist = Some(embedded_artist);
            cleaned_title = embedded_title;
        }
    }

    (cleaned_title, cleaned_artist)
}

pub fn build_lrclib_get_url(title: &str, artist: Option<&str>, duration_secs: u32) -> String {
    let (clean_title, clean_artist) = clean_track_query(title, artist);
    let mut url = format!(
        "https://lrclib.net/api/get?track_name={}",
        percent_encode_query(&clean_title)
    );
    if let Some(a) = clean_artist {
        url.push_str("&artist_name=");
        url.push_str(&percent_encode_query(&a));
    }
    if duration_secs > 0 {
        url.push_str(&format!("&duration={duration_secs}"));
    }
    url
}

pub fn build_lrclib_search_url(title: &str, artist: Option<&str>) -> String {
    let (clean_title, clean_artist) = clean_track_query(title, artist);
    match clean_artist {
        Some(a) => format!(
            "https://lrclib.net/api/search?track_name={}&artist_name={}",
            percent_encode_query(&clean_title),
            percent_encode_query(&a)
        ),
        None => build_lrclib_q_search_url(&clean_title),
    }
}

pub fn build_lrclib_q_search_url(query: &str) -> String {
    let clean_query = strip_title_suffixes(query);
    format!(
        "https://lrclib.net/api/search?q={}",
        percent_encode_query(&clean_query)
    )
}

fn parse_lrc_timestamp_ms(tag: &str) -> Option<u64> {
    let (min_str, rest) = tag.split_once(':')?;
    if min_str.is_empty() || !min_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let minutes: u64 = min_str.parse().ok()?;

    let (sec_str, frac_opt) = match rest.split_once(['.', ':']) {
        Some((s, f)) => (s, Some(f)),
        None => (rest, None),
    };
    if sec_str.is_empty() || sec_str.len() > 2 || !sec_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds: u64 = sec_str.parse().ok()?;

    let millis: u64 = match frac_opt {
        None => 0,
        Some(frac) => {
            if frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let bytes = frac.as_bytes();
            match bytes.len() {
                1 => (bytes[0] - b'0') as u64 * 100,
                2 => ((bytes[0] - b'0') as u64 * 10 + (bytes[1] - b'0') as u64) * 10,
                _ => {
                    (bytes[0] - b'0') as u64 * 100
                        + (bytes[1] - b'0') as u64 * 10
                        + (bytes[2] - b'0') as u64
                }
            }
        }
    };

    minutes
        .checked_mul(60_000)?
        .checked_add(seconds.checked_mul(1_000)?)?
        .checked_add(millis)
}

pub fn parse_lrc_lines(lrc: &str) -> Vec<LyricLineDto> {
    let mut lines = Vec::new();
    for raw_line in lrc.lines() {
        let mut rest = raw_line.trim();
        let mut timestamps = Vec::new();

        while let Some(after_open) = rest.strip_prefix('[') {
            let Some(close_idx) = after_open.find(']') else {
                break;
            };
            let tag = &after_open[..close_idx];
            if let Some(ms) = parse_lrc_timestamp_ms(tag) {
                timestamps.push(ms);
                rest = &after_open[close_idx + 1..];
            } else {
                break;
            }
        }

        if timestamps.is_empty() {
            continue;
        }
        let text = rest.trim();
        if text.is_empty() {
            continue;
        }
        for timestamp_ms in timestamps {
            lines.push(LyricLineDto {
                timestamp_ms,
                text: text.to_string(),
            });
        }
    }

    lines.sort_by_key(|line| line.timestamp_ms);
    lines
}

pub fn active_lyric_index(
    lines: &[LyricLineDto],
    position_secs: u32,
    is_synced: bool,
) -> Option<usize> {
    if lines.is_empty() {
        return None;
    }
    if !is_synced {
        return Some(0);
    }
    let pos_ms = (position_secs as u64).saturating_mul(1_000);
    let mut active = 0usize;
    for (idx, line) in lines.iter().enumerate() {
        if line.timestamp_ms <= pos_ms {
            active = idx;
        } else {
            break;
        }
    }
    Some(active)
}

#[derive(Debug, Deserialize)]
struct LrcLibEntry {
    duration: Option<f64>,
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
}

fn extract_synced_entry(entry: &LrcLibEntry) -> Option<Vec<LyricLineDto>> {
    let raw = entry.synced_lyrics.as_deref()?;
    let lines = parse_lrc_lines(raw);
    if lines.is_empty() {
        None
    } else {
        Some(lines)
    }
}

fn extract_plain_entry(entry: &LrcLibEntry) -> Option<Vec<LyricLineDto>> {
    let raw = entry.plain_lyrics.as_deref()?;
    let lines: Vec<LyricLineDto> = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(200)
        .map(|text| LyricLineDto {
            timestamp_ms: 0,
            text: text.to_string(),
        })
        .collect();
    if lines.is_empty() {
        None
    } else {
        Some(lines)
    }
}

pub fn extract_lyrics_from_json(
    body: &str,
    target_duration_secs: u32,
) -> Option<LyricsLookupResult> {
    let val: serde_json::Value = serde_json::from_str(body).ok()?;
    if val.is_object() {
        let entry: LrcLibEntry = serde_json::from_value(val).ok()?;
        if let Some(lines) = extract_synced_entry(&entry) {
            return Some(LyricsLookupResult {
                lines,
                is_synced: true,
            });
        }
        return extract_plain_entry(&entry).map(|lines| LyricsLookupResult {
            lines,
            is_synced: false,
        });
    }

    if val.is_array() {
        let items: Vec<LrcLibEntry> = serde_json::from_value(val).ok()?;
        let mut best_synced: Option<(f64, Vec<LyricLineDto>)> = None;
        let mut best_plain: Option<(f64, Vec<LyricLineDto>)> = None;

        for item in &items {
            let diff = if target_duration_secs == 0 {
                0.0
            } else {
                item.duration
                    .map(|d| (d - target_duration_secs as f64).abs())
                    .unwrap_or(f64::INFINITY)
            };

            if let Some(lines) = extract_synced_entry(item) {
                if target_duration_secs == 0 {
                    return Some(LyricsLookupResult {
                        lines,
                        is_synced: true,
                    });
                }
                match &best_synced {
                    None => best_synced = Some((diff, lines)),
                    Some((best_diff, _)) if diff < *best_diff => best_synced = Some((diff, lines)),
                    _ => {}
                }
            } else if let Some(lines) = extract_plain_entry(item) {
                match &best_plain {
                    None => best_plain = Some((diff, lines)),
                    Some((best_diff, _)) if diff < *best_diff => best_plain = Some((diff, lines)),
                    _ => {}
                }
            }
        }

        if let Some((_, lines)) = best_synced {
            return Some(LyricsLookupResult {
                lines,
                is_synced: true,
            });
        }
        if let Some((_, lines)) = best_plain {
            return Some(LyricsLookupResult {
                lines,
                is_synced: false,
            });
        }
    }

    None
}

fn http_get_lrclib_capped(
    client: &reqwest::blocking::Client,
    url: &str,
) -> Result<(u16, String), String> {
    let validated = validate_https_allowlist_url(url, &ALLOWED_LRCLIB_HOSTS)?;
    let resp = client
        .get(&validated)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .map_err(|e| format!("LRCLIB HTTP request failed: {e}"))?;

    let status = resp.status().as_u16();
    if (300..400).contains(&status) {
        return Err(format!("LRCLIB redirect rejected (HTTP {status})"));
    }
    if let Some(len) = resp.content_length() {
        if len > MAX_LYRICS_BODY_BYTES as u64 {
            return Err("LRCLIB response exceeded size ceiling".to_string());
        }
    }

    let mut limited = resp.take((MAX_LYRICS_BODY_BYTES as u64) + 1);
    let mut buf = Vec::new();
    limited
        .read_to_end(&mut buf)
        .map_err(|e| format!("Failed to read LRCLIB response: {e}"))?;
    if buf.len() > MAX_LYRICS_BODY_BYTES {
        return Err("LRCLIB response exceeded size ceiling".to_string());
    }
    let body =
        String::from_utf8(buf).map_err(|_| "LRCLIB response was not valid UTF-8".to_string())?;
    Ok((status, body))
}

fn try_fetch_lrclib_url(
    client: &reqwest::blocking::Client,
    url: &str,
    duration_secs: u32,
    any_http_ok: &mut bool,
    last_err: &mut Option<String>,
    best_plain: &mut Option<LyricsLookupResult>,
) -> Option<LyricsLookupResult> {
    match http_get_lrclib_capped(client, url) {
        Ok((200, body)) => {
            *any_http_ok = true;
            if let Some(result) = extract_lyrics_from_json(&body, duration_secs) {
                if result.is_synced {
                    return Some(result);
                }
                if best_plain.is_none() {
                    *best_plain = Some(result);
                }
            }
        }
        Ok((_status, _body)) => {
            *any_http_ok = true;
        }
        Err(err) => {
            *last_err = Some(err);
        }
    }
    None
}

pub fn fetch_synced_lyrics(
    title: &str,
    artist: Option<&str>,
    duration_secs: u32,
) -> Result<LyricsLookupResult, String> {
    let (clean_title, clean_artist) = clean_track_query(title, artist);
    if clean_title.is_empty() {
        return Ok(LyricsLookupResult {
            lines: Vec::new(),
            is_synced: false,
        });
    }

    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(LYRICS_REQUEST_TIMEOUT)
        .build()
        .map_err(|e| format!("Failed to build hardened HTTP client: {e}"))?;

    let mut candidate_urls: Vec<String> = Vec::with_capacity(5);
    if clean_artist.is_some() && duration_secs > 0 {
        candidate_urls.push(build_lrclib_get_url(
            &clean_title,
            clean_artist.as_deref(),
            duration_secs,
        ));
    }
    candidate_urls.push(build_lrclib_search_url(
        &clean_title,
        clean_artist.as_deref(),
    ));

    let embedded = split_embedded_artist_title(&clean_title);
    if let Some((ref emb_title, ref emb_artist)) = embedded {
        if emb_title != &clean_title || clean_artist.as_deref() != Some(emb_artist.as_str()) {
            if duration_secs > 0 {
                candidate_urls.push(build_lrclib_get_url(
                    emb_title,
                    Some(emb_artist.as_str()),
                    duration_secs,
                ));
            }
            candidate_urls.push(build_lrclib_search_url(
                emb_title,
                Some(emb_artist.as_str()),
            ));
        }
    }

    let q_target = embedded
        .as_ref()
        .map(|(emb_title, _)| emb_title.as_str())
        .unwrap_or(clean_title.as_str());
    let q_url = build_lrclib_q_search_url(q_target);
    if !candidate_urls.contains(&q_url) {
        candidate_urls.push(q_url);
    }

    let mut any_http_ok = false;
    let mut last_err: Option<String> = None;
    let mut best_plain: Option<LyricsLookupResult> = None;

    for url in &candidate_urls {
        if let Some(synced) = try_fetch_lrclib_url(
            &client,
            url,
            duration_secs,
            &mut any_http_ok,
            &mut last_err,
            &mut best_plain,
        ) {
            return Ok(synced);
        }
    }

    if let Some(plain) = best_plain {
        return Ok(plain);
    }
    if any_http_ok {
        return Ok(LyricsLookupResult {
            lines: Vec::new(),
            is_synced: false,
        });
    }
    Err(last_err.unwrap_or_else(|| "LRCLIB request failed".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_encode_query_encodes_spaces_symbols_and_utf8() {
        assert_eq!(percent_encode_query("Paper Sky"), "Paper%20Sky");
        assert_eq!(percent_encode_query("a-b.c_d~e"), "a-b.c_d~e");
        assert_eq!(percent_encode_query("Rock & Roll?"), "Rock%20%26%20Roll%3F");
        assert_eq!(percent_encode_query("Canción"), "Canci%C3%B3n");
    }

    #[test]
    fn clean_track_query_strips_media_noise_and_splits_dash_titles() {
        assert_eq!(
            clean_track_query(
                "Get Lucky (Official Audio) [Lyrics]",
                Some("Daft Punk - Topic")
            ),
            ("Get Lucky".to_string(), Some("Daft Punk".to_string()))
        );
        assert_eq!(
            clean_track_query("Daft Punk - Instant Crush (Official Video)", None),
            ("Instant Crush".to_string(), Some("Daft Punk".to_string()))
        );
        assert_eq!(
            clean_track_query("Midnight City | Official Music Video", Some("M83")),
            ("Midnight City".to_string(), Some("M83".to_string()))
        );
        assert_eq!(
            clean_track_query("좋은 날", Some("아이유 - Topic")),
            ("좋은 날".to_string(), Some("아이유".to_string()))
        );
    }

    #[test]
    fn youtube_embedded_artist_title_and_q_fallback_urls_stay_on_allowlist() {
        let (clean_title, clean_artist) = clean_track_query(
            "Daft Punk - Instant Crush (Video Oficial) [Letra]",
            Some("DaftPunkVEVO"),
        );
        assert_eq!(clean_title, "Daft Punk - Instant Crush");
        assert_eq!(clean_artist.as_deref(), Some("DaftPunkVEVO"));

        let embedded = split_embedded_artist_title(&clean_title).expect("embedded artist/title");
        assert_eq!(
            embedded,
            ("Instant Crush".to_string(), "Daft Punk".to_string())
        );

        let emb_search = build_lrclib_search_url(&embedded.0, Some(&embedded.1));
        assert_eq!(
            emb_search,
            "https://lrclib.net/api/search?track_name=Instant%20Crush&artist_name=Daft%20Punk"
        );
        assert!(validate_https_allowlist_url(&emb_search, &ALLOWED_LRCLIB_HOSTS).is_ok());

        let q_url = build_lrclib_q_search_url(&embedded.0);
        assert_eq!(q_url, "https://lrclib.net/api/search?q=Instant%20Crush");
        assert!(validate_https_allowlist_url(&q_url, &ALLOWED_LRCLIB_HOSTS).is_ok());

        let en_dash = split_embedded_artist_title("Billie Eilish – BIRDS OF A FEATHER (Live)")
            .expect("en-dash split");
        assert_eq!(
            en_dash,
            (
                "BIRDS OF A FEATHER".to_string(),
                "Billie Eilish".to_string()
            )
        );
    }

    #[test]
    fn lrclib_urls_pass_strict_https_allowlist() {
        let get_url = build_lrclib_get_url(
            "Instant Crush (Official Video)",
            Some("Daft Punk - Topic"),
            337,
        );
        assert_eq!(
            get_url,
            "https://lrclib.net/api/get?track_name=Instant%20Crush&artist_name=Daft%20Punk&duration=337"
        );
        assert!(validate_https_allowlist_url(&get_url, &ALLOWED_LRCLIB_HOSTS).is_ok());

        assert!(validate_https_allowlist_url(
            "https://evil.example/api/get",
            &ALLOWED_LRCLIB_HOSTS
        )
        .is_err());
        assert!(
            validate_https_allowlist_url("http://lrclib.net/api/get", &ALLOWED_LRCLIB_HOSTS)
                .is_err()
        );
    }

    #[test]
    fn parse_lrc_lines_and_active_index_match_playback_position() {
        let lrc = "\
[ar:Lumen Coast]
[00:40.500]Late line
[00:10.25][00:30.05]Chorus line
[00:15.00]
[00:05.5]First line
";
        let lines = parse_lrc_lines(lrc);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].timestamp_ms, 5_500);
        assert_eq!(lines[1].timestamp_ms, 10_250);
        assert_eq!(lines[2].timestamp_ms, 30_050);
        assert_eq!(lines[3].timestamp_ms, 40_500);

        assert_eq!(active_lyric_index(&lines, 4, true), Some(0));
        assert_eq!(active_lyric_index(&lines, 11, true), Some(1));
        assert_eq!(active_lyric_index(&lines, 35, true), Some(2));
        assert_eq!(active_lyric_index(&lines, 50, true), Some(3));
    }

    #[test]
    fn extract_lyrics_prefers_closest_synced_and_falls_back_to_plain() {
        let search_json = r#"[
            {"duration":180,"syncedLyrics":null,"plainLyrics":"Plain A"},
            {"duration":320.0,"syncedLyrics":"[00:01.00]Wrong version"},
            {"duration":254.0,"syncedLyrics":"[00:02.00]Closest match"}
        ]"#;
        let best = extract_lyrics_from_json(search_json, 256).expect("synced match");
        assert!(best.is_synced);
        assert_eq!(best.lines[0].text, "Closest match");

        let plain_only = r#"[{"duration":200,"syncedLyrics":null,"plainLyrics":"Line 1\nLine 2"}]"#;
        let fallback = extract_lyrics_from_json(plain_only, 200).expect("plain fallback");
        assert!(!fallback.is_synced);
        assert_eq!(fallback.lines.len(), 2);
    }
}
