use std::fmt;

const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_SAFE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    InvalidLength,
    InvalidCharacter(char),
    InvalidPadding,
    TrailingBits,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength => write!(f, "invalid encoded length"),
            Self::InvalidCharacter(c) => write!(f, "invalid character {c:?}"),
            Self::InvalidPadding => write!(f, "invalid padding"),
            Self::TrailingBits => write!(f, "non-zero trailing bits"),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn encode(input: &[u8], url_safe: bool) -> String {
    let alphabet = if url_safe { URL_SAFE } else { STANDARD };
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let bits = (b0 << 16) | (b1 << 8) | b2;
        out.push(alphabet[((bits >> 18) & 0x3f) as usize] as char);
        out.push(alphabet[((bits >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(alphabet[((bits >> 6) & 0x3f) as usize] as char);
        } else if !url_safe {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(alphabet[(bits & 0x3f) as usize] as char);
        } else if !url_safe {
            out.push('=');
        }
    }
    out
}

pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    let raw = input.as_bytes();
    let mut pad = 0usize;
    while pad < raw.len() && raw[raw.len() - 1 - pad] == b'=' {
        pad += 1;
    }
    if pad > 2 {
        return Err(DecodeError::InvalidPadding);
    }
    let body = &raw[..raw.len() - pad];
    if body.contains(&b'=') {
        return Err(DecodeError::InvalidPadding);
    }
    if pad > 0 {
        if raw.len() % 4 != 0 {
            return Err(DecodeError::InvalidPadding);
        }
        let expected = (4 - body.len() % 4) % 4;
        if expected != pad {
            return Err(DecodeError::InvalidPadding);
        }
    }
    if body.len() % 4 == 1 {
        return Err(DecodeError::InvalidLength);
    }

    let mut out = Vec::with_capacity(body.len() * 6 / 8);
    let mut acc = 0u32;
    let mut bits = 0u8;
    for &byte in body {
        let value = value_of(byte).ok_or(DecodeError::InvalidCharacter(byte as char))?;
        acc = (acc << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            if bits == 0 {
                acc = 0;
            } else {
                acc &= (1 << bits) - 1;
            }
        }
    }
    if bits > 0 && acc != 0 {
        return Err(DecodeError::TrailingBits);
    }
    Ok(out)
}

fn value_of(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}
