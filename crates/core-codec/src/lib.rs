use base64::{
    engine::general_purpose::{STANDARD as B64_STD, URL_SAFE_NO_PAD as B64_URL},
    Engine as _,
};
use md5::Md5;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha384, Sha512};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CodecKind {
    Base64,
    Base64Url,
    Base32,
    Base58,
    Hex,
    Binary,
    Url,
    UnicodeEscape,
    HtmlEntities,
    Rot13,
    Morse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CodecDirection {
    Encode,
    Decode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiHashOutput {
    pub size_bytes: usize,
    pub crc32: String,
    pub md5: String,
    pub sha256: String,
    pub sha384: String,
    pub sha512: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnicodeCharInfo {
    pub ch: String,
    pub code_point: String,
    pub utf8_hex: String,
    pub utf16_escape: String,
    pub html_entity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JwtDecoded {
    pub header_json: String,
    pub payload_json: String,
    pub signature_b64url: String,
    pub warnings: Vec<String>,
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn compute_hashes(bytes: &[u8]) -> MultiHashOutput {
    let mut crc = crc32fast::Hasher::new();
    crc.update(bytes);
    let crc_hex = format!("{:08x}", crc.finalize());

    MultiHashOutput {
        size_bytes: bytes.len(),
        crc32: crc_hex,
        md5: hex_lower(&Md5::digest(bytes)),
        sha256: hex_lower(&Sha256::digest(bytes)),
        sha384: hex_lower(&Sha384::digest(bytes)),
        sha512: hex_lower(&Sha512::digest(bytes)),
    }
}

pub fn inspect_unicode(input: &str) -> Vec<UnicodeCharInfo> {
    input
        .chars()
        .take(256)
        .map(|c| {
            let mut utf8_buf = [0u8; 4];
            let utf8_bytes = c.encode_utf8(&mut utf8_buf).as_bytes();
            let utf8_hex = utf8_bytes
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" ");

            let mut utf16_buf = [0u16; 2];
            let utf16_units = c.encode_utf16(&mut utf16_buf);
            let utf16_escape = utf16_units
                .iter()
                .map(|u| format!("\\u{u:04X}"))
                .collect::<String>();

            let cp = c as u32;
            UnicodeCharInfo {
                ch: if c.is_control() {
                    format!("(0x{cp:02X})")
                } else {
                    c.to_string()
                },
                code_point: format!("U+{cp:04X}"),
                utf8_hex,
                utf16_escape,
                html_entity: format!("&#x{cp:X};"),
            }
        })
        .collect()
}

pub fn decode_jwt_offline(token: &str) -> Result<JwtDecoded, String> {
    let trimmed = token.trim();
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() != 3 {
        return Err("JWT must have 3 dot-separated parts (header.payload.signature)".into());
    }
    let header_bytes = B64_URL
        .decode(parts[0].trim_end_matches('='))
        .map_err(|e| format!("Invalid JWT header Base64URL: {e}"))?;
    let payload_bytes = B64_URL
        .decode(parts[1].trim_end_matches('='))
        .map_err(|e| format!("Invalid JWT payload Base64URL: {e}"))?;

    let header_val: serde_json::Value = serde_json::from_slice(&header_bytes)
        .map_err(|e| format!("JWT header is not valid JSON: {e}"))?;
    let payload_val: serde_json::Value = serde_json::from_slice(&payload_bytes)
        .map_err(|e| format!("JWT payload is not valid JSON: {e}"))?;

    let mut warnings = vec![
        "Decoded locally without network requests. Cryptographic signature was NOT verified."
            .into(),
    ];
    if header_val
        .get("alg")
        .and_then(|v| v.as_str())
        .is_some_and(|a| a.eq_ignore_ascii_case("none"))
    {
        warnings.push("Warning: JWT header uses insecure alg=none.".into());
    }

    Ok(JwtDecoded {
        header_json: serde_json::to_string_pretty(&header_val).map_err(|e| e.to_string())?,
        payload_json: serde_json::to_string_pretty(&payload_val).map_err(|e| e.to_string())?,
        signature_b64url: parts[2].to_string(),
        warnings,
    })
}

const BASE32_ALPHA: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

fn encode_base32(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut bits = 0u32;
    let mut bit_count = 0u8;
    for &b in bytes {
        bits = (bits << 8) | u32::from(b);
        bit_count += 8;
        while bit_count >= 5 {
            bit_count -= 5;
            let idx = ((bits >> bit_count) & 0x1F) as usize;
            out.push(BASE32_ALPHA[idx] as char);
        }
    }
    if bit_count > 0 {
        let idx = ((bits << (5 - bit_count)) & 0x1F) as usize;
        out.push(BASE32_ALPHA[idx] as char);
    }
    while out.len() % 8 != 0 {
        out.push('=');
    }
    out
}

fn decode_base32(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut bits = 0u32;
    let mut bit_count = 0u8;
    for ch in input.chars() {
        if ch.is_whitespace() || ch == '=' {
            continue;
        }
        let val = match ch.to_ascii_uppercase() {
            'A'..='Z' => (ch.to_ascii_uppercase() as u8) - b'A',
            '2'..='7' => (ch as u8) - b'2' + 26,
            other => return Err(format!("Invalid Base32 character: '{other}'")),
        };
        bits = (bits << 5) | u32::from(val);
        bit_count += 5;
        if bit_count >= 8 {
            bit_count -= 8;
            out.push(((bits >> bit_count) & 0xFF) as u8);
        }
    }
    Ok(out)
}

const BASE58_ALPHA: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

fn encode_base58(bytes: &[u8]) -> String {
    let leading_zeros = bytes.iter().take_while(|&&b| b == 0).count();
    let mut digits = vec![0u8];
    for &b in bytes {
        let mut carry = u32::from(b);
        for d in &mut digits {
            carry += u32::from(*d) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut out = String::with_capacity(leading_zeros + digits.len());
    for _ in 0..leading_zeros {
        out.push('1');
    }
    for &d in digits.iter().rev().skip_while(|&&d| d == 0) {
        out.push(BASE58_ALPHA[d as usize] as char);
    }
    if out.is_empty() && !bytes.is_empty() {
        out.push('1');
    }
    out
}

fn decode_base58(input: &str) -> Result<Vec<u8>, String> {
    let trimmed = input.trim();
    let leading_ones = trimmed.chars().take_while(|&c| c == '1').count();
    let mut bytes = vec![0u8];
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            continue;
        }
        let val = BASE58_ALPHA
            .iter()
            .position(|&a| a as char == ch)
            .ok_or_else(|| format!("Invalid Base58 character: '{ch}'"))? as u32;
        let mut carry = val;
        for b in &mut bytes {
            carry += u32::from(*b) * 58;
            *b = (carry & 0xFF) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xFF) as u8);
            carry >>= 8;
        }
    }
    let mut out = vec![0u8; leading_ones];
    out.extend(bytes.into_iter().rev().skip_while(|&b| b == 0));
    Ok(out)
}

fn encode_url(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}

fn decode_url(input: &str) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err("Truncated percent-escape sequence in URL".into());
                }
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .map_err(|_| "Invalid percent-escape bytes")?;
                let val = u8::from_str_radix(hex, 16)
                    .map_err(|_| format!("Invalid percent-escape %{hex}"))?;
                out.push(val);
                i += 3;
            }
            other => {
                out.push(other);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|e| format!("Decoded URL is not valid UTF-8: {e}"))
}

fn encode_unicode_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for ch in input.chars() {
        let cp = ch as u32;
        if (0x20..=0x7E).contains(&cp) && ch != '\\' {
            out.push(ch);
        } else if cp <= 0xFFFF {
            use std::fmt::Write as _;
            let _ = write!(&mut out, "\\u{cp:04x}");
        } else {
            let mut buf = [0u16; 2];
            for unit in ch.encode_utf16(&mut buf) {
                use std::fmt::Write as _;
                let _ = write!(&mut out, "\\u{unit:04x}");
            }
        }
    }
    out
}

fn decode_unicode_escape(input: &str) -> Result<String, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            match chars[i + 1] {
                'u' => {
                    if i + 2 < chars.len() && chars[i + 2] == '{' {
                        let start = i + 3;
                        let end = chars[start..]
                            .iter()
                            .position(|&c| c == '}')
                            .map(|p| start + p)
                            .ok_or("Unclosed \\u{...} unicode escape")?;
                        let hex: String = chars[start..end].iter().collect();
                        let cp = u32::from_str_radix(&hex, 16)
                            .map_err(|_| format!("Invalid hex in \\u{{{hex}}}"))?;
                        let c = char::from_u32(cp)
                            .ok_or_else(|| format!("Invalid Unicode scalar U+{cp:X}"))?;
                        out.push(c);
                        i = end + 1;
                    } else if i + 5 < chars.len() {
                        let hex: String = chars[i + 2..i + 6].iter().collect();
                        let u1 = u16::from_str_radix(&hex, 16)
                            .map_err(|_| format!("Invalid \\u escape: \\u{hex}"))?;
                        i += 6;
                        if (0xD800..=0xDBFF).contains(&u1)
                            && i + 5 < chars.len()
                            && chars[i] == '\\'
                            && chars[i + 1] == 'u'
                        {
                            let hex2: String = chars[i + 2..i + 6].iter().collect();
                            let u2 = u16::from_str_radix(&hex2, 16)
                                .map_err(|_| format!("Invalid low surrogate \\u{hex2}"))?;
                            if (0xDC00..=0xDFFF).contains(&u2) {
                                let cp = 0x10000
                                    + (((u32::from(u1) - 0xD800) << 10) | (u32::from(u2) - 0xDC00));
                                let c = char::from_u32(cp).ok_or("Invalid surrogate pair")?;
                                out.push(c);
                                i += 6;
                                continue;
                            }
                        }
                        let c = char::from_u32(u32::from(u1))
                            .ok_or_else(|| format!("Unpaired surrogate 0x{u1:04X}"))?;
                        out.push(c);
                    } else {
                        return Err("Truncated \\uXXXX unicode escape".into());
                    }
                }
                'n' => {
                    out.push('\n');
                    i += 2;
                }
                'r' => {
                    out.push('\r');
                    i += 2;
                }
                't' => {
                    out.push('\t');
                    i += 2;
                }
                '\\' => {
                    out.push('\\');
                    i += 2;
                }
                _ => {
                    out.push(chars[i]);
                    i += 1;
                }
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    Ok(out)
}

fn encode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if (c as u32) > 0x7E => {
                use std::fmt::Write as _;
                let _ = write!(&mut out, "&#{};", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn decode_html_entities(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '&' {
            if let Some(rel_end) = chars[i + 1..].iter().take(12).position(|&c| c == ';') {
                let entity: String = chars[i + 1..i + 1 + rel_end].iter().collect();
                let decoded = match entity.as_str() {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some('\u{00A0}'),
                    "copy" => Some('©'),
                    "reg" => Some('®'),
                    "euro" => Some('€'),
                    s if s.starts_with("#x") || s.starts_with("#X") => {
                        u32::from_str_radix(&s[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    s if s.starts_with('#') => s[1..].parse::<u32>().ok().and_then(char::from_u32),
                    _ => None,
                };
                if let Some(c) = decoded {
                    out.push(c);
                    i += rel_end + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn rot13(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='z' => (b'a' + (c as u8 - b'a' + 13) % 26) as char,
            'A'..='Z' => (b'A' + (c as u8 - b'A' + 13) % 26) as char,
            other => other,
        })
        .collect()
}

const MORSE_TABLE: &[(char, &str)] = &[
    ('A', ".-"),
    ('B', "-..."),
    ('C', "-.-."),
    ('D', "-.."),
    ('E', "."),
    ('F', "..-."),
    ('G', "--."),
    ('H', "...."),
    ('I', ".."),
    ('J', ".---"),
    ('K', "-.-"),
    ('L', ".-.."),
    ('M', "--"),
    ('N', "-."),
    ('O', "---"),
    ('P', ".--."),
    ('Q', "--.-"),
    ('R', ".-."),
    ('S', "..."),
    ('T', "-"),
    ('U', "..-"),
    ('V', "...-"),
    ('W', ".--"),
    ('X', "-..-"),
    ('Y', "-.--"),
    ('Z', "--.."),
    ('0', "-----"),
    ('1', ".----"),
    ('2', "..---"),
    ('3', "...--"),
    ('4', "....-"),
    ('5', "....."),
    ('6', "-...."),
    ('7', "--..."),
    ('8', "---.."),
    ('9', "----."),
    ('.', ".-.-.-"),
    (',', "--..--"),
    ('?', "..--.."),
    ('/', "-..-."),
    ('-', "-....-"),
];

fn encode_morse(input: &str) -> String {
    input
        .split_whitespace()
        .map(|word| {
            word.chars()
                .filter_map(|c| {
                    let up = c.to_ascii_uppercase();
                    MORSE_TABLE.iter().find(|(k, _)| *k == up).map(|(_, m)| *m)
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

fn decode_morse(input: &str) -> Result<String, String> {
    let mut words = Vec::new();
    for word in input.split('/') {
        let mut out = String::new();
        for token in word.split_whitespace() {
            let ch = MORSE_TABLE
                .iter()
                .find(|(_, m)| *m == token)
                .map(|(k, _)| *k)
                .ok_or_else(|| format!("Unknown Morse token: '{token}'"))?;
            out.push(ch);
        }
        if !out.is_empty() {
            words.push(out);
        }
    }
    Ok(words.join(" "))
}

pub fn transform_text(
    input: &str,
    codec: CodecKind,
    direction: CodecDirection,
) -> Result<String, String> {
    match (codec, direction) {
        (CodecKind::Base64, CodecDirection::Encode) => Ok(B64_STD.encode(input.as_bytes())),
        (CodecKind::Base64, CodecDirection::Decode) => {
            let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
            let bytes = B64_STD
                .decode(&cleaned)
                .or_else(|_| B64_URL.decode(cleaned.trim_end_matches('=')))
                .map_err(|e| format!("Invalid Base64: {e}"))?;
            String::from_utf8(bytes).map_err(|e| format!("Decoded Base64 is not valid UTF-8: {e}"))
        }
        (CodecKind::Base64Url, CodecDirection::Encode) => Ok(B64_URL.encode(input.as_bytes())),
        (CodecKind::Base64Url, CodecDirection::Decode) => {
            let cleaned: String = input
                .chars()
                .filter(|c| !c.is_whitespace() && *c != '=')
                .collect();
            let bytes = B64_URL
                .decode(&cleaned)
                .map_err(|e| format!("Invalid Base64URL: {e}"))?;
            String::from_utf8(bytes)
                .map_err(|e| format!("Decoded Base64URL is not valid UTF-8: {e}"))
        }
        (CodecKind::Base32, CodecDirection::Encode) => Ok(encode_base32(input.as_bytes())),
        (CodecKind::Base32, CodecDirection::Decode) => {
            let bytes = decode_base32(input)?;
            String::from_utf8(bytes).map_err(|e| format!("Decoded Base32 is not valid UTF-8: {e}"))
        }
        (CodecKind::Base58, CodecDirection::Encode) => Ok(encode_base58(input.as_bytes())),
        (CodecKind::Base58, CodecDirection::Decode) => {
            let bytes = decode_base58(input)?;
            String::from_utf8(bytes).map_err(|e| format!("Decoded Base58 is not valid UTF-8: {e}"))
        }
        (CodecKind::Hex, CodecDirection::Encode) => Ok(hex_lower(input.as_bytes())),
        (CodecKind::Hex, CodecDirection::Decode) => {
            let clean: String = input
                .replace("0x", "")
                .chars()
                .filter(|c| !c.is_whitespace() && *c != ':')
                .collect();
            if clean.len() % 2 != 0 {
                return Err("Hex input must have an even number of characters".into());
            }
            let mut bytes = Vec::with_capacity(clean.len() / 2);
            for pair in clean.as_bytes().chunks_exact(2) {
                let s = std::str::from_utf8(pair).map_err(|_| "Invalid hex")?;
                bytes
                    .push(u8::from_str_radix(s, 16).map_err(|_| format!("Invalid hex byte: {s}"))?);
            }
            String::from_utf8(bytes).map_err(|e| format!("Decoded hex is not valid UTF-8: {e}"))
        }
        (CodecKind::Binary, CodecDirection::Encode) => Ok(input
            .as_bytes()
            .iter()
            .map(|b| format!("{b:08b}"))
            .collect::<Vec<_>>()
            .join(" ")),
        (CodecKind::Binary, CodecDirection::Decode) => {
            let bits: String = input.chars().filter(|c| *c == '0' || *c == '1').collect();
            if bits.is_empty() || bits.len() % 8 != 0 {
                return Err("Binary input must contain groups of 8 bits".into());
            }
            let mut bytes = Vec::with_capacity(bits.len() / 8);
            for chunk in bits.as_bytes().chunks_exact(8) {
                let s = std::str::from_utf8(chunk).map_err(|_| "Invalid binary")?;
                bytes.push(u8::from_str_radix(s, 2).map_err(|_| "Invalid binary byte")?);
            }
            String::from_utf8(bytes).map_err(|e| format!("Decoded binary is not valid UTF-8: {e}"))
        }
        (CodecKind::Url, CodecDirection::Encode) => Ok(encode_url(input)),
        (CodecKind::Url, CodecDirection::Decode) => decode_url(input),
        (CodecKind::UnicodeEscape, CodecDirection::Encode) => Ok(encode_unicode_escape(input)),
        (CodecKind::UnicodeEscape, CodecDirection::Decode) => decode_unicode_escape(input),
        (CodecKind::HtmlEntities, CodecDirection::Encode) => Ok(encode_html_entities(input)),
        (CodecKind::HtmlEntities, CodecDirection::Decode) => Ok(decode_html_entities(input)),
        (CodecKind::Rot13, _) => Ok(rot13(input)),
        (CodecKind::Morse, CodecDirection::Encode) => Ok(encode_morse(input)),
        (CodecKind::Morse, CodecDirection::Decode) => decode_morse(input),
    }
}

pub fn base64_decode_to_bytes(input: &str) -> Result<Vec<u8>, String> {
    let trimmed = input.trim();
    let payload = trimmed
        .split_once(";base64,")
        .map(|(_, rest)| rest)
        .unwrap_or(trimmed);
    let cleaned: String = payload.chars().filter(|c| !c.is_whitespace()).collect();
    B64_STD
        .decode(&cleaned)
        .or_else(|_| B64_URL.decode(cleaned.trim_end_matches('=')))
        .map_err(|e| format!("Invalid Base64 payload: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_all_text_codecs() {
        let sample = "Hola Renva! café 🚀 100% <ok>&\"yes\"";
        for kind in [
            CodecKind::Base64,
            CodecKind::Base64Url,
            CodecKind::Base32,
            CodecKind::Base58,
            CodecKind::Hex,
            CodecKind::Binary,
            CodecKind::Url,
            CodecKind::UnicodeEscape,
            CodecKind::HtmlEntities,
        ] {
            let encoded = transform_text(sample, kind, CodecDirection::Encode).unwrap();
            let decoded = transform_text(&encoded, kind, CodecDirection::Decode).unwrap();
            assert_eq!(decoded, sample, "Failed round-trip for {kind:?}");
        }

        // Also test \u{...} brace unicode escapes
        assert_eq!(
            transform_text(
                "\\u{1F680} \\u00e9",
                CodecKind::UnicodeEscape,
                CodecDirection::Decode
            )
            .unwrap(),
            "🚀 é"
        );
        assert_eq!(
            transform_text("RENVA 2026", CodecKind::Morse, CodecDirection::Encode).unwrap(),
            ".-. . -. ...- .- / ..--- ----- ..--- -...."
        );
        assert_eq!(
            transform_text(
                ".-. . -. ...- .- / ..--- ----- ..--- -....",
                CodecKind::Morse,
                CodecDirection::Decode
            )
            .unwrap(),
            "RENVA 2026"
        );
        assert_eq!(
            transform_text(
                &transform_text("Renva", CodecKind::Rot13, CodecDirection::Encode).unwrap(),
                CodecKind::Rot13,
                CodecDirection::Decode
            )
            .unwrap(),
            "Renva"
        );
    }

    #[test]
    fn computes_multi_hashes_jwt_and_unicode_info() {
        let hashes = compute_hashes(b"renva");
        assert_eq!(hashes.crc32.len(), 8);
        assert_eq!(hashes.md5.len(), 32);
        assert_eq!(hashes.sha256.len(), 64);
        assert_eq!(hashes.sha384.len(), 96);
        assert_eq!(hashes.sha512.len(), 128);

        let jwt =
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJhcHAiOiJyZW52YSIsImxvY2FsIjp0cnVlfQ.sig123";
        let decoded = decode_jwt_offline(jwt).unwrap();
        assert!(decoded.header_json.contains("HS256"));
        assert!(decoded.payload_json.contains("\"renva\""));

        let uinfo = inspect_unicode("Aé🚀");
        assert_eq!(uinfo.len(), 3);
        assert_eq!(uinfo[1].code_point, "U+00E9");
        assert_eq!(uinfo[2].code_point, "U+1F680");
    }
}
