//! The phone's image upload body (phone-attachments S3, S5; T2).
//!
//! Two rules, and both are checked here before a single byte reaches the
//! desktop's `Images` store:
//!
//! - The base64 is strict RFC 4648 standard alphabet with exact padding and no
//!   whitespace or non-canonical trailing bits. A malformed string is a 400; a
//!   well-formed one whose decoded length is over [`MAX_IMAGE_BYTES`] is a 413.
//! - The declared type is never trusted, not even the name's extension: the
//!   decoded bytes must start like a PNG, a JPEG or a WebP image, and every
//!   other byte sequence is refused with 400.
//!
//! A name carried by the body is display text only. [`crate::images`] sanitizes
//! it and no filesystem path is ever derived from it.

use crate::images::Mime;

use super::refusal::Refusal;

/// The largest decoded image the phone may upload: 8 MiB. The body bound in
/// [`super::server::MAX_UPLOAD_BODY_BYTES`] leaves room for one such image's
/// base64 and the JSON fields around it.
pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;

/// Decode one upload's base64 image and prove its magic bytes name PNG, JPEG or
/// WebP. Returns the decoded bytes and the type the bytes themselves decided.
pub fn decode_image(data: &str) -> Result<(Vec<u8>, Mime), Refusal> {
    let bytes = decode_base64(data)?;
    let mime = magic_mime(&bytes).ok_or(Refusal::Body)?;
    Ok((bytes, mime))
}

/// Strict standard base64 (RFC 4648): `A-Za-z0-9+/`, exact `=` padding, no
/// whitespace, and zero pad bits. A malformed string is [`Refusal::Body`]; one
/// that decodes to more than [`MAX_IMAGE_BYTES`] is [`Refusal::BodyTooLarge`].
pub fn decode_base64(input: &str) -> Result<Vec<u8>, Refusal> {
    let bytes = input.as_bytes();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return Err(Refusal::Body);
    }
    let pad = if bytes.ends_with(b"==") {
        2
    } else if bytes.ends_with(b"=") {
        1
    } else {
        0
    };
    let data_len = bytes.len() - pad;
    for (at, byte) in bytes.iter().enumerate() {
        if at < data_len {
            if base64_value(*byte) == INVALID {
                return Err(Refusal::Body);
            }
        } else if *byte != b'=' {
            return Err(Refusal::Body);
        }
    }
    if pad > 0 {
        let last = base64_value(bytes[data_len - 1]);
        let spare_mask = if pad == 2 { 0b1111 } else { 0b11 };
        if last & spare_mask != 0 {
            return Err(Refusal::Body);
        }
    }
    let decoded_len = (bytes.len() / 4) * 3 - pad;
    if decoded_len > MAX_IMAGE_BYTES {
        return Err(Refusal::BodyTooLarge);
    }
    let mut out = Vec::with_capacity(decoded_len);
    for chunk in bytes.as_chunks::<4>().0 {
        let values = [
            chunk_value(chunk[0]),
            chunk_value(chunk[1]),
            chunk_value(chunk[2]),
            chunk_value(chunk[3]),
        ];
        let triple = (values[0] << 18) | (values[1] << 12) | (values[2] << 6) | values[3];
        out.push((triple >> 16) as u8);
        if !(chunk[2] == b'=' && chunk[3] == b'=') {
            out.push((triple >> 8) as u8);
        }
        if chunk[3] != b'=' {
            out.push(triple as u8);
        }
    }
    Ok(out)
}

/// The type the first bytes prove, or `None` for anything that is not a PNG,
/// JPEG or WebP.
pub fn magic_mime(bytes: &[u8]) -> Option<Mime> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(Mime::Png);
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some(Mime::Jpeg);
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(Mime::Webp);
    }
    None
}

const INVALID: u8 = 0xff;

/// The standard base64 value of `byte`, or [`INVALID`].
fn base64_value(byte: u8) -> u8 {
    match byte {
        b'A'..=b'Z' => byte - b'A',
        b'a'..=b'z' => byte - b'a' + 26,
        b'0'..=b'9' => byte - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => INVALID,
    }
}

/// A chunk's value for the decoder: `=` was validated as padding already and
/// contributes zero bits.
fn chunk_value(byte: u8) -> u32 {
    if byte == b'=' {
        0
    } else {
        u32::from(base64_value(byte))
    }
}
