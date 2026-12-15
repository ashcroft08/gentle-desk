//! Pasting the image the clipboard holds (paste-screenshot T2, S1-S4): Windows
//! hands a screenshot over as a `CF_DIB` - a `BITMAPINFOHEADER` and the pixels
//! under it - and the shell decodes it here, encodes it as the PNG pi's `images`
//! field carries, and attaches it to the foreground chat exactly as a dropped
//! file is attached.
//!
//! Windowless: every capture is built byte by byte, in the layouts the clipboard
//! really uses (the 32-bit `BI_RGB` bottom-up bitmap a screen capture is, the
//! 24-bit and 16-bit ones older tools copy, the masks and palettes the format
//! allows), and the clipboard itself is the seam ([`Clipboard`]), so nothing here
//! reads or writes the clipboard of the machine running the tests.

use gentle_app::{ChatCommand, ChatId, Input, Intent};
use gentle_core::i18n::Language;
use gentle_core::rpc::{base64, encode_command, ImageContent, RpcCommand};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::clipboard::{
    dib_to_bitmap, read_image_formats, Bitmap, Clipboard, ClipboardFormats, ClipboardImage,
};
use gentle_desk_lib::images::{self, Images, MAX_TOTAL};

/// The session file of the chat every paste lands in.
const CHAT: &str = "/sessions/a.jsonl";

fn chat_id() -> ChatId {
    ChatId::of_session(CHAT)
}

/// The chat as the images store keys it: the foreground chat's own id text,
/// which is the key the bridge hands the store.
fn chat_key() -> String {
    chat_id().as_str().to_owned()
}

// The captures: one `CF_DIB` per case, laid out the way Windows lays it out.

/// One `CF_DIB` payload under construction: the `BITMAPINFOHEADER`, the colour
/// masks and the palette the bits need under it, and the rows last, in the order
/// the PAYLOAD holds them (the top row first only for a top-down capture).
struct Capture {
    width: i32,
    /// Negative for a top-down capture, as some tools copy a bitmap.
    height: i32,
    bits: u16,
    compression: u32,
    /// The header's own size: 40, or 108 and up for the V4 and V5 headers, which
    /// carry their colour masks INSIDE themselves.
    header: u32,
    masks: Vec<u32>,
    palette: Vec<[u8; 3]>,
    rows: Vec<Vec<u8>>,
}

impl Capture {
    /// A bottom-up, uncompressed capture of `rows` rows of `width` pixels.
    fn new(width: i32, rows: i32, bits: u16) -> Self {
        Self {
            width,
            height: rows,
            bits,
            compression: 0,
            header: 40,
            masks: Vec::new(),
            palette: Vec::new(),
            rows: Vec::new(),
        }
    }

    /// The same pixels with the FIRST row at the top, as `biHeight < 0` says.
    fn top_down(mut self) -> Self {
        self.height = -self.height;
        self
    }

    /// The same capture under a `BITMAPV4HEADER` of 108 bytes: the masks sit
    /// inside the header, so the pixels start where the header ends.
    fn v4(mut self) -> Self {
        self.header = 108;
        self
    }

    fn bitfields(mut self, masks: &[u32]) -> Self {
        self.compression = 3;
        self.masks = masks.to_vec();
        self
    }

    fn alphabitfields(mut self, masks: &[u32; 4]) -> Self {
        self.compression = 6;
        self.masks = masks.to_vec();
        self
    }

    fn palette(mut self, entries: &[[u8; 3]]) -> Self {
        self.palette = entries.to_vec();
        self
    }

    fn row(mut self, bytes: &[u8]) -> Self {
        self.rows.push(bytes.to_vec());
        self
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.header.to_le_bytes());
        out.extend_from_slice(&self.width.to_le_bytes());
        out.extend_from_slice(&self.height.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&self.bits.to_le_bytes());
        out.extend_from_slice(&self.compression.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0i32.to_le_bytes());
        out.extend_from_slice(&0i32.to_le_bytes());
        out.extend_from_slice(&(self.palette.len() as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        for mask in &self.masks {
            out.extend_from_slice(&mask.to_le_bytes());
        }
        // A V4 and V5 header keeps its masks inside itself: pad the rest of the
        // header out before the palette and the pixels.
        while out.len() < self.header as usize {
            out.push(0);
        }
        for [red, green, blue] in &self.palette {
            out.extend_from_slice(&[*blue, *green, *red, 0]);
        }
        for row in &self.rows {
            out.extend_from_slice(row);
        }
        out
    }
}

/// The 2x2 screenshot every "a capture arrives like this" case uses: four solid
/// pixels, bottom-up, with the fourth byte of each left at zero, which is what
/// Windows writes there. A pixel is stored blue, green, red, alpha.
fn screenshot() -> Capture {
    Capture::new(2, 2, 32)
        .row(&[255, 0, 0, 0, 0, 255, 0, 0])
        .row(&[0, 0, 255, 0, 30, 20, 10, 0])
}

/// The whole 2x2 image as the shell decodes it, the top row first.
const SCREENSHOT_PIXELS: [u8; 16] = [
    255, 0, 0, 255, // top left: red
    10, 20, 30, 255, // top right
    0, 0, 255, 255, // bottom left: blue
    0, 255, 0, 255, // bottom right: green
];

// Reading the capture: what Windows really puts in a `CF_DIB`.

#[test]
fn a_screenshot_is_read_the_way_windows_copies_it() {
    // 32 bits a pixel, `BI_RGB`, bottom-up, and the fourth byte of every pixel
    // left at zero: the capture says "transparent everywhere", which is not what
    // it means. An image that pasted invisible would be a pasted image the user
    // cannot see, so a capture with no alpha at all becomes opaque.
    let bitmap = dib_to_bitmap(&screenshot().bytes()).expect("a real capture decodes");

    assert_eq!((bitmap.width, bitmap.height), (2, 2));
    assert_eq!(bitmap.rgba, SCREENSHOT_PIXELS);
}

#[test]
fn a_capture_whose_rows_go_the_other_way_reads_the_same() {
    // PRESERVE: the same pixels as a top-down bitmap (a negative `biHeight`), so
    // an image pasted from a tool that copies it that way is not upside down.
    let top_down = Capture::new(2, 2, 32)
        .row(&[0, 0, 255, 0, 30, 20, 10, 0])
        .row(&[255, 0, 0, 0, 0, 255, 0, 0])
        .top_down();

    let bitmap = dib_to_bitmap(&top_down.bytes()).expect("a top-down capture decodes");

    assert_eq!(bitmap.rgba, SCREENSHOT_PIXELS);
}

#[test]
fn a_capture_that_really_carries_alpha_keeps_it() {
    // One pixel with a real alpha byte: not every capture leaves it at zero, so
    // the zero test must be about the whole image and not about one pixel.
    let capture = Capture::new(1, 1, 32).row(&[30, 20, 10, 128]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(bitmap.rgba, vec![10, 20, 30, 128]);
}

#[test]
fn twentyfour_bits_a_pixel_reads_blue_green_red_and_ignores_the_padding() {
    // 3 pixels of 3 bytes are padded out to 12: whatever sits in the padding must
    // never be read as a pixel.
    let capture = Capture::new(3, 2, 24)
        .row(&[
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0xEE, 0xEE, 0xEE,
        ])
        .row(&[
            0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0xEE, 0xEE, 0xEE,
        ]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(
        bitmap.rgba,
        vec![
            0x0C, 0x0B, 0x0A, 255, 0x0F, 0x0E, 0x0D, 255, 0x12, 0x11, 0x10, 255, //
            0x03, 0x02, 0x01, 255, 0x06, 0x05, 0x04, 255, 0x09, 0x08, 0x07, 255,
        ]
    );
}

#[test]
fn sixteen_bits_a_pixel_reads_the_five_six_five_masks() {
    // `BI_RGB` at 16 bits has no masks in the payload: red is the top five bits,
    // green the next five, blue the bottom five, and a value that is not full has
    // to be scaled up to a byte.
    let capture = Capture::new(4, 1, 16).row(&[
        0x00, 0x7C, // red
        0xE0, 0x03, // green
        0x1F, 0x00, // blue
        0x00, 0x40, // 16 of 31 red, which is 132 of 255
    ]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(
        bitmap.rgba,
        vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 132, 0, 0, 255]
    );
}

#[test]
fn the_masks_of_a_bitfield_capture_say_where_each_channel_sits() {
    // A `BI_BITFIELDS` capture with a 40-byte header puts its three masks right
    // under the header, in an order the header does not promise: read them, never
    // assume red is the low byte.
    let capture = Capture::new(1, 1, 32)
        .bitfields(&[0x0000_00FF, 0x0000_FF00, 0x00FF_0000])
        .row(&[0x44, 0x33, 0x22, 0x11]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    // No alpha mask was declared, so the fourth pixel byte is not alpha.
    assert_eq!(bitmap.rgba, vec![0x44, 0x33, 0x22, 255]);
}

#[test]
fn a_capture_that_declares_an_alpha_mask_reads_it() {
    // `BI_ALPHABITFIELDS` carries a fourth mask, so the alpha byte IS alpha and
    // is never guessed at.
    let capture = Capture::new(1, 1, 32)
        .alphabitfields(&[0x0000_00FF, 0x0000_FF00, 0x00FF_0000, 0xFF00_0000])
        .row(&[0x44, 0x33, 0x22, 0x11]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(bitmap.rgba, vec![0x44, 0x33, 0x22, 0x11]);
}

#[test]
fn a_v4_header_carries_its_alpha_mask_inside_the_header() {
    // A `BITMAPV4HEADER` is 108 bytes, and its masks sit INSIDE it: no mask
    // block follows the header, so the pixels start where the header ends. Its
    // fourth mask is the alpha one even for a plain `BI_BITFIELDS` capture.
    let capture = Capture::new(1, 1, 32)
        .v4()
        .bitfields(&[0x0000_00FF, 0x0000_FF00, 0x00FF_0000, 0xFF00_0000])
        .row(&[0x44, 0x33, 0x22, 0x11]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    // Read from the header, so the declared alpha travels; a header that is not
    // asked for its mask would answer 255, an image the user cannot see through.
    assert_eq!(bitmap.rgba, vec![0x44, 0x33, 0x22, 0x11]);
}

#[test]
fn a_capture_that_declares_alpha_and_carries_none_stays_transparent() {
    // The opaque rule is for a capture that never declared an alpha channel.
    // One that declares `0xFF00_0000` means the zero bytes it carries: guessing
    // them opaque would paint over the transparency the capture asked for.
    let capture = Capture::new(1, 1, 32)
        .alphabitfields(&[0x0000_00FF, 0x0000_FF00, 0x00FF_0000, 0xFF00_0000])
        .row(&[0x44, 0x33, 0x22, 0x00]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(bitmap.rgba, vec![0x44, 0x33, 0x22, 0x00]);
}

#[test]
fn a_palette_index_paints_the_colour_the_table_names() {
    // An 8-bit capture is an index into a table of `biClrUsed` colours, each one
    // stored blue, green, red.
    let capture = Capture::new(2, 1, 8)
        .palette(&[[0, 0, 0], [255, 0, 0], [0, 0, 255]])
        .row(&[1, 2, 0xEE, 0xEE]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(bitmap.rgba, vec![255, 0, 0, 255, 0, 0, 255, 255]);
}

#[test]
fn a_bitfield_palette_capture_reads_its_table_after_the_masks() {
    // 8 bits a pixel takes its colour from a palette, and a `BI_BITFIELDS`
    // capture still carries its three masks first: the table sits UNDER them,
    // and the pixels under the table. Reading the table where the header ends
    // would paint the mask bytes as colours.
    let capture = Capture::new(2, 1, 8)
        .bitfields(&[0x0000_00FF, 0x0000_FF00, 0x00FF_0000])
        .palette(&[[0, 0, 0], [255, 0, 0], [0, 0, 255]])
        .row(&[1, 2, 0xEE, 0xEE]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(bitmap.rgba, vec![255, 0, 0, 255, 0, 0, 255, 255]);
}

#[test]
fn four_bits_a_pixel_picks_the_entry_its_nibble_names() {
    // Two pixels share a byte at 4 bits a pixel, and the palette is theirs too.
    let capture = Capture::new(3, 1, 4)
        .palette(&[[0, 0, 0], [255, 255, 255]])
        .row(&[0x10, 0x10, 0xEE, 0xEE]);

    let bitmap = dib_to_bitmap(&capture.bytes()).expect("the capture decodes");

    assert_eq!(
        bitmap.rgba,
        vec![255, 255, 255, 255, 0, 0, 0, 255, 255, 255, 255, 255]
    );
}

#[test]
fn a_capture_shorter_than_its_own_header_is_refused() {
    let refused = dib_to_bitmap(&[40, 0, 0, 0, 2, 0]);

    assert!(refused.is_err(), "a half header is not a bitmap");
}

#[test]
fn a_capture_shorter_than_the_pixels_it_names_is_refused() {
    // A header claiming 4x4 of 32-bit pixels with one row under it: reading what
    // is not there would paste whatever the memory held.
    let capture = Capture::new(4, 4, 32).row(&[0; 16]);

    let refused = dib_to_bitmap(&capture.bytes());

    assert!(refused.is_err(), "got {refused:?}");
}

#[test]
fn a_capture_with_no_pixels_is_refused() {
    assert!(dib_to_bitmap(&Capture::new(0, 1, 32).row(&[]).bytes()).is_err());
    assert!(dib_to_bitmap(&Capture::new(2, 0, 32).bytes()).is_err());
}

#[test]
fn a_compressed_capture_is_refused_instead_of_read_as_pixels() {
    let mut bytes = Capture::new(2, 1, 8).row(&[0, 0, 0, 0]).bytes();
    // biCompression = BI_RLE8, which this shell does not decode.
    bytes[16..20].copy_from_slice(&1u32.to_le_bytes());

    assert!(dib_to_bitmap(&bytes).is_err());
}

// Reading the formats a clipboard offers (T3, S5): a browser copy carries PNG
// beside its DIB, the PNG wins, and a missing or malformed PNG falls back to
// the DIB a screenshot uses.

/// The raw formats a clipboard offers, as the paste reader sees them.
struct FakeFormats {
    png: Option<Vec<u8>>,
    dib: Option<Vec<u8>>,
}

impl ClipboardFormats for FakeFormats {
    fn read_png(&self) -> Result<Option<Vec<u8>>, String> {
        Ok(self.png.clone())
    }

    fn read_dib(&self) -> Result<Option<Vec<u8>>, String> {
        Ok(self.dib.clone())
    }
}

#[test]
fn a_registered_png_wins_over_the_dib_a_browser_copy_ships_with() {
    let png = png_of(&screenshot_bitmap());
    let formats = FakeFormats {
        png: Some(png.clone()),
        dib: Some(screenshot().bytes()),
    };

    let image = read_image_formats(&formats).expect("the clipboard reads");

    assert_eq!(image, Some(ClipboardImage::Png(png)));
}

#[test]
fn a_png_only_clipboard_pastes_without_a_dib() {
    let png = png_of(&screenshot_bitmap());
    let formats = FakeFormats {
        png: Some(png.clone()),
        dib: None,
    };

    let image = read_image_formats(&formats).expect("the clipboard reads");

    assert_eq!(image, Some(ClipboardImage::Png(png)));
}

#[test]
fn a_clipboard_with_no_png_still_decodes_its_dib() {
    // PRESERVE: the screenshot capture keeps its CF_DIB road.
    let formats = FakeFormats {
        png: None,
        dib: Some(screenshot().bytes()),
    };

    let image = read_image_formats(&formats).expect("the clipboard reads");

    assert_eq!(image, Some(ClipboardImage::Bitmap(screenshot_bitmap())));
}

#[test]
fn a_malformed_png_falls_back_to_the_dib() {
    let formats = FakeFormats {
        png: Some(b"not a png".to_vec()),
        dib: Some(screenshot().bytes()),
    };

    let image = read_image_formats(&formats).expect("the clipboard reads");

    assert_eq!(image, Some(ClipboardImage::Bitmap(screenshot_bitmap())));
}

#[test]
fn a_malformed_png_with_no_dib_is_refused() {
    let formats = FakeFormats {
        png: Some(b"not a png".to_vec()),
        dib: None,
    };

    assert!(read_image_formats(&formats).is_err());
}

#[test]
fn a_text_clipboard_with_neither_format_reads_no_image() {
    let formats = FakeFormats {
        png: None,
        dib: None,
    };

    assert_eq!(
        read_image_formats(&formats).expect("the clipboard reads"),
        None
    );
}

// Pasting: the image becomes the message's image.

/// The clipboard a paste test injects: one image, nothing, or a failure, and
/// never the clipboard of the machine running the tests.
#[derive(Default)]
struct FakeClipboard {
    image: Option<ClipboardImage>,
    failing: bool,
}

impl Clipboard for FakeClipboard {
    fn copy_text(&self, _text: &str) -> Result<(), String> {
        Ok(())
    }

    fn read_image(&self) -> Result<Option<ClipboardImage>, String> {
        if self.failing {
            return Err("the clipboard is held by another program".to_owned());
        }
        Ok(self.image.clone())
    }
}

/// The bitmap of the 2x2 screenshot above, decoded, as the clipboard answers it.
fn screenshot_bitmap() -> Bitmap {
    dib_to_bitmap(&screenshot().bytes()).expect("the capture decodes")
}

/// A holder whose foreground chat is the one a paste lands in.
fn holder_with_chat() -> AppStateHolder {
    let holder = AppStateHolder::default();
    let chat = chat_id();
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat });
    holder
}

/// The PNG of one bitmap, as the shell encodes it for pi.
fn png_of(bitmap: &Bitmap) -> Vec<u8> {
    // Also used by the format-selection tests above.
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, bitmap.width as u32, bitmap.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("a png header is writable");
        writer
            .write_image_data(&bitmap.rgba)
            .expect("the pixels are writable");
        writer.finish().expect("the png is complete");
    }
    bytes
}

/// The pixels of a PNG, as a real decoder reads them: the encode is only proved
/// by what decodes back out of it.
fn decoded(png_bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut reader = decoder.read_info().expect("a real png");
    let mut buffer = vec![0; reader.output_buffer_size().expect("bounded")];
    let info = reader.next_frame(&mut buffer).expect("one frame");
    buffer.truncate(info.buffer_size());
    (info.width, info.height, buffer)
}

#[test]
fn a_pasted_bitmap_is_a_png_the_chat_holds_and_the_composer_draws() {
    let holder = holder_with_chat();
    let clipboard = FakeClipboard {
        image: Some(ClipboardImage::Bitmap(screenshot_bitmap())),
        failing: false,
    };

    let view = holder.paste_image(&clipboard).expect("the bitmap pastes");

    assert_eq!(view.images.len(), 1, "the chat holds the pasted image");
    let held = &view.images[0];
    assert_eq!(held.name, "pasted image 1.png", "a name with no path in it");
    assert!(
        held.preview_url.ends_with(&held.id),
        "the thumbnail is served by the shell: {}",
        held.preview_url
    );
    assert!(
        !held.preview_url.contains("pasted image"),
        "the URL carries no file name: {}",
        held.preview_url
    );
    assert!(
        view.images_notice.is_none(),
        "nothing was refused: {:?}",
        view.images_notice
    );

    let (mime, served) = holder
        .images()
        .read(&held.id)
        .expect("the preview is served without a file");
    assert_eq!(mime, "image/png");
    assert_eq!(
        served,
        png_of(&screenshot_bitmap()),
        "the preview is the PNG pi carries"
    );
    assert_eq!(
        (served[0], served[1], served[2]),
        (0x89, b'P', b'N'),
        "a PNG and not raw pixels"
    );

    let (width, height, pixels) = decoded(&served);
    assert_eq!((width, height), (2, 2));
    assert_eq!(pixels, SCREENSHOT_PIXELS.to_vec());
}

#[test]
fn the_send_carries_the_pasted_image_in_pis_own_field() {
    let holder = holder_with_chat();
    let clipboard = FakeClipboard {
        image: Some(ClipboardImage::Bitmap(screenshot_bitmap())),
        failing: false,
    };
    holder.paste_image(&clipboard).expect("the bitmap pastes");
    let attachments = holder.take_images(&chat_id());

    let sent = images::with_attachments(
        ChatCommand::Send {
            chat: chat_id(),
            rpc: RpcCommand::prompt("look at this"),
        },
        attachments,
    );

    let ChatCommand::Send { rpc, .. } = sent else {
        panic!("a send stays a send");
    };
    let png = png_of(&screenshot_bitmap());
    assert_eq!(
        rpc,
        RpcCommand::prompt_with_images(
            "look at this\n\nAttached image: pasted image 1.png".to_owned(),
            vec![ImageContent {
                mime_type: "image/png".to_owned(),
                data: base64::encode(&png),
            }],
        ),
        "the transcript names the image and pi's field carries it"
    );
    // The exact line the child is written, so the shape is pinned to pi's.
    let line = encode_command(&rpc);
    assert!(
        line.contains("\"mimeType\":\"image/png\""),
        "pi's own image shape: {line}"
    );
    assert!(
        holder.images().pending(&chat_key()).is_empty(),
        "the send took the image: it cannot travel twice"
    );
}

#[test]
fn a_clipboard_without_an_image_pastes_nothing_at_all() {
    // S3: a clipboard holding text is the webview's own paste, and the shell has
    // nothing to add to it.
    let holder = holder_with_chat();
    let clipboard = FakeClipboard::default();

    let answer = holder.paste_image(&clipboard);

    assert!(answer.is_none(), "nothing is pushed for a text clipboard");
    assert!(holder.images().pending(&chat_key()).is_empty());
    assert_eq!(holder.view().images_notice, None);
}

#[test]
fn a_clipboard_that_could_not_be_read_attaches_nothing() {
    let holder = holder_with_chat();
    let clipboard = FakeClipboard {
        failing: true,
        ..FakeClipboard::default()
    };

    let answer = holder.paste_image(&clipboard);

    assert!(answer.is_none(), "a failed read pushes nothing");
    assert!(holder.images().pending(&chat_key()).is_empty());
}

#[test]
fn a_paste_with_no_chat_in_front_attaches_nothing() {
    let holder = AppStateHolder::default();
    let clipboard = FakeClipboard {
        image: Some(ClipboardImage::Bitmap(screenshot_bitmap())),
        failing: false,
    };

    assert!(holder.paste_image(&clipboard).is_none());
}

#[test]
fn a_ninth_paste_is_refused_with_the_cap_a_drop_has() {
    // S3: the cap is the MESSAGE's, exactly as it is for files the user drops.
    let images = Images::default();
    for _ in 0..images::MAX_IMAGES {
        images.attach_bytes(Language::En, &chat_key(), vec![0x89, b'P', b'N', b'G']);
    }

    images.attach_bytes(Language::En, &chat_key(), vec![0x89, b'P', b'N', b'G']);

    assert_eq!(images.pending(&chat_key()).len(), images::MAX_IMAGES);
    let notice = images.notice().expect("a refusal says why");
    assert!(notice.contains("pasted image 9.png"), "got {notice:?}");
    assert!(notice.contains("at most 8 images"), "got {notice:?}");
}

#[test]
fn a_paste_heavier_than_a_message_holds_is_refused() {
    let images = Images::default();

    images.attach_bytes(
        Language::En,
        &chat_key(),
        vec![0x89; MAX_TOTAL as usize + 1],
    );

    assert!(images.pending(&chat_key()).is_empty());
    let notice = images.notice().expect("a refusal says why");
    assert!(notice.contains("64 MB"), "got {notice:?}");
}

#[test]
fn a_paste_is_the_chat_it_was_pasted_into_and_no_other() {
    // PRESERVE: images belong to one chat's next send, exactly as a drop's do.
    let holder = holder_with_chat();
    let clipboard = FakeClipboard {
        image: Some(ClipboardImage::Bitmap(screenshot_bitmap())),
        failing: false,
    };
    holder.paste_image(&clipboard).expect("the bitmap pastes");

    assert_eq!(holder.images().pending(&chat_key()).len(), 1);
    assert!(holder
        .images()
        .pending("session:/sessions/b.jsonl")
        .is_empty());
}

// The real clipboard, when the machine running the tests has a capture in it.

#[cfg(windows)]
#[test]
fn the_capture_in_the_real_clipboard_decodes_as_a_bitmap() {
    use gentle_desk_lib::clipboard::SystemClipboard;

    // Nothing to prove when the clipboard holds no image: the case is skipped
    // rather than made to fail on a machine that copied text last.
    let Some(image) = SystemClipboard::new()
        .read_image()
        .expect("the clipboard is readable")
    else {
        return;
    };

    match image {
        ClipboardImage::Png(png) => {
            let (width, height, pixels) = decoded(&png);
            assert!(width > 0 && height > 0, "an image has pixels");
            assert!(!pixels.is_empty(), "a png decodes to pixels");
        }
        ClipboardImage::Bitmap(bitmap) => {
            assert!(bitmap.width > 0 && bitmap.height > 0, "an image has pixels");
            assert_eq!(bitmap.rgba.len(), bitmap.width * bitmap.height * 4);
            assert!(
                bitmap
                    .rgba
                    .iter()
                    .skip(3)
                    .step_by(4)
                    .any(|alpha| *alpha != 0),
                "a capture pastes visible, never invisible"
            );
        }
    }
}

#[test]
fn a_pasted_png_is_carried_as_is_and_attached_like_a_bitmap() {
    let holder = holder_with_chat();
    let png = png_of(&screenshot_bitmap());
    let clipboard = FakeClipboard {
        image: Some(ClipboardImage::Png(png.clone())),
        failing: false,
    };

    let view = holder.paste_image(&clipboard).expect("the png pastes");

    assert_eq!(view.images.len(), 1, "the chat holds the pasted image");
    assert!(view.images_notice.is_none());
    let held = &view.images[0];
    let (mime, served) = holder
        .images()
        .read(&held.id)
        .expect("the preview is served without a file");
    assert_eq!(mime, "image/png");
    assert_eq!(
        served, png,
        "the clipboard's own PNG bytes travel, never re-encoded"
    );
    let (width, height, pixels) = decoded(&served);
    assert_eq!((width, height), (2, 2));
    assert_eq!(pixels, SCREENSHOT_PIXELS.to_vec());
}
