use super::{resolve, ResolvedRoute};
use crate::error::HubError;
use crate::machine_id::MachineId;
use crate::registry::MachineRegistry;

fn registry_with(tag: &str) -> (MachineRegistry, MachineId) {
    let mut registry = MachineRegistry::new();
    let id = registry
        .add("Laptop", "https://laptop.tailnet.ts.net", 100)
        .expect("add");
    let _ = MachineId::parse(tag).expect("id");
    (registry, id)
}

#[test]
fn resolves_machine_route_to_id_and_agent_path() {
    let (registry, id) = registry_with("x");
    let path = format!("api/m/{}/api/sessions", id.as_str());
    assert_eq!(
        resolve(&path, &registry),
        Ok(ResolvedRoute {
            machine_id: id.clone(),
            agent_path: "/api/sessions".to_owned(),
        })
    );

    let leading = format!("/api/m/{}/api/sessions", id.as_str());
    assert_eq!(
        resolve(&leading, &registry)
            .expect("leading slash")
            .agent_path,
        "/api/sessions"
    );
}

#[test]
fn preserves_the_query_string() {
    let (registry, id) = registry_with("x");
    let path = format!("api/m/{}/api/chat?id=abc&x=1", id.as_str());
    let route = resolve(&path, &registry).expect("route");
    assert_eq!(route.machine_id, id);
    assert_eq!(route.agent_path, "/api/chat?id=abc&x=1");
}

#[test]
fn rejects_paths_that_are_not_machine_routes() {
    let (registry, id) = registry_with("x");
    for bad in [
        "".to_owned(),
        "api/machines".to_owned(),
        "api/m/".to_owned(),
        format!("api/m/{}", id.as_str()),
        format!("api/m/{}/", id.as_str()),
        format!("api/m//api/ping?x={}", id.as_str()),
        "other/api/m/{}/api/ping".to_owned(),
    ] {
        assert_eq!(
            resolve(&bad, &registry),
            Err(HubError::RouteNotMachine),
            "{bad:?}"
        );
    }
}

#[test]
fn rejects_unknown_ids() {
    let (registry, _) = registry_with("x");
    for bad in ["api/m/missing/api/ping", "api/m/UNKNOWN/api/ping"] {
        assert_eq!(
            resolve(bad, &registry),
            Err(HubError::UnknownMachine),
            "{bad:?}"
        );
    }
}

#[test]
fn rejects_path_traversal_in_any_form() {
    let (registry, id) = registry_with("x");
    let traversal = [
        format!("api/m/{}/api/../secret", id.as_str()),
        format!("api/m/{}/api/%2e%2e/secret", id.as_str()),
        format!("api/m/{}/api/%2E%2E/secret", id.as_str()),
        format!("api/m/{}/api/./secret", id.as_str()),
        format!("api/m/{}/api\\secret", id.as_str()),
        format!("api/m/{}/api/%2fsecret", id.as_str()),
        format!("api/m/{}/api/%5csecret", id.as_str()),
        "api/m/../api/ping".to_owned(),
    ];
    for bad in traversal {
        assert_eq!(
            resolve(&bad, &registry),
            Err(HubError::RouteTraversal),
            "{bad:?}"
        );
    }
}

#[test]
fn rejects_control_bytes_raw_and_encoded() {
    let (registry, id) = registry_with("x");
    for bad in [
        format!("api/m/{}/api/ping\n", id.as_str()),
        format!("api/m/{}/api/ping\u{7f}", id.as_str()),
        format!("api/m/{}/api/%00ping", id.as_str()),
    ] {
        assert_eq!(
            resolve(&bad, &registry),
            Err(HubError::RouteControlByte),
            "{bad:?}"
        );
    }
}

#[test]
fn malformed_percent_escape_is_invalid() {
    let (registry, id) = registry_with("x");
    let bad = format!("api/m/{}/api/%zz", id.as_str());
    assert_eq!(resolve(&bad, &registry), Err(HubError::RouteInvalid));
}

#[test]
fn traversal_in_the_query_value_is_left_to_the_agent() {
    let (registry, id) = registry_with("x");
    let path = format!("api/m/{}/api/file?path=a/../b", id.as_str());
    let route = resolve(&path, &registry).expect("route");
    assert_eq!(route.agent_path, "/api/file?path=a/../b");
}
