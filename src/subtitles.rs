use encoding_rs::{UTF_16BE, UTF_16LE, WINDOWS_1254};
use std::path::Path;

use crate::security::verify_subtitle_file;

/// Reads an `.srt` or `.vtt` subtitle safely, decodes UTF-8 (with Turkish Windows-1254 fallback),
/// converts SRT timestamps to WebVTT format, and strips all unsafe HTML/script tags.
pub fn load_sanitized_vtt(path: &Path) -> Result<String, String> {
    verify_subtitle_file(path).map_err(|e| e.to_string())?;
    let bytes = std::fs::read(path).map_err(|e| format!("read error: {e}"))?;

    let text = decode_subtitle_bytes(&bytes);
    Ok(convert_and_sanitize_to_vtt(&text))
}

fn decode_subtitle_bytes(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let (decoded, _, _) = UTF_16LE.decode(rest);
        return decoded.into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let (decoded, _, _) = UTF_16BE.decode(rest);
        return decoded.into_owned();
    }
    let slice = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if let Ok(utf8) = std::str::from_utf8(slice) {
        return utf8.to_string();
    }
    let (decoded, _, _) = WINDOWS_1254.decode(slice);
    decoded.into_owned()
}

pub fn convert_and_sanitize_to_vtt(raw: &str) -> String {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = normalized.lines().peekable();

    // Skip optional existing WEBVTT header line so we always emit a clean single header.
    if let Some(first) = lines.peek() {
        if first.trim_start().starts_with("WEBVTT") {
            lines.next();
        }
    }

    let mut out = String::from("WEBVTT\n\n");
    let mut in_style_or_script = false;

    while let Some(line) = lines.next() {
        let trimmed = line.trim();

        // Skip dangerous script/style blocks completely (even multiline).
        let lower = trimmed.to_ascii_lowercase();
        if lower.contains("<script") || lower.contains("<style") {
            in_style_or_script = !(lower.contains("</script>") || lower.contains("</style>"));
            let sanitized = sanitize_cue_line(line);
            if !sanitized.trim().is_empty() {
                out.push_str(&sanitized);
                out.push('\n');
            }
            continue;
        }
        if in_style_or_script {
            if lower.contains("</script>") || lower.contains("</style>") {
                in_style_or_script = false;
            }
            continue;
        }

        // Convert SRT timestamp lines: `00:01:02,345 --> 00:01:05,678`
        if trimmed.contains("-->") {
            out.push_str(&convert_timestamp_line(trimmed));
            out.push('\n');
            continue;
        }

        // Drop numeric SRT cue index ONLY when immediately followed by a timestamp line.
        if !trimmed.is_empty()
            && trimmed.chars().all(|c| c.is_ascii_digit())
            && lines
                .peek()
                .map(|next| next.contains("-->"))
                .unwrap_or(false)
        {
            continue;
        }

        if trimmed.is_empty() {
            if !out.ends_with("\n\n") {
                out.push('\n');
            }
            continue;
        }

        let clean = sanitize_cue_line(trimmed);
        if !clean.is_empty() {
            out.push_str(&clean);
            out.push('\n');
        }
    }

    out
}

fn convert_timestamp_line(line: &str) -> String {
    let mut parts = line.splitn(2, "-->");
    let start = parts.next().unwrap_or("").trim().replace(',', ".");
    let rest = parts.next().unwrap_or("").trim();
    // Keep only the end timestamp token (strip untrusted cue settings).
    let end = rest
        .split_whitespace()
        .next()
        .unwrap_or("")
        .replace(',', ".");
    format!("{start} --> {end}")
}

/// Strips every `<...>` tag except exact `<i>`, `</i>`, `<b>`, `</b>`, `<u>`, `</u>`.
/// Content inside `<script>...</script>` or `<style>...</style>` is dropped completely.
pub fn sanitize_cue_line(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '<' {
            if let Some(rel_end) = chars[i + 1..].iter().position(|&c| c == '>') {
                let end = i + 1 + rel_end;
                let inner: String = chars[i + 1..end].iter().collect();
                let inner_lower = inner.trim().to_ascii_lowercase();

                // Drop inline <script>...</script> and <style>...</style> contents.
                if inner_lower == "script" || inner_lower.starts_with("script ") {
                    let rest: String = chars[end + 1..].iter().collect();
                    let rest_lower = rest.to_ascii_lowercase();
                    if let Some(close_pos) = rest_lower.find("</script>") {
                        let byte_after = close_pos + "</script>".len();
                        let skip_chars = rest[..byte_after].chars().count();
                        i = end + 1 + skip_chars;
                    } else {
                        break;
                    }
                    continue;
                }
                if inner_lower == "style" || inner_lower.starts_with("style ") {
                    let rest: String = chars[end + 1..].iter().collect();
                    let rest_lower = rest.to_ascii_lowercase();
                    if let Some(close_pos) = rest_lower.find("</style>") {
                        let byte_after = close_pos + "</style>".len();
                        let skip_chars = rest[..byte_after].chars().count();
                        i = end + 1 + skip_chars;
                    } else {
                        break;
                    }
                    continue;
                }

                match inner_lower.as_str() {
                    "i" | "/i" | "b" | "/b" | "u" | "/u" => {
                        out.push('<');
                        out.push_str(&inner_lower);
                        out.push('>');
                    }
                    _ => {} // drop all other tags (img, svg, iframe, font, span, etc.)
                }
                i = end + 1;
                continue;
            } else {
                // Unclosed '<' -> escape safely.
                out.push_str("&lt;");
                i += 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }

    out
}
