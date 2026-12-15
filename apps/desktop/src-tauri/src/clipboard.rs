//! The system clipboard: writing one message's text to it (T5a) and reading the
//! image the user pasted into the composer (paste-screenshot T2, S1-S3).
//!
//! [`Clipboard`] is the seam: the bridge holds one `Arc<dyn Clipboard>`, the
//! command sink that runs `Command::CopyToClipboard` takes it by `&dyn`, the
//! paste command asks it for a bitmap, and a test injects a fake that records
//! what it was asked to write and answers with the image it was given instead of
//! touching the clipboard of the machine running the tests.
//!
//! [`SystemClipboard`] is the one real implementation. Text travels through
//! `arboard` with its default features off, and an image is read through
//! `clipboard-win`, which `arboard` already locks - the registered `PNG`
//! format browsers put beside the bitmap first, then the `CF_DIB` Windows puts
//! on the clipboard - so no image-decoding crate enters the build and
//! `arboard`'s own image feature stays off. The Tauri clipboard plugin is not
//! used: the folder picker's history (`odd/tasks/workspaces-design.md`, "Q4
//! answer") is that a plugin's link cost cannot be kept out of a test binary.
//!
//! Being Windows-only is deliberate: Windows owns the text once it is written,
//! while X11 and Wayland serve a selection only while the writing clipboard
//! lives, so elsewhere a copy fails loudly in that one stderr line.
//!
//! A copy never blocks the thread that asked for it and never holds a lock: the
//! write happens on a thread of its own, and a failure is one line on stderr -
//! the notices component (T7) is where the user is told about such things.

use std::sync::Arc;

/// One image the clipboard holds, ready for the message: either the PNG bytes
/// the clipboard offered directly (the registered `PNG` format browsers put
/// beside the bitmap), or raw pixels decoded from `CF_DIB` that the images
/// store encodes as PNG before attaching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardImage {
    Png(Vec<u8>),
    Bitmap(Bitmap),
}

/// Writing text to the system clipboard. Implemented by the real clipboard
/// ([`SystemClipboard`]) and by the fake each copy test injects.
pub trait Clipboard: Send + Sync {
    /// Writes `text` to the clipboard, replacing what it held.
    fn copy_text(&self, text: &str) -> Result<(), String>;

    /// The image the clipboard holds, and `Ok(None)` when it holds none. A
    /// clipboard holding TEXT is the webview's own paste (S3), so this answers
    /// nothing rather than refusing, and a text-only clipboard - the one a copy
    /// test injects - is the default: it pastes no image.
    fn read_image(&self) -> Result<Option<ClipboardImage>, String> {
        Ok(None)
    }
}

/// The raw image formats an image paste reads, in preference order: the
/// registered `PNG` format browsers put the original bytes under, and the
/// Windows `CF_DIB` screenshot tools put on the clipboard.
pub trait ClipboardFormats {
    /// The bytes of the registered `PNG` format, or `Ok(None)` when absent.
    fn read_png(&self) -> Result<Option<Vec<u8>>, String>;

    /// The bytes of `CF_DIB`, or `Ok(None)` when absent.
    fn read_dib(&self) -> Result<Option<Vec<u8>>, String>;
}

/// Reads the image a clipboard holds (T3, S5). It first looks for a valid
/// registered `PNG` format - a browser's "Copy image" carries it - and only
/// then falls back to the `CF_DIB` a screenshot is copied as.
pub fn read_image_formats(source: &dyn ClipboardFormats) -> Result<Option<ClipboardImage>, String> {
    let mut png_error: Option<String> = None;
    match source.read_png() {
        Ok(Some(bytes)) => match validate_png(&bytes) {
            Ok(()) => return Ok(Some(ClipboardImage::Png(bytes))),
            Err(error) => png_error = Some(error),
        },
        Ok(None) => {}
        Err(error) => png_error = Some(error),
    }
    match source.read_dib()? {
        Some(dib) => dib_to_bitmap(&dib).map(|bitmap| Some(ClipboardImage::Bitmap(bitmap))),
        None => match png_error {
            Some(error) => Err(error),
            None => Ok(None),
        },
    }
}

/// Checks that `bytes` really are one complete PNG before they are attached:
/// a clipboard can advertise the `PNG` format with anything under it (T3, S5).
fn validate_png(bytes: &[u8]) -> Result<(), String> {
    const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if !bytes.starts_with(&SIGNATURE) {
        return Err("the clipboard image is not a PNG".to_owned());
    }
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder
        .read_info()
        .map_err(|error| format!("the clipboard PNG could not be read: {error}"))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| "the clipboard PNG is larger than a message can carry".to_owned())?;
    if size > MAX_DECODED {
        return Err("the clipboard PNG is larger than a message can carry".to_owned());
    }
    let mut buffer = vec![0u8; size];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|error| format!("the clipboard PNG could not be decoded: {error}"))?;
    if info.width == 0 || info.height == 0 {
        return Err("the clipboard PNG has no pixels".to_owned());
    }
    Ok(())
}

/// The system clipboard's raw image formats, as `clipboard-win` exposes them.
#[cfg(windows)]
struct SystemFormats;

#[cfg(windows)]
impl ClipboardFormats for SystemFormats {
    fn read_png(&self) -> Result<Option<Vec<u8>>, String> {
        use clipboard_win::formats::RawData;
        // The registered `PNG` format a browser copy carries beside its DIB.
        let Some(code) = clipboard_win::register_format("PNG") else {
            return Ok(None);
        };
        read_raw_format(RawData(code.get()))
    }

    fn read_dib(&self) -> Result<Option<Vec<u8>>, String> {
        use clipboard_win::formats::RawData;
        read_raw_format(RawData(clipboard_win::formats::CF_DIB))
    }
}

/// One raw format of the system clipboard, read in the one open the crate does.
#[cfg(windows)]
fn read_raw_format(format: clipboard_win::formats::RawData) -> Result<Option<Vec<u8>>, String> {
    use clipboard_win::formats::Format;
    if !format.is_format_avail() {
        return Ok(None);
    }
    clipboard_win::get_clipboard(format)
        .map(Some)
        .map_err(|error| format!("the clipboard image could not be read: {error}"))
}

/// The real clipboard: `arboard`, created per write.
///
/// Nothing of it is kept between writes, so a clipboard held by another program
/// when the first copy fails is not a broken clipboard for every later copy.
pub struct SystemClipboard;

impl SystemClipboard {
    /// The one implementation of the seam.
    pub fn new() -> Self {
        Self
    }
}

impl Default for SystemClipboard {
    fn default() -> Self {
        Self::new()
    }
}

impl Clipboard for SystemClipboard {
    #[cfg(windows)]
    fn copy_text(&self, text: &str) -> Result<(), String> {
        let mut board = arboard::Clipboard::new()
            .map_err(|error| format!("the system clipboard is unavailable: {error}"))?;
        board
            .set_text(text.to_owned())
            .map_err(|error| format!("the text could not be written to the clipboard: {error}"))
    }

    #[cfg(not(windows))]
    fn copy_text(&self, _text: &str) -> Result<(), String> {
        Err("the system clipboard is only supported on Windows".to_owned())
    }

    /// Reads the image the clipboard holds (T2, S1, T3, S5): the registered
    /// `PNG` format first, then the `CF_DIB` a screenshot is copied as, where
    /// Windows hands the bitmap over as a header and the pixels under it and no
    /// crate decodes it on the way out, so [`dib_to_bitmap`] does it here.
    #[cfg(windows)]
    fn read_image(&self) -> Result<Option<ClipboardImage>, String> {
        read_image_formats(&SystemFormats)
    }

    #[cfg(not(windows))]
    fn read_image(&self) -> Result<Option<ClipboardImage>, String> {
        Err("the system clipboard is only supported on Windows".to_owned())
    }
}

/// Writes `text` on a thread of its own, so neither the window's thread nor the
/// thread that folded the intent waits on the clipboard, and no lock is held
/// while it is written.
///
/// A failure is logged and nothing else: it changes no state the view renders,
/// so a push claiming otherwise would be a lie the user cannot act on.
pub fn copy_off_thread(clipboard: Arc<dyn Clipboard>, text: String) {
    let spawned = std::thread::Builder::new()
        .name("clipboard-copy".to_owned())
        .spawn(move || {
            if let Err(error) = clipboard.copy_text(&text) {
                eprintln!("a message could not be copied: {error}");
            }
        });
    if let Err(error) = spawned {
        eprintln!("the clipboard thread is unavailable: {error}");
    }
}

/// One image the clipboard held, decoded to the pixels a message carries.
///
/// Raw pixels and nothing else: [`dib_to_bitmap`] answers it, and the images
/// store encodes it as the PNG pi's `images` field takes, so nothing of this
/// type ever reaches the web side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitmap {
    pub width: usize,
    pub height: usize,
    /// `width * height * 4` bytes: red, green, blue and alpha of every pixel,
    /// the TOP row first.
    pub rgba: Vec<u8>,
}

/// The `BITMAPINFOHEADER` every `CF_DIB` starts with, in bytes.
const HEADER_SIZE: usize = 40;

/// The `BITMAPV3INFOHEADER` and the ones above it: the first header size that
/// carries its alpha mask INSIDE itself.
const MASKED_HEADER: usize = 56;

/// The most one paste decodes into memory: eight times what a message carries.
/// A real capture is 32 bits a pixel, so its pixels are the size of the
/// clipboard's own payload; only a palette payload could claim more than it
/// holds, and that one is refused here instead of being allocated.
const MAX_DECODED: usize = 8 * crate::images::MAX_TOTAL as usize;

/// `BI_RGB`: the pixels are stored uncompressed, and at 16, 24 and 32 bits the
/// channel masks are the fixed ones the format defines.
const BI_RGB: u32 = 0;

/// `BI_BITFIELDS`: three masks under the header say where the channels sit.
const BI_BITFIELDS: u32 = 3;

/// `BI_ALPHABITFIELDS`: four masks, the last one the alpha channel.
const BI_ALPHABITFIELDS: u32 = 6;

/// Decodes one `CF_DIB` into the pixels a message carries (T2, S1).
///
/// Windows hands a screenshot over as a `BITMAPINFOHEADER` with the pixels under
/// it, and captures differ in every way the format allows: 32 bits a pixel with
/// the fourth byte left at zero (what a screen capture is), 32 bits with a real
/// alpha channel, 24 bits, 16 bits in the 5-6-5 masks, masks of the capture's own
/// choosing, and palettes at 8 bits and below; rows go bottom-up unless
/// `biHeight` is negative, and every row is padded out to four bytes. All of it
/// is decoded here, because pi's `images` field carries a PNG of top-down RGBA
/// or nothing at all.
///
/// A payload that does not describe an image this shell can decode - a truncated
/// one, a compressed one, one with no pixels - is refused with one line, and
/// nothing is ever read past its end.
pub fn dib_to_bitmap(dib: &[u8]) -> Result<Bitmap, String> {
    let header = word(dib, 0)? as usize;
    if header < HEADER_SIZE {
        return Err("the clipboard image is not a Windows bitmap".to_owned());
    }
    let width = word(dib, 4)? as i32;
    let height = word(dib, 8)? as i32;
    let bits = half(dib, 14)? as usize;
    let compression = word(dib, 16)?;
    let used = word(dib, 32)? as usize;
    if !matches!(bits, 1 | 4 | 8 | 16 | 24 | 32) {
        return Err("the clipboard image is not 1, 4, 8, 16, 24 or 32 bits a pixel".to_owned());
    }
    if width <= 0 || height == 0 {
        return Err("the clipboard image has no pixels".to_owned());
    }
    let columns = width as usize;
    let rows = height.unsigned_abs() as usize;
    // A NEGATIVE biHeight is the one that puts the first row of the payload at
    // the top; a positive one puts it at the bottom, which is what a capture has.
    let top_down = height < 0;

    let masks = channels(dib, header, compression, bits)?;
    // Where the rows start: the palette follows the header, and a plain header
    // keeps its masks under itself.
    let mut at = header;
    let masked = compression == BI_BITFIELDS || compression == BI_ALPHABITFIELDS;
    if masked && header < MASKED_HEADER {
        at += if compression == BI_ALPHABITFIELDS {
            16
        } else {
            12
        };
    }
    let mut palette: Vec<[u8; 3]> = Vec::new();
    if bits <= 8 {
        let entries = if used == 0 { 1 << bits } else { used };
        for entry in 0..entries {
            let base = at + entry * 4;
            // Each entry is stored blue, green, red and a reserved byte.
            palette.push([byte(dib, base + 2)?, byte(dib, base + 1)?, byte(dib, base)?]);
        }
        at += entries * 4;
    }

    // Every row is padded out to a multiple of four bytes.
    let stride = columns
        .checked_mul(bits)
        .and_then(|width_bits| width_bits.checked_add(31))
        .map(|width_bits| (width_bits / 32) * 4)
        .ok_or_else(|| {
            "the clipboard image names more pixels than a message can hold".to_owned()
        })?;
    let end = stride
        .checked_mul(rows)
        .and_then(|pixels| at.checked_add(pixels))
        .ok_or_else(|| {
            "the clipboard image names more pixels than a message can hold".to_owned()
        })?;
    if end > dib.len() {
        return Err("the clipboard image is shorter than the pixels it names".to_owned());
    }
    let decoded = columns
        .checked_mul(rows)
        .and_then(|count| count.checked_mul(4))
        .ok_or_else(|| {
            "the clipboard image names more pixels than a message can hold".to_owned()
        })?;
    if decoded > MAX_DECODED {
        return Err("the clipboard image is larger than a message can carry".to_owned());
    }

    let mut rgba = vec![0u8; decoded];
    for row in 0..rows {
        let start = at + row * stride;
        let target = if top_down { row } else { rows - 1 - row } * columns * 4;
        for column in 0..columns {
            let pixel = match bits {
                1 | 4 | 8 => {
                    // Palette captures pack their indices, the high ones first.
                    let bit = column * bits;
                    // The index sits in the high bits of the byte first, and its
                    // width is what `bits` says: a mask narrowed to a byte.
                    let mask = ((1u32 << bits) - 1) as u8;
                    let index = (dib[start + bit / 8] >> (8 - bits - bit % 8)) & mask;
                    let [red, green, blue] =
                        palette.get(index as usize).copied().unwrap_or([0, 0, 0]);
                    [red, green, blue, 255]
                }
                _ => {
                    let step = bits / 8;
                    let packed = (0..step).fold(0u32, |pixel, byte| {
                        pixel | ((dib[start + column * step + byte] as u32) << (byte * 8))
                    });
                    [
                        channel(packed, masks.red),
                        channel(packed, masks.green),
                        channel(packed, masks.blue),
                        if masks.alpha == 0 {
                            255
                        } else {
                            channel(packed, masks.alpha)
                        },
                    ]
                }
            };
            let at_pixel = target + column * 4;
            rgba[at_pixel..at_pixel + 4].copy_from_slice(&pixel);
        }
    }

    // 32 bits a pixel with `BI_RGB` is what a screen capture arrives as, and
    // Windows leaves its fourth byte at zero: the whole capture then says
    // "transparent everywhere", which is not what it means. A pasted image the
    // user cannot see is worse than one with no transparency at all, so a capture
    // that declares no alpha and carries none becomes opaque.
    let all_zero = !rgba.iter().skip(3).step_by(4).any(|alpha| *alpha != 0);
    if masks.alpha == 0xFF00_0000 && !masks.declared && all_zero {
        for [_, _, _, alpha] in rgba.as_chunks_mut::<4>().0 {
            *alpha = 255;
        }
    }

    Ok(Bitmap {
        width: columns,
        height: rows,
        rgba,
    })
}

/// Where each channel sits in one pixel, and whether the capture declared its
/// alpha one instead of the shell guessing at it.
struct Masks {
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
    declared: bool,
}

impl Masks {
    /// A capture whose channels are the fixed ones the format defines.
    fn fixed(red: u32, green: u32, blue: u32, alpha: u32) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
            declared: false,
        }
    }
}

/// The channel masks of one capture: read from the payload where the header says
/// they are, and the format's own ones for the uncompressed cases.
fn channels(dib: &[u8], header: usize, compression: u32, bits: usize) -> Result<Masks, String> {
    match compression {
        BI_RGB => Ok(match bits {
            16 => Masks::fixed(0x7C00, 0x03E0, 0x001F, 0),
            24 => Masks::fixed(0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0),
            32 => Masks::fixed(0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000),
            // A palette capture takes its colours from the table, not from masks.
            _ => Masks::fixed(0, 0, 0, 0),
        }),
        BI_BITFIELDS | BI_ALPHABITFIELDS => {
            let red = word(dib, 40)?;
            let green = word(dib, 44)?;
            let blue = word(dib, 48)?;
            // The V3, V4 and V5 headers carry the alpha mask inside themselves; a
            // plain header has it under itself, and only when the capture is
            // `BI_ALPHABITFIELDS` at all.
            let alpha = if header >= MASKED_HEADER || compression == BI_ALPHABITFIELDS {
                word(dib, 52)?
            } else {
                0
            };
            Ok(Masks {
                red,
                green,
                blue,
                alpha,
                declared: alpha != 0,
            })
        }
        _ => Err("the clipboard image is compressed in a format this shell cannot read".to_owned()),
    }
}

/// One channel of a packed pixel, scaled to a byte: the mask says where it sits
/// and how wide it is, so a 5- or 6-bit channel reads as bright as it should.
fn channel(pixel: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let most = (mask >> shift) as u64;
    let value = ((pixel & mask) >> shift) as u64;
    ((value * 255 + most / 2) / most) as u8
}

/// Four bytes of the payload, as the little-endian number the format stores.
fn word(dib: &[u8], at: usize) -> Result<u32, String> {
    let bytes = dib
        .get(at..at + 4)
        .ok_or_else(|| "the clipboard image is shorter than its own header".to_owned())?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Two bytes of the payload, as the little-endian number the format stores.
fn half(dib: &[u8], at: usize) -> Result<u16, String> {
    let bytes = dib
        .get(at..at + 2)
        .ok_or_else(|| "the clipboard image is shorter than its own header".to_owned())?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

/// One byte of the payload: a palette entry, and never past the end.
fn byte(dib: &[u8], at: usize) -> Result<u8, String> {
    dib.get(at)
        .copied()
        .ok_or_else(|| "the clipboard image is shorter than the palette it names".to_owned())
}
