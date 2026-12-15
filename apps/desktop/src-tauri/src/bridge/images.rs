//! The images of the foreground chat, as the shell's own slice of the state.
//!
//! The store is [`crate::images`]; it lives on the holder because the slice
//! carries it twice: the composer draws what the foreground chat holds, and the
//! thread draws the images a sent message carried. Neither is the reducer's
//! (S2: `crates/app` is not changed by this slice), so the shell keeps them
//! here, keyed by the chat id the view already names, and the executor takes
//! them when it runs that chat's send.
//!
//! A drop names PATHS and nothing else, and the paths come from Tauri's own drop
//! event: a browser `File` has no path to give. The bytes are read here, in Rust
//! (S4), once, and they never travel back up.

use gentle_app::ChatId;

use super::{lock, AppStateHolder};
use crate::clipboard::{Clipboard, ClipboardImage};
use crate::contract::ViewState;
use crate::images::{self, Attachment};

impl AppStateHolder {
    /// Attaches the files the drop named to the FOREGROUND chat, and answers the
    /// slice to push: the thumbnails it now holds, or the line that says why a
    /// file was refused. No foreground chat takes nothing.
    pub fn attach_images(&self, paths: &[String]) -> ViewState {
        if let Some(chat) = self.foreground() {
            self.images.attach(self.language(), chat.as_str(), paths);
        }
        self.push_view()
    }

    /// Pastes the image the clipboard holds into the FOREGROUND chat (T2, S1,
    /// S3, T3, S5): the clipboard's own PNG is carried as-is, or a `CF_DIB`
    /// bitmap is encoded as the PNG pi's `images` field carries, and attached
    /// exactly as a file the user dropped is attached.
    ///
    /// `None` answers a paste with nothing to attach - no chat in front, or a
    /// clipboard holding text - so nothing is pushed and the webview's own text
    /// paste is untouched. A read that failed is one line on stderr, for the same
    /// reason a failed copy is: the images notice is for what the user can act on.
    pub fn paste_image(&self, clipboard: &dyn Clipboard) -> Option<ViewState> {
        let chat = self.foreground()?;
        let png = match clipboard.read_image() {
            Ok(Some(ClipboardImage::Png(png))) => png,
            Ok(Some(ClipboardImage::Bitmap(bitmap))) => match images::png_of(&bitmap) {
                Ok(png) => png,
                Err(error) => {
                    eprintln!("a clipboard image could not be pasted: {error}");
                    return None;
                }
            },
            Ok(None) => return None,
            Err(error) => {
                eprintln!("a clipboard image could not be pasted: {error}");
                return None;
            }
        };
        self.images
            .attach_bytes(self.language(), chat.as_str(), png);
        Some(self.push_view())
    }

    /// Takes one attached image away before its send, and answers the slice to
    /// push. An id no chat holds changes nothing.
    pub fn remove_image(&self, id: &str) -> ViewState {
        self.images.remove(id);
        self.push_view()
    }

    /// The images `chat` holds, for the send that is being run for it now: the
    /// take is what makes them that chat's and that send's only (S5).
    pub fn take_images(&self, chat: &ChatId) -> Vec<Attachment> {
        self.images.take(chat.as_str())
    }

    /// Remembers that these images went out with `chat`'s last message, so the
    /// thread draws the thumbnails the composer showed.
    ///
    /// The reducer appends the user message BEFORE it answers the send, and a
    /// chat runs one turn at a time, so the last message of the chat at the
    /// moment its send runs is the one these images belong to.
    pub fn note_images_sent(&self, chat: &ChatId, attachments: &[Attachment]) {
        let message = {
            let app = lock(&self.app);
            app.chats
                .state(chat)
                .and_then(|thread| thread.text_items().next_back())
                .map(|message| message.id.clone())
        };
        if let Some(message) = message {
            self.images.bind(chat.as_str(), &message, attachments);
        }
    }

    /// The chat the composer belongs to, taken off the lock before any image is
    /// read.
    fn foreground(&self) -> Option<ChatId> {
        lock(&self.app).chats.foreground().cloned()
    }
}
