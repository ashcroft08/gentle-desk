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
            Self::ContentType => 415,
            Self::LengthRequired => 411,
            Self::BodyTooLarge => 413,
            Self::HeadTooLarge => 431,
            Self::Timeout => 408,
            Self::Malformed => 400,
            Self::Busy | Self::Tailnet(_) => 503,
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
            Self::SameSite => "a change must come from this page",
            Self::Origin => "a change must come from this page",
            Self::ContentType => "a body must be JSON",
            Self::LengthRequired => "a body must state its length",
            Self::BodyTooLarge => "the body is larger than this bridge accepts",
            Self::HeadTooLarge => "the request is larger than this bridge accepts",
            Self::Timeout => "the request did not arrive in time",
            Self::Malformed => "this is not an HTTP request",
            Self::Busy => "the phone bridge is handling as many connections as it allows",
            Self::Tailnet(reason) => reason,
        }
        .to_owned()
    }
}
