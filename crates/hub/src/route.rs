//! Route resolution: `api/m/<machine-id>/<rest>` becomes the target machine and
//! the path forwarded to that agent, and everything else is refused.

use crate::error::HubError;
use crate::machine_id::MachineId;
use crate::registry::MachineRegistry;

/// Where a machine route points: the registered machine and the agent path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedRoute {
    /// The registered machine this call targets.
    pub machine_id: MachineId,
    /// The path to call on that agent, always starting with `/`.
    pub agent_path: String,
}

/// Resolve `api/m/<machine-id>/<rest>` against `registry`.
pub fn resolve(path: &str, registry: &MachineRegistry) -> Result<ResolvedRoute, HubError> {
    if path.chars().any(char::is_control) {
        return Err(HubError::RouteControlByte);
    }
    let (raw_path, query) = match path.split_once('?') {
        Some((head, rest)) => (head, Some(rest)),
        None => (path, None),
    };
    let path_only = raw_path.strip_prefix('/').unwrap_or(raw_path);
    validate_path(path_only)?;

    let rest = path_only
        .strip_prefix("api/m/")
        .ok_or(HubError::RouteNotMachine)?;
    let (id_segment, tail) = rest.split_once('/').ok_or(HubError::RouteNotMachine)?;
    if id_segment.is_empty() || tail.is_empty() || tail.starts_with('/') {
        return Err(HubError::RouteNotMachine);
    }
    let machine_id = MachineId::parse(id_segment).map_err(|_| HubError::UnknownMachine)?;
    if registry.get(&machine_id).is_none() {
        return Err(HubError::UnknownMachine);
    }
    let mut agent_path = format!("/{tail}");
    if let Some(query) = query {
        agent_path.push('?');
        agent_path.push_str(query);
    }
    Ok(ResolvedRoute {
        machine_id,
        agent_path,
    })
}

/// Reject control bytes, traversal attempts and malformed escapes in the path
/// component only; query values belong to the agent route.
fn validate_path(path: &str) -> Result<(), HubError> {
    if has_encoded_separator(path) {
        return Err(HubError::RouteTraversal);
    }
    let decoded = percent_decode(path)?;
    if decoded.iter().any(|byte| *byte < 0x20 || *byte == 0x7f) {
        return Err(HubError::RouteControlByte);
    }
    if decoded.contains(&b'\\') {
        return Err(HubError::RouteTraversal);
    }
    if decoded
        .split(|byte| *byte == b'/')
        .any(|segment| segment == b".." || segment == b".")
    {
        return Err(HubError::RouteTraversal);
    }
    Ok(())
}

fn has_encoded_separator(path: &str) -> bool {
    path.as_bytes().windows(3).any(|window| {
        window[0] == b'%'
            && matches!(
                (
                    window[1].to_ascii_lowercase(),
                    window[2].to_ascii_lowercase()
                ),
                (b'2', b'f') | (b'5', b'c')
            )
    })
}

fn percent_decode(path: &str) -> Result<Vec<u8>, HubError> {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err(HubError::RouteInvalid);
            }
            let high = hex_value(bytes[index + 1]).ok_or(HubError::RouteInvalid)?;
            let low = hex_value(bytes[index + 2]).ok_or(HubError::RouteInvalid)?;
            out.push(high * 16 + low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
