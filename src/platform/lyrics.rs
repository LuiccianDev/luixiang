//! LRCLIB synced lyrics client over WinRT HTTPS with strict allowlist and size ceiling.

use crate::modules::{validate_https_url, LyricLine};

use windows::core::HSTRING;
use windows::Foundation::Uri;
use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
use windows::Web::Http::{HttpClient, HttpCompletionOption};

pub const ALLOWED_LRCLIB_HOSTS: [&str; 1] = ["lrclib.net"];
pub const MAX_LYRICS_BODY_BYTES: usize = 256 * 1024;
const USER_AGENT: &str = "Luixiang/0.1.0 (Windows; WinRT)";
const READ_CHUNK_BYTES: u32 = 16 * 1024;

const STRIP_BRACKET_TAGS: [&str; 14] = [
    "official music video",
    "official lyric video",
    "official visualizer",
    "official video",
    "official audio",
    "music video",
    "lyric video",
    "lyrics",
    "audio",
    "visualizer",
    "hd",
    "4k",
    "mv",
    "m/v",
];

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

fn clean_artist(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let suffix = " - topic";
    let cleaned = if trimmed.len() > suffix.len()
        && trimmed[trimmed.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
    {
        trimmed[..trimmed.len() - suffix.len()].trim()
    } else {
        trimmed
    };
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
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

fn strip_one_trailing_tag<'a>(input: &'a str, open: char, close: char) -> Option<&'a str> {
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

pub fn clean_track_query(title: &str, artist: Option<&str>) -> (String, Option<String>) {
    let mut cleaned_artist = artist.and_then(clean_artist);
    let mut cleaned_title = strip_title_suffixes(title);

    if cleaned_artist.is_none() {
        if let Some((left, right)) = cleaned_title.split_once(" - ") {
            let candidate_artist = clean_artist(left);
            let candidate_title = strip_title_suffixes(right);
            if candidate_artist.is_some() && !candidate_title.is_empty() {
                cleaned_artist = candidate_artist;
                cleaned_title = candidate_title;
            }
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
        None => format!(
            "https://lrclib.net/api/search?q={}",
            percent_encode_query(&clean_title)
        ),
    }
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

pub fn parse_lrc_lines(lrc: &str) -> Vec<LyricLine> {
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
            lines.push(LyricLine {
                timestamp_ms,
                text: text.to_string(),
            });
        }
    }

    lines.sort_by_key(|line| line.timestamp_ms);
    lines
}

pub fn extract_synced_lyrics_from_json(
    body: &str,
    target_duration_secs: u32,
) -> Option<Vec<LyricLine>> {
    let root = parse_json(body)?;
    match &root {
        JsonValue::Object(_) => extract_entry_lyrics(&root),
        JsonValue::Array(items) => {
            let mut best: Option<(f64, Vec<LyricLine>)> = None;
            for item in items {
                let Some(lines) = extract_entry_lyrics(item) else {
                    continue;
                };
                if target_duration_secs == 0 {
                    return Some(lines);
                }
                let diff = item
                    .get("duration")
                    .and_then(JsonValue::as_f64)
                    .map(|d| (d - target_duration_secs as f64).abs())
                    .unwrap_or(f64::INFINITY);
                match &best {
                    None => best = Some((diff, lines)),
                    Some((best_diff, _)) if diff < *best_diff => best = Some((diff, lines)),
                    _ => {}
                }
            }
            best.map(|(_, lines)| lines)
        }
        _ => None,
    }
}

fn extract_entry_lyrics(obj: &JsonValue) -> Option<Vec<LyricLine>> {
    let raw = obj.get("syncedLyrics").and_then(JsonValue::as_str)?;
    let lines = parse_lrc_lines(raw);
    if lines.is_empty() {
        None
    } else {
        Some(lines)
    }
}

pub fn fetch_synced_lyrics(
    title: &str,
    artist: Option<&str>,
    duration_secs: u32,
) -> Result<Vec<LyricLine>, String> {
    let (clean_title, clean_artist) = clean_track_query(title, artist);
    if clean_title.is_empty() {
        return Ok(Vec::new());
    }

    let client = HttpClient::new().map_err(|e| format!("HTTP client init failed: {e}"))?;
    let headers = client
        .DefaultRequestHeaders()
        .map_err(|e| format!("HTTP header access failed: {e}"))?;
    let _ = headers.TryAppendWithoutValidation(&HSTRING::from("User-Agent"), &HSTRING::from(USER_AGENT));
    let _ = headers.TryAppendWithoutValidation(&HSTRING::from("Accept"), &HSTRING::from("application/json"));

    if clean_artist.is_some() && duration_secs > 0 {
        let get_url = build_lrclib_get_url(&clean_title, clean_artist.as_deref(), duration_secs);
        if let Ok((200, body)) = http_get_capped(&client, &get_url) {
            if let Some(lines) = extract_synced_lyrics_from_json(&body, duration_secs) {
                return Ok(lines);
            }
        }
    }

    let search_url = build_lrclib_search_url(&clean_title, clean_artist.as_deref());
    let (status, body) = http_get_capped(&client, &search_url)?;
    if status != 200 {
        return Ok(Vec::new());
    }
    Ok(extract_synced_lyrics_from_json(&body, duration_secs).unwrap_or_default())
}

fn http_get_capped(client: &HttpClient, url: &str) -> Result<(i32, String), String> {
    let validated_url = validate_https_url(url, &ALLOWED_LRCLIB_HOSTS)
        .map_err(|e| format!("LRCLIB URL validation failed: {e}"))?;
    let uri = Uri::CreateUri(&HSTRING::from(&validated_url))
        .map_err(|e| format!("Failed to parse LRCLIB URI: {e}"))?;

    let response = client
        .GetWithOptionAsync(&uri, HttpCompletionOption::ResponseHeadersRead)
        .map_err(|e| format!("LRCLIB request dispatch failed: {e}"))?
        .get()
        .map_err(|_| "Network request to LRCLIB failed.".to_string())?;

    let status_code = response.StatusCode().map(|s| s.0).unwrap_or(0);
    let Ok(content) = response.Content() else {
        return Ok((status_code, String::new()));
    };

    if let Ok(headers) = content.Headers() {
        if let Ok(len_ref) = headers.ContentLength() {
            if let Ok(len) = len_ref.Value() {
                if len as usize > MAX_LYRICS_BODY_BYTES {
                    return Err("LRCLIB response exceeded 256 KB size ceiling.".to_string());
                }
            }
        }
    }

    let stream = content
        .ReadAsInputStreamAsync()
        .map_err(|e| format!("Failed to open LRCLIB response stream: {e}"))?
        .get()
        .map_err(|e| format!("Failed to read LRCLIB response stream: {e}"))?;

    let mut collected = Vec::new();
    let chunk_buf =
        Buffer::Create(READ_CHUNK_BYTES).map_err(|e| format!("Buffer allocation failed: {e}"))?;

    loop {
        let read_buf = stream
            .ReadAsync(&chunk_buf, READ_CHUNK_BYTES, InputStreamOptions::Partial)
            .map_err(|e| format!("Stream read failed: {e}"))?
            .get()
            .map_err(|e| format!("Stream read failed: {e}"))?;

        let count = read_buf.Length().unwrap_or(0) as usize;
        if count == 0 {
            break;
        }
        if collected.len().saturating_add(count) > MAX_LYRICS_BODY_BYTES {
            return Err("LRCLIB response exceeded 256 KB size ceiling.".to_string());
        }

        let reader =
            DataReader::FromBuffer(&read_buf).map_err(|e| format!("DataReader init failed: {e}"))?;
        let mut chunk = vec![0u8; count];
        reader
            .ReadBytes(&mut chunk)
            .map_err(|e| format!("DataReader read failed: {e}"))?;
        collected.extend_from_slice(&chunk);
    }

    let body = String::from_utf8(collected)
        .map_err(|_| "LRCLIB response was not valid UTF-8.".to_string())?;
    Ok((status_code, body))
}

#[derive(Debug)]
enum JsonValue {
    Object(Vec<(String, JsonValue)>),
    Array(Vec<JsonValue>),
    String(String),
    Number(f64),
    Primitive,
}

impl JsonValue {
    fn get(&self, key: &str) -> Option<&JsonValue> {
        let Self::Object(entries) = self else {
            return None;
        };
        entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

fn parse_json(input: &str) -> Option<JsonValue> {
    let mut parser = JsonParser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    let val = parser.parse_value(0)?;
    parser.skip_ws();
    if parser.pos == parser.bytes.len() {
        Some(val)
    } else {
        None
    }
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\n' | b'\r' | b'\t') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self, depth: usize) -> Option<JsonValue> {
        if depth > 64 {
            return None;
        }
        self.skip_ws();
        match self.peek()? {
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b'"' => self.parse_string().map(JsonValue::String),
            b't' => self.consume_literal(b"true").map(|_| JsonValue::Primitive),
            b'f' => self.consume_literal(b"false").map(|_| JsonValue::Primitive),
            b'n' => self.consume_literal(b"null").map(|_| JsonValue::Primitive),
            b'-' | b'0'..=b'9' => self.parse_number().map(JsonValue::Number),
            _ => None,
        }
    }

    fn parse_object(&mut self, depth: usize) -> Option<JsonValue> {
        self.pos += 1;
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Some(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return None;
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(JsonValue::Object(entries));
                }
                _ => return None,
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Option<JsonValue> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Some(JsonValue::Array(items));
        }
        loop {
            let val = self.parse_value(depth)?;
            items.push(val);
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(JsonValue::Array(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.peek() != Some(b'"') {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            match b {
                b'"' => {
                    self.pos += 1;
                    return Some(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = *self.bytes.get(self.pos)?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                    return None;
                                }
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return None;
                                }
                                let combined = 0x10000
                                    + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                out.push(char::from_u32(combined)?);
                            } else {
                                out.push(char::from_u32(code as u32)?);
                            }
                        }
                        _ => return None,
                    }
                }
                0x00..=0x1F => return None,
                _ => {
                    let rest = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
                    let ch = rest.chars().next()?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
        None
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let slice = self.bytes.get(self.pos..self.pos + 4)?;
        let s = std::str::from_utf8(slice).ok()?;
        let val = u16::from_str_radix(s, 16).ok()?;
        self.pos += 4;
        Some(val)
    }

    fn consume_literal(&mut self, lit: &[u8]) -> Option<()> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Some(())
        } else {
            None
        }
    }

    fn parse_number(&mut self) -> Option<f64> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let mut saw_digit = false;
        while let Some(b'0'..=b'9') = self.peek() {
            saw_digit = true;
            self.pos += 1;
        }
        if !saw_digit {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            let mut frac = false;
            while let Some(b'0'..=b'9') = self.peek() {
                frac = true;
                self.pos += 1;
            }
            if !frac {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let mut exp = false;
            while let Some(b'0'..=b'9') = self.peek() {
                exp = true;
                self.pos += 1;
            }
            if !exp {
                return None;
            }
        }
        let slice = std::str::from_utf8(self.bytes.get(start..self.pos)?).ok()?;
        slice.parse::<f64>().ok()
    }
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
            clean_track_query("Get Lucky (Official Audio) [Lyrics]", Some("Daft Punk - Topic")),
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
            clean_track_query("Solo Instrumental (4K)", Some("   ")),
            ("Solo Instrumental".to_string(), None)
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
        assert!(validate_https_url(&get_url, &ALLOWED_LRCLIB_HOSTS).is_ok());

        let search_with_artist = build_lrclib_search_url("Paper Sky", Some("Lumen Coast"));
        assert_eq!(
            search_with_artist,
            "https://lrclib.net/api/search?track_name=Paper%20Sky&artist_name=Lumen%20Coast"
        );
        assert!(validate_https_url(&search_with_artist, &ALLOWED_LRCLIB_HOSTS).is_ok());

        let search_title_only = build_lrclib_search_url("Solo Song", None);
        assert_eq!(search_title_only, "https://lrclib.net/api/search?q=Solo%20Song");
        assert!(validate_https_url(&search_title_only, &ALLOWED_LRCLIB_HOSTS).is_ok());

        assert!(validate_https_url("https://evil.example/api/get", &ALLOWED_LRCLIB_HOSTS).is_err());
        assert!(validate_https_url("http://lrclib.net/api/get", &ALLOWED_LRCLIB_HOSTS).is_err());
    }

    #[test]
    fn parse_lrc_lines_handles_multi_tags_metadata_empty_lines_and_sorting() {
        let lrc = "\
[ar:Lumen Coast]
[ti:Paper Sky]
[00:40.500]Late line
[00:10.25][00:30.05]Chorus line
[00:15.00]
[00:05.5]First line
";
        let lines = parse_lrc_lines(lrc);
        assert_eq!(
            lines,
            vec![
                LyricLine {
                    timestamp_ms: 5_500,
                    text: "First line".to_string(),
                },
                LyricLine {
                    timestamp_ms: 10_250,
                    text: "Chorus line".to_string(),
                },
                LyricLine {
                    timestamp_ms: 30_050,
                    text: "Chorus line".to_string(),
                },
                LyricLine {
                    timestamp_ms: 40_500,
                    text: "Late line".to_string(),
                },
            ]
        );
    }

    #[test]
    fn extract_synced_lyrics_handles_get_object_and_search_array_duration_preference() {
        let get_json = r#"{"id":1,"duration":256.0,"syncedLyrics":"[00:12.00]Hello\n[00:24.50]World"}"#;
        let get_lines = extract_synced_lyrics_from_json(get_json, 256).expect("object should parse");
        assert_eq!(get_lines.len(), 2);
        assert_eq!(get_lines[0].text, "Hello");
        assert_eq!(get_lines[1].timestamp_ms, 24_500);

        let search_json = r#"[
            {"id":1,"duration":180,"syncedLyrics":null},
            {"id":2,"duration":320.0,"syncedLyrics":"[00:01.00]Wrong version"},
            {"id":3,"duration":254.0,"syncedLyrics":"[00:02.00]Closest match"}
        ]"#;
        let best = extract_synced_lyrics_from_json(search_json, 256).expect("array should pick closest");
        assert_eq!(best.len(), 1);
        assert_eq!(best[0].text, "Closest match");

        let no_synced = r#"[{"id":1,"duration":200,"syncedLyrics":null,"plainLyrics":"plain only"}]"#;
        assert!(extract_synced_lyrics_from_json(no_synced, 200).is_none());
        assert!(extract_synced_lyrics_from_json("{invalid", 200).is_none());
    }
}
