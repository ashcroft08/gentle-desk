//! The images the user attached to a chat: read HERE, once - from the path
//! Tauri's own drop event named, or from the clipboard's bitmap when the user
//! pasted a screenshot - and held until that chat's send takes them.
//!
//! Four rules, and this module is all of them:
//!
//! - The web side sends PATHS and nothing else. It never holds a file's bytes,
//!   because a browser's `File` has no path to give Rust in the first place; the
//!   shell reads the file, checks its extension and its size, and answers with a
//!   name and a preview URL.
//! - A pasted screenshot has no file and no path at all: the shell reads the
//!   clipboard's bitmap, encodes it as a PNG here, and serves its thumbnail from
//!   the bytes it already holds.
//! - A chat's images belong to that chat and to its next send only, so a send
//!   for another chat carries none of them (S5).
//! - The send is where they become pi's own `images` field, with the path - or,
//!   for a pasted image, its own name - left in the text so the shell's
//!   transcript reads the same ([`with_attachments`]).
//!
//! Nothing here touches the user's pi folder (S6): the only files read are the
//! ones the drop named, plus - for a thumbnail - the same file again.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use gentle_app::ChatCommand;
use gentle_core::i18n::{messages, Language};
use gentle_core::rpc::{base64, ImageContent, RpcCommand};

use crate::clipboard::Bitmap;
use crate::contract::ImageView;

/// The most images one message carries (pi's terminal client's own cap).
pub const MAX_IMAGES: usize = 8;

/// The most one message's images may add up to: 64 MB, as pi's terminal client
/// caps it. A file larger than this alone is refused without being read.
pub const MAX_TOTAL: u64 = 64 * 1024 * 1024;

/// The scheme the webview loads a thumbnail from: the shell's own, so a page can
/// never name a file the user did not drop.
pub const SCHEME: &str = "gentle-image";

/// How many attached images keep a servable preview. A very long session drops
/// the oldest thumbnails, which then simply draw nothing.
const MAX_SERVED: usize = 256;

/// The four image types a message can carry, and the MIME type each one travels
/// as in pi's `images` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mime {
    Png,
    Jpeg,
    Webp,
    Gif,
}

impl Mime {
    /// The type an extension names, case-insensitively. Only these are images a
    /// message may carry; every other file is refused by name.
    pub fn of_extension(extension: &str) -> Option<Self> {
        match extension.to_ascii_lowercase().as_str() {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "webp" => Some(Self::Webp),
            "gif" => Some(Self::Gif),
            _ => None,
        }
    }

    /// The MIME type pi's `images` field carries.
    pub fn essence(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Gif => "image/gif",
        }
    }
}

/// The document types the phone may upload into the app-owned folder
/// (phone-attachments S4; T3), recognized by their extension and proved by
/// their bytes in [`crate::phone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentType {
    Pdf,
    Txt,
    Md,
    Csv,
    Json,
    Docx,
    Xlsx,
}

impl DocumentType {
    /// The type an extension names, case-insensitively. Only these are document
    /// types this app accepts.
    pub fn of_extension(extension: &str) -> Option<Self> {
        match extension.to_ascii_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "txt" => Some(Self::Txt),
            "md" => Some(Self::Md),
            "csv" => Some(Self::Csv),
            "json" => Some(Self::Json),
            "docx" => Some(Self::Docx),
            "xlsx" => Some(Self::Xlsx),
            _ => None,
        }
    }

    /// The safe extension the stored file takes: always this lowercase one,
    /// never a segment from the phone's display name.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Txt => "txt",
            Self::Md => "md",
            Self::Csv => "csv",
            Self::Json => "json",
            Self::Docx => "docx",
            Self::Xlsx => "xlsx",
        }
    }

    /// The MIME type the preview scheme names it with.
    pub fn essence(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Txt => "text/plain",
            Self::Md => "text/markdown",
            Self::Csv => "text/csv",
            Self::Json => "application/json",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        }
    }
}

/// What one pending attachment is: an image pi's `images` field carries, or a
/// document that travels by path only (phone-attachments S4; T3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentKind {
    Image(Mime),
    Document(DocumentType),
}

impl AttachmentKind {
    /// The MIME type of the bytes, for the preview scheme and the answer.
    pub fn essence(self) -> &'static str {
        match self {
            Self::Image(mime) => mime.essence(),
            Self::Document(document) => document.essence(),
        }
    }

    /// Whether this attachment is an image pi's `images` field takes.
    pub fn is_image(self) -> bool {
        matches!(self, Self::Image(_))
    }

    /// Whether this attachment is a phone document in the app-owned folder.
    pub fn is_document(self) -> bool {
        matches!(self, Self::Document(_))
    }
}

/// One attachment a chat holds, already read: the send needs its bytes, the
/// composer needs its name, and the prompt names where it came from.
#[derive(Debug, Clone)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    /// The file the user dropped or picked, and `None` for an image the shell
    /// read itself - a pasted screenshot - which has no file behind it. A
    /// document always has the real file in the phone's owned folder.
    pub path: Option<PathBuf>,
    pub mime: AttachmentKind,
    pub size: u64,
    /// The whole image, base64 encoded: pi's `images` field carries it this way.
    /// Empty for a document, which travels by path in the prompt text only.
    pub data: String,
}

impl Attachment {
    /// What the prompt names under the text: the path the image came from, or its
    /// own name when it came from the clipboard and has no path to name.
    fn origin(&self) -> String {
        match &self.path {
            Some(path) => path.display().to_string(),
            None => self.name.clone(),
        }
    }
}

/// One image as the composer and the thread draw it: a name and where the
/// webview loads its thumbnail from, never any of its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRef {
    pub id: String,
    pub name: String,
    pub preview_url: String,
}

/// Why a byte attachment could not be added to its chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachError {
    /// The chat already holds [`MAX_IMAGES`] pending images.
    Count,
    /// The image would take the chat past [`MAX_TOTAL`].
    Weight,
}

/// How many characters and bytes a display name from outside (the phone's
/// upload) may keep: the name is only ever drawn, never used as a path.
const MAX_DISPLAY_NAME_CHARS: usize = 120;
const MAX_DISPLAY_NAME_BYTES: usize = 160;

/// The images of one run, per chat.
#[derive(Debug, Default)]
pub struct Images {
    inner: Mutex<Inner>,
}

#[derive(Debug, Default)]
struct Inner {
    /// The images each chat attached and has not sent yet, in attach order.
    pending: HashMap<String, Vec<Attachment>>,
    /// The attachments of each chat's queued prompts, in queue order: one entry
    /// per waiting prompt (an empty list for a prompt with no images) so a
    /// release takes exactly its own group (composer-queued-redesign S2).
    queued: HashMap<String, VecDeque<(u32, Vec<Attachment>)>>,
    /// The images each chat already sent, per message id, oldest message first.
    sent: HashMap<String, VecDeque<SentMessage>>,
    /// Where each attached image is served from. Only ids the user's own drops
    /// created are ever in here: a page cannot name a file.
    served: HashMap<String, Served>,
    /// The served ids in attach order, so the table stays bounded.
    order: VecDeque<String>,
    /// Why the last attach refused something, as `ViewState.images_notice`
    /// carries it. Cleared by the next attach that takes everything.
    notice: Option<String>,
    /// The number the next image id takes. Ids are never reused, so a removed
    /// image's id never names another one.
    next: u64,
}

#[derive(Debug)]
struct SentMessage {
    message: String,
    images: Vec<ImageRef>,
}

/// Where one image's preview comes from: the file a drop named, read again on
/// every request so the thumbnail follows the disk, or the bytes the shell read
/// itself - a paste - held here because there is no file to ask.
#[derive(Debug, Clone)]
enum Source {
    File(PathBuf),
    Held(Arc<Vec<u8>>),
}

#[derive(Debug)]
struct Served {
    source: Source,
    mime: AttachmentKind,
}

impl Images {
    /// Attaches the files the drop named to `chat`, refusing what it cannot
    /// take with one plain sentence each, in `language`. A refusal attaches
    /// nothing of that file; the rest of the drop still arrives.
    ///
    /// The files are read under the lock: a drop is the user's own pace, and the
    /// read is bounded by [`MAX_TOTAL`], so a slice that waits for it waits for
    /// a disk read of at most that.
    pub fn attach(&self, language: Language, chat: &str, paths: &[String]) {
        if paths.is_empty() {
            return;
        }
        let mut inner = self.inner();
        let mut held = inner.pending.get(chat).map_or(0, Vec::len);
        let mut bytes: u64 = inner
            .pending
            .get(chat)
            .map_or(0, |held| held.iter().map(|image| image.size).sum());
        let mut accepted: Vec<Attachment> = Vec::new();
        let mut refusals: Vec<String> = Vec::new();
        for path in paths {
            let id = inner.next_id();
            match read(language, path, id, held, bytes) {
                Ok(attachment) => {
                    held += 1;
                    bytes = bytes.saturating_add(attachment.size);
                    accepted.push(attachment);
                }
                Err(reason) => refusals.push(reason),
            }
        }
        for attachment in &accepted {
            if let Some(path) = &attachment.path {
                inner.serve(&attachment.id, attachment.mime, Source::File(path.clone()));
            }
        }
        if !accepted.is_empty() {
            inner
                .pending
                .entry(chat.to_owned())
                .or_default()
                .extend(accepted);
        }
        inner.notice = (!refusals.is_empty()).then(|| refusals.join(" "));
    }

    /// Attaches one image whose bytes the shell read itself - the clipboard's
    /// bitmap, already encoded as a PNG (S1) - to `chat`. It has no file and no
    /// path, so its name says where it came from and its thumbnail is served from
    /// the bytes held here.
    ///
    /// The cap is the message's, exactly as it is for a drop: a refusal says why,
    /// in `language`, and attaches nothing.
    pub fn attach_bytes(&self, language: Language, chat: &str, png: Vec<u8>) {
        let mut inner = self.inner();
        let (id, number) = inner.next_image();
        let name = format!("pasted image {number}.png");
        match inner.place_bytes(chat, id, &name, Mime::Png, png) {
            Ok(()) => inner.notice = None,
            Err(error) => inner.notice = Some(attach_notice(language, &name, error)),
        }
    }

    /// Attaches one image whose bytes came from a file-less source (a pasted
    /// screenshot, or the phone's validated upload) to `chat`, carrying its real
    /// [`Mime`] and a sanitized display `name` that is never used as a path.
    ///
    /// The cap is the message's, exactly as it is for a drop: a refusal attaches
    /// nothing and says which cap stopped it. The answer is the attachment's id.
    pub fn attach_bytes_named(
        &self,
        language: Language,
        chat: &str,
        name: &str,
        mime: Mime,
        bytes: Vec<u8>,
    ) -> Result<String, AttachError> {
        let mut inner = self.inner();
        let name = display_name(name, format!("image.{}", image_extension(mime)));
        let (id, _number) = inner.next_image();
        match inner.place_bytes(chat, id.clone(), &name, mime, bytes) {
            Ok(()) => {
                inner.notice = None;
                Ok(id)
            }
            Err(error) => {
                inner.notice = Some(attach_notice(language, &name, error));
                Err(error)
            }
        }
    }

    /// Attaches one phone document whose validated bytes were written to the
    /// app-owned folder (phone-attachments S4; T3). It is stored as a real
    /// path attachment with sanitized display `name`; the message caps are the
    /// same eight and 64 MiB envelope the images use.
    pub fn attach_document(
        &self,
        language: Language,
        chat: &str,
        name: &str,
        document: DocumentType,
        path: PathBuf,
        size: u64,
    ) -> Result<String, AttachError> {
        let mut inner = self.inner();
        let name = display_name(name, format!("document.{}", document.extension()));
        let (id, _number) = inner.next_document();
        match inner.place_document(chat, id.clone(), &name, document, path, size) {
            Ok(()) => {
                inner.notice = None;
                Ok(id)
            }
            Err(error) => {
                inner.notice = Some(attach_notice(language, &name, error));
                Err(error)
            }
        }
    }

    /// Whether `chat` has room for one more attachment of `size` bytes, checked
    /// before a document is written so a refused message never touches the disk.
    pub fn check_room(&self, chat: &str, size: u64) -> Result<(), AttachError> {
        self.inner().room(chat, size)
    }

    /// Takes every image `chat` holds, for the send that is running now.
    ///
    /// A queued prompt's group comes first (FIFO with the chat's queue); when
    /// no prompt waits, the composer's pending attachments are the send's.
    pub fn take(&self, chat: &str) -> Vec<Attachment> {
        let mut inner = self.inner();
        let mut empty = false;
        let parked = if let Some(groups) = inner.queued.get_mut(chat) {
            let item = groups.pop_front();
            empty = groups.is_empty();
            item
        } else {
            None
        };
        if empty {
            inner.queued.remove(chat);
        }
        if let Some((_id, attachments)) = parked {
            return attachments;
        }
        inner.pending.remove(chat).unwrap_or_default()
    }

    /// Parks `chat`'s pending attachments under the id of a prompt that just
    /// queued: the composer stops drawing them and they travel with their own
    /// prompt (composer-queued-redesign S2). An empty group still parks, so the
    /// queue order stays aligned even for a prompt with no images.
    pub fn park(&self, chat: &str, id: u32) {
        let mut inner = self.inner();
        let attachments = inner.pending.remove(chat).unwrap_or_default();
        inner
            .queued
            .entry(chat.to_owned())
            .or_default()
            .push_back((id, attachments));
    }

    /// Takes the parked attachments of one waiting prompt back into the
    /// composer's pending list, at the FRONT so the `[img#N]` markers restored
    /// with its text keep naming the same images (composer-queued-redesign S2).
    pub fn unpark(&self, chat: &str, id: u32) -> bool {
        let mut inner = self.inner();
        let removed = inner.queued.get_mut(chat).and_then(|groups| {
            let at = groups.iter().position(|(known, _)| *known == id)?;
            groups.remove(at)
        });
        let Some((_id, attachments)) = removed else {
            return false;
        };
        let mut held = inner.pending.remove(chat).unwrap_or_default();
        let mut restored = attachments;
        restored.append(&mut held);
        if !restored.is_empty() {
            inner.pending.insert(chat.to_owned(), restored);
        }
        true
    }

    /// Drops the parked attachments of a chat whose queue was cancelled or
    /// whose chat closed (Abort and Close), so nothing leaks behind.
    pub fn drop_queued(&self, chat: &str) {
        self.inner().queued.remove(chat);
    }

    /// Drops every chat's parked attachments (Close all chats).
    pub fn drop_all_queued(&self) {
        self.inner().queued.clear();
    }

    /// Moves everything `chat` holds to the id it takes when a NEW chat's child
    /// reports its session file (`Input::ChatRekeyed`, composer-dock L12): the
    /// images attached but not yet sent, and the thumbnails of the messages it
    /// already sent.
    ///
    /// A chat is the same chat under its stored id, and the child answers
    /// `get_state` a few seconds after the first send - exactly the window in
    /// which the composer holds an attachment and the thread draws a thumbnail.
    /// Moving them is what keeps that image unsent but attached, instead of
    /// vanishing from a chat the user is still looking at. The id the chat left
    /// keeps nothing: a moved slice leaves no orphan key behind. A `to` that
    /// already holds images (the same session opened twice) keeps its own first -
    /// the move is refused long before here - so nothing of another chat's is
    /// overwritten.
    pub fn rekey(&self, from: &str, to: &str) {
        if from == to {
            return;
        }
        let mut inner = self.inner();
        if let Some(held) = inner.pending.remove(from) {
            inner.pending.entry(to.to_owned()).or_default().extend(held);
        }
        if let Some(held) = inner.queued.remove(from) {
            inner.queued.entry(to.to_owned()).or_default().extend(held);
        }
        if let Some(sent) = inner.sent.remove(from) {
            let mut kept = inner.sent.remove(to).unwrap_or_default();
            kept.extend(sent);
            inner.sent.insert(to.to_owned(), kept);
        }
    }

    /// What `chat` holds, as the composer draws it.
    pub fn pending(&self, chat: &str) -> Vec<ImageRef> {
        self.inner()
            .pending
            .get(chat)
            .map(|held| held.iter().map(image_ref).collect())
            .unwrap_or_default()
    }

    /// Remembers that `message` of `chat` was sent with these images, so the
    /// thread can draw the same thumbnails it showed in the composer.
    pub fn bind(&self, chat: &str, message: &str, attachments: &[Attachment]) {
        if attachments.is_empty() {
            return;
        }
        let mut inner = self.inner();
        let sent = inner.sent.entry(chat.to_owned()).or_default();
        sent.push_back(SentMessage {
            message: message.to_owned(),
            images: attachments.iter().map(image_ref).collect(),
        });
        // Only the messages a push can still carry need their images.
        while sent.len() > crate::view::MESSAGES_PUSHED {
            sent.pop_front();
        }
    }

    /// The images `chat` sent, per message id.
    pub fn sent(&self, chat: &str) -> HashMap<String, Vec<ImageRef>> {
        self.inner()
            .sent
            .get(chat)
            .map(|sent| {
                sent.iter()
                    .map(|entry| (entry.message.clone(), entry.images.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Takes one image of the drop away before it is sent. Answers whether the
    /// id named an image that was waiting.
    pub fn remove(&self, id: &str) -> bool {
        let mut inner = self.inner();
        for held in inner.pending.values_mut() {
            if let Some(at) = held.iter().position(|image| image.id == id) {
                held.remove(at);
                return true;
            }
        }
        false
    }

    /// Takes one pending image of `chat` away by id, leaving every other chat's
    /// attachments untouched. Answers whether `id` named one of that chat's
    /// waiting images.
    pub fn remove_from(&self, chat: &str, id: &str) -> Option<Attachment> {
        let mut inner = self.inner();
        let held = inner.pending.get_mut(chat)?;
        let at = held.iter().position(|image| image.id == id)?;
        Some(held.remove(at))
    }

    /// Drops every pending or served attachment whose file is one of `paths`,
    /// across every chat (phone-attachments T5 F1): called after retention
    /// deletes old phone documents so a later send names only existing files.
    /// Image attachments have no path and are never touched.
    pub fn drop_missing(&self, paths: &[PathBuf]) {
        if paths.is_empty() {
            return;
        }
        let mut inner = self.inner();
        for held in inner.pending.values_mut() {
            held.retain(|attachment| {
                attachment
                    .path
                    .as_ref()
                    .is_none_or(|path| !paths.iter().any(|gone| gone == path))
            });
        }
        inner.pending.retain(|_, held| !held.is_empty());
        let gone_ids: Vec<String> = inner
            .served
            .iter()
            .filter(|(_id, served)| match &served.source {
                Source::File(path) => paths.iter().any(|gone| gone == path),
                Source::Held(_) => false,
            })
            .map(|(id, _served)| id.clone())
            .collect();
        for id in &gone_ids {
            inner.served.remove(id);
        }
        if !gone_ids.is_empty() {
            inner.order.retain(|id| !gone_ids.contains(id));
        }
    }

    /// Why the last attach refused something, as one line.
    pub fn notice(&self) -> Option<String> {
        self.inner().notice.clone()
    }

    /// The bytes of one attached image, for the preview scheme: its type and what
    /// the file holds right now, or the bytes a paste already has. `None` for an
    /// id this run never attached, so no request can name a file.
    pub fn read(&self, id: &str) -> Option<(&'static str, Vec<u8>)> {
        let (source, mime) = {
            let inner = self.inner();
            let served = inner.served.get(id)?;
            (served.source.clone(), served.mime)
        };
        let bytes = match source {
            Source::File(path) => std::fs::read(path).ok()?,
            Source::Held(bytes) => (*bytes).clone(),
        };
        Some((mime.essence(), bytes))
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

impl From<ImageRef> for ImageView {
    /// The contract names the same three things the store holds, and nothing of
    /// the file itself.
    fn from(image: ImageRef) -> Self {
        Self {
            id: image.id,
            name: image.name,
            preview_url: image.preview_url,
        }
    }
}

impl Inner {
    /// The message caps shared by images and documents: at most [`MAX_IMAGES`]
    /// attachments, and at most [`MAX_TOTAL`] bytes together.
    fn room(&self, chat: &str, weight: u64) -> Result<(), AttachError> {
        let held = self.pending.get(chat).map_or(0, Vec::len);
        let total: u64 = self
            .pending
            .get(chat)
            .map_or(0, |held| held.iter().map(|image| image.size).sum());
        if held >= MAX_IMAGES {
            return Err(AttachError::Count);
        }
        if weight > MAX_TOTAL || total.saturating_add(weight) > MAX_TOTAL {
            return Err(AttachError::Weight);
        }
        Ok(())
    }

    /// Places one file-less image in `chat` under the message's caps, holding the
    /// bytes in memory and serving them from there: no path exists to write or
    /// read.
    fn place_bytes(
        &mut self,
        chat: &str,
        id: String,
        name: &str,
        mime: Mime,
        bytes: Vec<u8>,
    ) -> Result<(), AttachError> {
        let weight = bytes.len() as u64;
        self.room(chat, weight)?;
        let data = Arc::new(bytes);
        let kind = AttachmentKind::Image(mime);
        let attachment = Attachment {
            id: id.clone(),
            name: name.to_owned(),
            path: None,
            mime: kind,
            size: weight,
            data: base64::encode(&data),
        };
        self.serve(&id, kind, Source::Held(Arc::clone(&data)));
        self.pending
            .entry(chat.to_owned())
            .or_default()
            .push(attachment);
        Ok(())
    }

    /// Places one phone document in `chat`, whose bytes already live at `path`
    /// in the app-owned folder, under the same message caps as images. It is
    /// served as a file source so the store, send and remove routes pick it up
    /// exactly like an image.
    fn place_document(
        &mut self,
        chat: &str,
        id: String,
        name: &str,
        document: DocumentType,
        path: PathBuf,
        size: u64,
    ) -> Result<(), AttachError> {
        self.room(chat, size)?;
        let kind = AttachmentKind::Document(document);
        let attachment = Attachment {
            id: id.clone(),
            name: name.to_owned(),
            path: Some(path.clone()),
            mime: kind,
            size,
            data: String::new(),
        };
        self.serve(&id, kind, Source::File(path));
        self.pending
            .entry(chat.to_owned())
            .or_default()
            .push(attachment);
        Ok(())
    }

    /// The id and the number the next image takes, minted even for one that is
    /// refused, so an id never names two images. A pasted image has no file name
    /// of its own, so its number is what names it.
    fn next_image(&mut self) -> (String, u64) {
        self.next += 1;
        (format!("img-{}", self.next), self.next)
    }

    /// The same counter for a phone document, with its own id namespace so an
    /// image id and a document id can never collide.
    fn next_document(&mut self) -> (String, u64) {
        self.next += 1;
        (format!("doc-{}", self.next), self.next)
    }

    fn next_id(&mut self) -> String {
        self.next_image().0
    }

    /// Records where `id`'s preview is served from, dropping the oldest one when
    /// the table is full.
    fn serve(&mut self, id: &str, mime: AttachmentKind, source: Source) {
        if self.served.len() >= MAX_SERVED {
            if let Some(oldest) = self.order.pop_front() {
                self.served.remove(&oldest);
            }
        }
        self.order.push_back(id.to_owned());
        self.served.insert(id.to_owned(), Served { source, mime });
    }
}

/// The plain sentence a refused byte attachment carries in the notice, exactly
/// as the drop's own refusals do.
fn attach_notice(language: Language, name: &str, error: AttachError) -> String {
    match error {
        AttachError::Count => messages::image_count(language, name, MAX_IMAGES),
        AttachError::Weight => messages::image_weight(language, name, MAX_TOTAL / (1024 * 1024)),
    }
}

/// One attachment's display name with any path, control character and excess
/// length removed. A name that leaves nothing usable falls back to `fallback`.
/// The result is only ever drawn and named in the prompt: it is never a
/// filesystem path.
fn display_name(raw: &str, fallback: String) -> String {
    let segment = raw
        .rsplit(['/', '\\'])
        .find(|part| !part.is_empty())
        .unwrap_or_default();
    let filtered: String = segment
        .chars()
        .filter(|glyph| !glyph.is_control())
        .collect();
    let mut name = String::new();
    for (chars, glyph) in filtered.trim().chars().enumerate() {
        if chars >= MAX_DISPLAY_NAME_CHARS || name.len() + glyph.len_utf8() > MAX_DISPLAY_NAME_BYTES
        {
            break;
        }
        name.push(glyph);
    }
    let name = name.trim_end();
    if name.is_empty() || name == "." || name == ".." {
        fallback
    } else {
        name.to_owned()
    }
}

fn image_extension(mime: Mime) -> &'static str {
    match mime {
        Mime::Png => "png",
        Mime::Jpeg => "jpg",
        Mime::Webp => "webp",
        Mime::Gif => "gif",
    }
}

/// Where the webview loads one thumbnail from. The form differs per platform
/// (Tauri serves a custom scheme as `http://<scheme>.localhost` on Windows and
/// as `<scheme>://localhost` elsewhere), so the shell builds it and the page
/// only draws what it is given.
pub fn preview_url(id: &str) -> String {
    if cfg!(windows) {
        format!("http://{SCHEME}.localhost/{id}")
    } else {
        format!("{SCHEME}://localhost/{id}")
    }
}

/// The send this command is, with `attachments` merged into it: the text gains
/// the path of every image, so the shell's own transcript reads the same, and
/// pi's `images` field carries the image itself.
///
/// The command is returned untouched when the chat attached nothing, when it is
/// not a send, and when it is a send of something other than a prompt (a dialog
/// answer), so every prompt without images stays byte identical.
pub fn with_attachments(command: ChatCommand, attachments: Vec<Attachment>) -> ChatCommand {
    if attachments.is_empty() {
        return command;
    }
    let ChatCommand::Send { chat, rpc } = command else {
        return command;
    };
    let Some(message) = rpc.prompt_text().map(str::to_owned) else {
        return ChatCommand::Send { chat, rpc };
    };
    let images: Vec<ImageContent> = attachments
        .iter()
        .filter_map(|attachment| match attachment.mime {
            AttachmentKind::Image(mime) => Some(ImageContent {
                mime_type: mime.essence().to_owned(),
                data: attachment.data.clone(),
            }),
            AttachmentKind::Document(_) => None,
        })
        .collect();
    ChatCommand::Send {
        chat,
        rpc: RpcCommand::prompt_with_images(prompt_text(&message, &attachments), images),
    }
}

/// The PNG pi's `images` field carries, encoded from one clipboard bitmap
/// (T2, S1): raw pixels are not a format pi takes, and a pasted screenshot has to
/// travel as the same kind of image the clip attaches. It runs on the thread that
/// asked, from the bytes already read, with the `png` crate the lock holds.
pub fn png_of(bitmap: &Bitmap) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, bitmap.width as u32, bitmap.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|error| format!("the pasted image could not be encoded: {error}"))?;
        writer
            .write_image_data(&bitmap.rgba)
            .map_err(|error| format!("the pasted image could not be encoded: {error}"))?;
        writer
            .finish()
            .map_err(|error| format!("the pasted image could not be encoded: {error}"))?;
    }
    Ok(bytes)
}

/// What the user typed, and under it one line per image naming its path: the
/// conversation reads the same in the shell's transcript as it does here.
fn prompt_text(message: &str, attachments: &[Attachment]) -> String {
    let lines: Vec<String> = attachments
        .iter()
        .map(|attachment| match attachment.mime {
            AttachmentKind::Image(_) => format!("Attached image: {}", attachment.origin()),
            AttachmentKind::Document(_) => format!("Attached file: {}", attachment.origin()),
        })
        .collect();
    format!("{message}\n\n{}", lines.join("\n"))
}

/// One image as the contract draws it.
fn image_ref(attachment: &Attachment) -> ImageRef {
    ImageRef {
        id: attachment.id.clone(),
        name: attachment.name.clone(),
        preview_url: preview_url(&attachment.id),
    }
}

/// Reads and checks one dropped file, refusing in `language`. `held` and `bytes`
/// are what the chat holds already, so the cap is the message's, never the
/// drop's.
fn read(
    language: Language,
    path: &str,
    id: String,
    held: usize,
    bytes: u64,
) -> Result<Attachment, String> {
    let path = Path::new(path);
    let name = file_name(path);
    let mime = path
        .extension()
        .and_then(|extension| extension.to_str())
        .and_then(Mime::of_extension)
        .ok_or_else(|| messages::image_not_an_image(language, &name))?;
    let metadata = match std::fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(messages::image_missing(language, &name))
        }
        Err(_) => return Err(messages::image_unreadable(language, &name)),
    };
    if metadata.is_dir() {
        return Err(messages::image_is_folder(language, &name));
    }
    if held >= MAX_IMAGES {
        return Err(messages::image_count(language, &name, MAX_IMAGES));
    }
    let size = metadata.len();
    if size > MAX_TOTAL || bytes.saturating_add(size) > MAX_TOTAL {
        return Err(messages::image_weight(
            language,
            &name,
            MAX_TOTAL / (1024 * 1024),
        ));
    }
    // Read once, here: the file that disappeared between the metadata and this
    // read is refused like any other it cannot read.
    let contents = std::fs::read(path).map_err(|_| messages::image_unreadable(language, &name))?;
    Ok(Attachment {
        id,
        name,
        path: Some(path.to_path_buf()),
        mime: AttachmentKind::Image(mime),
        size: contents.len() as u64,
        data: base64::encode(&contents),
    })
}

/// The file's own name, for the sentence and for the thumbnail's text.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}
