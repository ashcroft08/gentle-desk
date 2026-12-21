//! The phone's upload bodies (phone-attachments S3, S4, S5; T2, T3).
//!
//! Two rules, and both are checked here before a single byte reaches the
//! desktop's `Images` store or the app-owned attachments folder:
//!
//! - The base64 is strict RFC 4648 standard alphabet with exact padding and no
//!   whitespace or non-canonical trailing bits. A malformed string is a 400; a
//!   well-formed one whose decoded length is over the desktop's own cap
//!   ([`MAX_ATTACHMENT_BYTES`], 64 MiB) is a 413.
//! - The declared type is proved by the decoded bytes, never trusted from the
//!   name alone: an image must carry the PNG, JPEG or WebP magic bytes, and a
//!   document must match its whitelisted extension's type - PDF `%PDF-`,
//!   UTF-8 with no NUL for txt/md/csv/json, or a ZIP with `[Content_Types].xml`
//!   in its first 4 KiB for docx/xlsx. Everything else is a 400.
//!
//! A name carried by the body is display text only. [`crate::images`] sanitizes
//! it, the document store generates its own random filename, and no filesystem
//! path is ever derived from the phone's name.

use std::time::Duration;

use crate::images::{DocumentType, Mime};

use super::refusal::Refusal;

/// The largest decoded attachment the phone may upload, image or document:
/// 64 MiB, the desktop's own cap ([`crate::images::MAX_TOTAL`]; pwa-parity
/// S8). The body bound in [`super::server::MAX_UPLOAD_BODY_BYTES`] leaves room
/// for one such attachment's base64 and the JSON fields around it.
pub const MAX_ATTACHMENT_BYTES: usize = crate::images::MAX_TOTAL as usize;

/// How old a stored document may get before retention deletes it: 7 days
/// (phone-attachments L7).
pub const RETENTION: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Decode one upload's base64 image and prove its magic bytes name PNG, JPEG or
/// WebP. Returns the decoded bytes and the type the bytes themselves decided.
pub fn decode_image(data: &str) -> Result<(Vec<u8>, Mime), Refusal> {
    let bytes = decode_base64(data)?;
    let mime = magic_mime(&bytes).ok_or(Refusal::Body)?;
    Ok((bytes, mime))
}

/// Decode one document upload by its whitelisted extension, prove the decoded
/// bytes match that type, and return the raw bytes with their [`DocumentType`].
/// A name with no allowed extension, or bytes that do not match its type, are
/// [`Refusal::Body`] (400); a decoded document over [`MAX_ATTACHMENT_BYTES`] is
/// [`Refusal::BodyTooLarge`] (413).
pub fn decode_document(name: &str, data: &str) -> Result<(Vec<u8>, DocumentType), Refusal> {
    let document = document_type_of_name(name).ok_or(Refusal::Body)?;
    let bytes = decode_base64_limited(data, MAX_ATTACHMENT_BYTES)?;
    if !document_bytes_match(document, &bytes) {
        return Err(Refusal::Body);
    }
    Ok((bytes, document))
}

/// The document type the phone's display name ends in, if it is one of the
/// whitelisted extensions. Only the last path segment's extension is read, and
/// the result is a closed enum: the phone's name never becomes a path.
fn document_type_of_name(name: &str) -> Option<DocumentType> {
    let segment = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let (_stem, extension) = segment.rsplit_once('.')?;
    if extension.is_empty() {
        return None;
    }
    DocumentType::of_extension(extension)
}

/// Whether the decoded bytes prove the type its extension names (S4).
fn document_bytes_match(document: DocumentType, bytes: &[u8]) -> bool {
    match document {
        DocumentType::Pdf => bytes.starts_with(b"%PDF-"),
        DocumentType::Txt | DocumentType::Md | DocumentType::Csv | DocumentType::Json => {
            !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
        }
        DocumentType::Docx | DocumentType::Xlsx => {
            const CONTAINER_MARKER: &[u8] = b"[Content_Types].xml";
            bytes.starts_with(b"PK\x03\x04")
                && bytes
                    .get(..bytes.len().min(4096))
                    .unwrap_or(bytes)
                    .windows(CONTAINER_MARKER.len())
                    .any(|window| window == CONTAINER_MARKER)
        }
    }
}

/// Strict standard base64 (RFC 4648) under the image cap, kept for existing
/// callers.
pub fn decode_base64(input: &str) -> Result<Vec<u8>, Refusal> {
    decode_base64_limited(input, MAX_ATTACHMENT_BYTES)
}

/// Strict standard base64 (RFC 4648): `A-Za-z0-9+/`, exact `=` padding, no
/// whitespace, and zero pad bits. A malformed string is [`Refusal::Body`]; one
/// that decodes to more than `max_bytes` is [`Refusal::BodyTooLarge`].
fn decode_base64_limited(input: &str, max_bytes: usize) -> Result<Vec<u8>, Refusal> {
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
    if decoded_len > max_bytes {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attachment_cap_is_the_desktops_own() {
        assert_eq!(MAX_ATTACHMENT_BYTES, crate::images::MAX_TOTAL as usize);
        assert_eq!(MAX_ATTACHMENT_BYTES, 64 * 1024 * 1024);
    }

    #[test]
    fn decode_base64_limited_accepts_exactly_the_cap_and_refuses_one_more() {
        // "hello!!" is 7 bytes -> 12 base64 chars ("aGVsbG8hIQ==").
        let encoded = "aGVsbG8hIQ==";
        assert_eq!(
            decode_base64_limited(encoded, 7).expect("exactly at the cap"),
            b"hello!!"
        );
        assert_eq!(
            decode_base64_limited(encoded, 6),
            Err(Refusal::BodyTooLarge)
        );
        assert_eq!(
            decode_base64_limited(encoded, 0),
            Err(Refusal::BodyTooLarge)
        );
        assert_eq!(decode_base64_limited("not base64", 64), Err(Refusal::Body));
    }

    #[test]
    fn decode_image_and_decode_document_refuse_malformed_base64_before_the_cap() {
        // The type/extension rules still run first: a bad body is 400, not 413.
        assert_eq!(decode_image("!!!"), Err(Refusal::Body));
        assert_eq!(decode_document("note.txt", "!!!"), Err(Refusal::Body));
        assert_eq!(decode_document("run.exe", "aGVsbG8="), Err(Refusal::Body));
    }
}
