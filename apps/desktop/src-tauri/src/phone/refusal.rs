//! One refusal: the status code a refused request is answered with, and the one
//! line of plain text the client is told (phone-access S3).
//!
//! The reason is what makes the bridge debuggable from the phone — the maintainer
//! opens the address and reads why nothing is served — while saying nothing a
//! stranger could use: it never echoes the request, never names the secret, and
//! the wrong prefix is answered with the same `not found` an unknown route is
//! ([`Refusal::Prefix`]).

/// Why a request was refused, one variant per admission layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The peer is not this computer.
    Peer,
    /// `Host` is not a loopback name or this machine's MagicDNS name.
    Host,
    /// `Tailscale-User-Login` is not the tailnet owner.
    Login,
    /// The path carries no valid secret prefix. Answered as a bare 404.
    Prefix,
    /// A request that can change something did not come from this page.
    SameSite,
    /// The same, decided by an `Origin` that names another page.
    Origin,
    /// A body that is not JSON.
    ContentType,
    /// A method this path does not take: every route of this server answers its
    /// own methods and no other (S3, T4).
    Method,
    /// A body that is not what the action it was sent to takes: not JSON, an
    /// unknown or missing field, a value of the wrong type, a blank or too long
    /// prompt, bytes that are not UTF-8 (T4).
    Body,
    /// A chat the app does not have open. Answered as the same bare 404 an unknown
    /// route is, so a scanner learns nothing about which chats exist.
    Chat,
    /// A workspace the app does not know (phone-new-chat S2, T2): an opaque id
    /// that maps to no known workspace is the same bare 404 an unknown route is.
    Workspace,
    /// A chat that cannot take a prompt right now: already waiting for a slot,
    /// coming up with a queued message, or gone (T4).
    ChatBusy,
    /// The chat's agent is mid-turn (working or its prompt already waits for a
    /// working slot). Answered 423, distinct from [`Self::ChatBusy`], so the PWA
    /// can say why the message cannot go right now and when to try again
    /// (phone-resume-dead S2, T1).
    ChatWorking,
    /// The chat has no session file yet (pwa-parity S2): a fresh chat's name
    /// first reaches a file when its child stores the session, so there is
    /// nothing to rename or delete. Answered 409, which on the rename and delete
    /// routes is this code and nothing else.
    NoSessionFile,
    /// The chat's session file could not be changed (pwa-parity S2): the disk
    /// refused the write and the file was left as it was. Answered 500.
    WriteFailed,
    /// The folder name is not one this computer takes (pwa-parity S5): the
    /// desktop's own `folder_name::check` refused it. Answered 400.
    WorkspaceName,
    /// A folder of that name already exists there and is not empty, or is a
    /// file (pwa-parity S5): an existing folder is never overwritten. Answered
    /// 409.
    WorkspaceExists,
    /// The folder could not be created (pwa-parity S5): the parent is gone or
    /// the disk refused. Answered 500.
    WorkspaceFailed,
    /// A question that chat is not waiting on: answered already, or another chat's
    /// (T4).
    StaleDialog,
    /// An answer whose shape is not the one that question takes (T4).
    WrongAnswer,
    /// The live cap leaves no room for another chat on this computer
    /// (phone-sessions S5): every live child is protected, so nothing can be
    /// stopped to make room. Answered 409, which on the `continue` route is the
    /// cap's own code and nothing else - the PWA draws its one sentence from it.
    ChatCap,
    /// A session could not be opened as a chat: this run cannot start a child at
    /// all (phone-sessions S5). Answered 502, a failure of its own - the computer
    /// has room, so it is neither the cap nor a missing session.
    OpenFailed,
    /// A chat already holds the most pending attachments one message takes
    /// (phone-attachments T2). Answered 409.
    AttachmentCap,
    /// An attachment would take the message's images past their total weight
    /// bound (phone-attachments T2). Answered 413.
    AttachmentTooLarge,
    /// A pending attachment id is not in the chat it was asked of
    /// (phone-attachments T2). Answered as the same bare 404 an unknown route is.
    Attachment,
    /// A queued prompt id is not in the chat's queue (pwa-parity S7): the prompt
    /// already went out or was taken. Answered as the same bare 404 an unknown
    /// route is.
    QueuedPrompt,
    /// The app-owned attachments folder is at its file or byte cap
    /// (phone-attachments S4; T3). Answered 507, and nothing is evicted.
    StorageFull,
    /// The app-owned attachments folder could not be read, written or cleaned
    /// (phone-attachments S4; T3). Answered 503, and no path or OS text leaks.
    StorageUnavailable,
    /// More actions at once than the phone may spend (T4).
    TooManyActions,
    /// More push writes at once than the phone may spend (web-push S3, T3).
    TooManyPushes,
    /// The app has not armed what runs actions yet, so nothing was done (T4).
    NotReady,
    /// The app has not armed what lists and reads the STORED sessions yet, so
    /// nothing of them is served (phone-sessions S1, S2): an empty list would
    /// read as "you have no saved sessions".
    SavedUnavailable,
    /// The app has not armed what lists the known workspaces yet (phone-new-chat
    /// S2, T2): an empty list would read as "you have no workspaces".
    WorkspacesUnavailable,
    /// The app has not armed its composer catalog yet (pwa-parity S6): an empty
    /// answer would read as "there are no models to choose from".
    ComposerUnavailable,
    /// The app has not armed the phone's safe settings read yet (pwa-parity S11,
    /// T13a): a default settings object would read as if every preference were
    /// still unset.
    SettingsUnavailable,
    /// A push device id that matches no stored subscription (pwa-parity S11,
    /// T13a). Answered as the same bare 404 an unknown route is.
    PushDevice,
    /// The Web Push switch is OFF (web-push S3, T3): the three push routes
    /// refuse and no key or subscription is generated or stored.
    PushOff,
    /// The Web Push key or subscription file could not be read or written
    /// (web-push S3, T3): nothing of it is served or accepted.
    PushUnavailable,
    /// The phone is reading as many saved sessions as it allows (phone-sessions
    /// S2): the request was not queued behind them.
    ReadBusy,
    /// The phone is running as many workspace searches as it allows, or the one
    /// it asked for passed the deadline (pwa-parity S10, T11): the request was
    /// not queued behind them and no partial result is served. Answered 503.
    SearchBusy,
    /// The D2 CLI is not installed on the computer (pwa-parity S12, T14): the
    /// phone keeps the diagram's source and shows the install note. Answered
    /// 424 Failed Dependency so the PWA can tell it apart from a render failure.
    DiagramMissing,
    /// A diagram could not be rendered (pwa-parity S12, T14): invalid D2 source,
    /// a non-zero CLI exit or an output past the cap. Answered 422, never with
    /// stderr or a path.
    DiagramFailed,
    /// The phone is drawing as many diagrams as it allows, or the one it asked
    /// for passed the deadline or could not spawn its worker/CLI (pwa-parity
    /// S12, T14): nothing was queued and no partial SVG is served. Answered 503.
    DiagramBusy,
    /// A body that states no length this server reads.
    LengthRequired,
    /// A body larger than the bound.
    BodyTooLarge,
    /// A head larger than the bound, or too many headers.
    HeadTooLarge,
    /// The client did not finish its head inside the deadline.
    Timeout,
    /// Not an HTTP request, or one whose meaning is ambiguous.
    Malformed,
    /// Every connection slot the bridge allows is taken.
    Busy,
    /// The tailnet facts could not be read. The reason is the CLI read's own,
    /// because THIS is the case the user must be able to act on: Tailscale is not
    /// installed, or the machine is tagged and has no owner to compare against.
    Tailnet(String),
}

impl Refusal {
    /// The status code this refusal is answered with.
    pub fn status(&self) -> u16 {
        match self {
            Self::Peer | Self::Host | Self::Login | Self::SameSite | Self::Origin => 403,
            Self::Prefix => 404,
            Self::Chat => 404,
            Self::Workspace => 404,
            Self::Attachment => 404,
            Self::QueuedPrompt => 404,
            Self::PushDevice => 404,
            Self::AttachmentCap => 409,
            Self::AttachmentTooLarge => 413,
            Self::StorageFull => 507,
            Self::StorageUnavailable => 503,
            Self::ChatBusy | Self::StaleDialog | Self::ChatCap => 409,
            Self::NoSessionFile => 409,
            Self::WorkspaceExists => 409,
            Self::ChatWorking => 423,
            Self::WriteFailed => 500,
            Self::WorkspaceFailed => 500,
            Self::WorkspaceName => 400,
            Self::DiagramMissing => 424,
            Self::DiagramFailed => 422,
            Self::ContentType => 415,
            Self::OpenFailed => 502,
            Self::LengthRequired => 411,
            Self::BodyTooLarge => 413,
            Self::HeadTooLarge => 431,
            Self::Timeout => 408,
            Self::Malformed => 400,
            Self::Method => 405,
            Self::Body => 400,
            Self::WrongAnswer => 400,
            Self::TooManyActions => 429,
            Self::TooManyPushes => 429,
            Self::Busy | Self::Tailnet(_) | Self::NotReady => 503,
            Self::SavedUnavailable
            | Self::WorkspacesUnavailable
            | Self::ComposerUnavailable
            | Self::SettingsUnavailable
            | Self::ReadBusy
            | Self::SearchBusy
            | Self::DiagramBusy => 503,
            Self::PushOff => 403,
            Self::PushUnavailable => 503,
        }
    }

    /// The one line of plain text the client is told.
    ///
    /// A wrong prefix is told exactly what an unknown route is told, so a scanner
    /// never learns whether it guessed the secret or the route.
    pub fn reason(&self) -> String {
        match self {
            Self::Peer => "only this computer may reach the phone bridge",
            Self::Host => "this address is not this computer",
            Self::Login => "this is not the owner of the tailnet",
            Self::Prefix => "not found",
            Self::Attachment => "not found",
            Self::QueuedPrompt => "not found",
            Self::PushDevice => "not found",
            Self::SameSite => "a change must come from this page",
            Self::Origin => "a change must come from this page",
            Self::ContentType => "a body must be JSON",
            Self::LengthRequired => "a body must state its length",
            Self::BodyTooLarge => "the body is larger than this bridge accepts",
            Self::HeadTooLarge => "the request is larger than this bridge accepts",
            Self::Timeout => "the request did not arrive in time",
            Self::Malformed => "this is not an HTTP request",
            Self::Method => "this path does not take that method",
            Self::Body => "the body is not what this action takes",
            // The same words an unknown route is told, for the same reason.
            Self::Chat => "not found",
            Self::Workspace => "not found",
            Self::ChatBusy => "this chat cannot take a prompt right now",
            Self::ChatWorking => "the agent is working; try again when the turn ends",
            Self::NoSessionFile => "this chat has no session file yet",
            Self::WriteFailed => "the chat's session file could not be changed",
            Self::WorkspaceName => "that name cannot be a folder on this computer",
            Self::WorkspaceExists => "a folder with that name already exists and is not empty",
            Self::WorkspaceFailed => "the folder could not be created on the computer",
            Self::StaleDialog => "that question is no longer waiting",
            Self::WrongAnswer => "the answer does not match the question",
            // One line, and the truth for a phone: from the phone a chat cannot be
            // closed, and the computer already reaps idle chats when it needs the
            // room, so this is only reachable with every live chat busy
            // (phone-sessions S5, L7).
            Self::ChatCap => "your computer has no room for another chat right now",
            Self::AttachmentCap => "this message already has the most attachments it may carry",
            Self::AttachmentTooLarge => "the image is larger than this message accepts",
            Self::StorageFull => "this computer has no room for more uploaded documents right now",
            Self::StorageUnavailable => "the phone's attachment folder is not available right now",
            Self::OpenFailed => "the chat could not be started on the computer",
            Self::TooManyActions => "too many actions at once",
            Self::TooManyPushes => "too many push requests at once",
            Self::NotReady => "the app is not ready for the phone's actions yet",
            Self::SavedUnavailable => "the app is not ready for the phone's saved sessions yet",
            Self::WorkspacesUnavailable => "the app is not ready for the phone's workspaces yet",
            Self::ComposerUnavailable => {
                "the app is not ready for the phone's composer options yet"
            }
            Self::SettingsUnavailable => "the app is not ready for the phone's settings yet",
            Self::PushOff => "web push is off on this computer",
            Self::PushUnavailable => "web push is not available on this computer right now",
            Self::ReadBusy => "the phone is reading as many saved sessions as it allows",
            Self::SearchBusy => "the phone cannot run another search right now",
            Self::DiagramMissing => "D2 is not installed on the computer",
            Self::DiagramFailed => "the diagram could not be rendered",
            Self::DiagramBusy => "the phone cannot draw another diagram right now",
            Self::Busy => "the phone bridge is handling as many connections as it allows",
            Self::Tailnet(reason) => reason,
        }
        .to_owned()
    }
}
