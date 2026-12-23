//! The tailnet base URL of an agent machine: `https` only, no credentials, no
//! query or fragment, no control characters.

use crate::error::HubError;

/// A validated tailnet base URL, normalized without a trailing slash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TailnetUrl(String);

impl TailnetUrl {
    /// Validate and normalize an `https://` base URL.
    pub fn parse(raw: &str) -> Result<Self, HubError> {
        let invalid = HubError::InvalidTailnetUrl;
        if raw.is_empty() || raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err(invalid);
        }
        let rest = raw.strip_prefix("https://").ok_or(invalid)?;
        if rest.is_empty() || rest.contains('@') || rest.contains('?') || rest.contains('#') {
            return Err(invalid);
        }
        let authority = rest.split('/').next().unwrap_or("");
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        if !valid_host(host) {
            return Err(invalid);
        }
        if let Some(port) = port {
            if !valid_port(port) {
                return Err(invalid);
            }
        }
        let path = &rest[authority.len()..];
        if path
            .split('/')
            .any(|segment| segment == ".." || segment == ".")
        {
            return Err(invalid);
        }
        Ok(Self(raw.trim_end_matches('/').to_owned()))
    }

    /// The URL with no trailing slash.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A host made of dot-separated labels: ASCII alphanumerics and hyphens, no
/// empty label, and every label carrying at least one alphanumeric (`.` or `-`
/// alone is not a routable hostname).
fn valid_host(host: &str) -> bool {
    // A canonical absolute name may end in one dot (`laptop.tailnet.ts.net.`);
    // it is the same host, so the terminal dot is not a label.
    let host = host.strip_suffix('.').unwrap_or(host);
    !host.is_empty()
        && host.split('.').all(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && label.bytes().any(|b| b.is_ascii_alphanumeric())
        })
}

/// A TCP port: digits only and inside the 16-bit range (1..=65535).
fn valid_port(port: &str) -> bool {
    if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    matches!(port.parse::<u32>(), Ok(1..=65535))
}

#[cfg(test)]
mod tests;
