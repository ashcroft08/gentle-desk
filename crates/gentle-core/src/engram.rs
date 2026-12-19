//! Engram's HTTP protocol, pure side: the project, observation and session
//! models plus the decoding rules shared by the bridge and its tests. Nothing
//! here performs I/O.

use serde::{Deserialize, Serialize};

/// One of Engram's projects as `/projects` lists it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectSummary {
    pub name: String,
    #[serde(default)]
    pub observation_count: u64,
    #[serde(default)]
    pub session_count: u64,
    #[serde(default)]
    pub prompt_count: u64,
}

/// Engram's `store.Observation`, limited to the fields the view draws.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Observation {
    pub id: i64,
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub topic_key: Option<String>,
    #[serde(default)]
    pub revision_count: i64,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

/// Engram's `store.SessionSummary`, limited to the fields the view draws.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SessionSummary {
    pub id: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub started_at: String,
    #[serde(default)]
    pub ended_at: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub observation_count: u64,
}

/// Observations the view adds per step while browsing without a search.
pub const RECENT_PAGE: usize = 60;

/// `/projects`' answer: projects with a name, most observations first, then
/// by name. A project without a count has none; a missing list lists none.
pub fn parse_projects(value: serde_json::Value) -> Vec<ProjectSummary> {
    let mut projects: Vec<ProjectSummary> = value["projects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|project| {
            let name = project["name"].as_str().filter(|name| !name.is_empty())?;
            Some(ProjectSummary {
                name: name.to_string(),
                observation_count: project["observation_count"].as_u64().unwrap_or(0),
                session_count: project["session_count"].as_u64().unwrap_or(0),
                prompt_count: project["prompt_count"].as_u64().unwrap_or(0),
            })
        })
        .collect();
    projects.sort_by(|a, b| {
        b.observation_count
            .cmp(&a.observation_count)
            .then_with(|| a.name.cmp(&b.name))
    });
    projects
}

/// The project `/project/current` resolved for the folder, if any.
pub fn parse_project_current(value: serde_json::Value) -> Option<String> {
    value["project"]
        .as_str()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// `/observations/recent` and `/search` both answer observation arrays; a
/// malformed entry is skipped instead of discarding the whole page.
pub fn parse_observations(value: serde_json::Value) -> Vec<Observation> {
    match value {
        serde_json::Value::Array(items) => items
            .into_iter()
            .filter_map(|item| serde_json::from_value(item).ok())
            .collect(),
        _ => Vec::new(),
    }
}

/// `/sessions/recent` answers a session array; malformed entries are skipped.
pub fn parse_sessions(value: serde_json::Value) -> Vec<SessionSummary> {
    match value {
        serde_json::Value::Array(items) => items
            .into_iter()
            .filter_map(|item| serde_json::from_value(item).ok())
            .collect(),
        _ => Vec::new(),
    }
}

/// `/observations/recent` has no offset, so browsing further asks again for
/// the shown count plus one: the probe row only tells whether more exist.
pub fn recent_page(mut items: Vec<Observation>, shown: usize) -> (Vec<Observation>, bool) {
    let more = items.len() > shown;
    items.truncate(shown);
    (items, more)
}

/// Structured sections commonly produced by Engram's `mem_save` format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    What,
    Why,
    Where,
    Learned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentSection {
    pub kind: SectionKind,
    pub body: String,
}

/// Parses Engram's `What` / `Why` / `Where` / `Learned` sections (with or
/// without bold markers). Returns `None` when there is text before the first
/// recognized section or no recognized section at all, so callers fall back
/// to rendering the whole content.
pub fn parse_sections(content: &str) -> Option<Vec<ContentSection>> {
    let mut sections: Vec<ContentSection> = Vec::new();
    let mut current: Option<(SectionKind, Vec<&str>)> = None;

    for line in content.lines() {
        if let Some((kind, rest)) = parse_section_header(line) {
            if let Some((prev_kind, prev_lines)) = current.take() {
                push_section(&mut sections, prev_kind, &prev_lines);
            }
            let first = rest.trim();
            let lines = if first.is_empty() {
                Vec::new()
            } else {
                vec![first]
            };
            current = Some((kind, lines));
        } else if let Some((_, ref mut lines)) = current {
            lines.push(line);
        } else if !line.trim().is_empty() {
            return None;
        }
    }

    if let Some((kind, lines)) = current {
        push_section(&mut sections, kind, &lines);
    }

    (!sections.is_empty()).then_some(sections)
}

fn push_section(out: &mut Vec<ContentSection>, kind: SectionKind, lines: &[&str]) {
    let body = lines.join("\n").trim().to_string();
    if !body.is_empty() {
        out.push(ContentSection { kind, body });
    }
}

fn parse_section_header(line: &str) -> Option<(SectionKind, &str)> {
    let trimmed = line.trim_start();
    let (label, rest) = if let Some(after_open) = trimmed.strip_prefix("**") {
        if let Some((inner, after_close)) = after_open.split_once("**:") {
            (inner, after_close)
        } else if let Some((inner, after_close)) = after_open.split_once(":**") {
            (inner, after_close)
        } else {
            return None;
        }
    } else {
        trimmed.split_once(':')?
    };

    let kind = match label.trim().to_ascii_lowercase().as_str() {
        "what" => SectionKind::What,
        "why" => SectionKind::Why,
        "where" => SectionKind::Where,
        "learned" => SectionKind::Learned,
        _ => return None,
    };
    Some((kind, rest))
}

/// Counts one hard-deleted project reported back from the CLI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeleteCounts {
    pub observations: u64,
    pub prompts: u64,
    pub sessions: u64,
}

/// The arguments of `engram delete project <name> --hard`.
pub fn delete_project_args(name: &str) -> Vec<String> {
    vec![
        "delete".into(),
        "project".into(),
        name.into(),
        "--hard".into(),
    ]
}

/// The arguments of `engram delete session <id>`.
pub fn delete_session_args(id: &str) -> Vec<String> {
    vec!["delete".into(), "session".into(), id.into()]
}

/// Reads the counts from `Project "<name>" hard-deleted: N observation(s),
/// M prompt(s), K session(s)`; an unrecognized wording yields zeros, because
/// the process exiting successfully already proves the deletion happened.
pub fn parse_delete_project_output(stdout: &str) -> DeleteCounts {
    DeleteCounts {
        observations: number_before(stdout, "observation"),
        prompts: number_before(stdout, "prompt"),
        sessions: number_before(stdout, "session"),
    }
}

fn number_before(text: &str, keyword: &str) -> u64 {
    let Some(position) = text.find(keyword) else {
        return 0;
    };
    let digits: String = text[..position]
        .trim_end()
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    digits.parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_parse_counts_and_sort_most_observations_first() {
        let value = serde_json::json!({"count": 4, "projects": [
            {"name": "shop", "observation_count": 3, "session_count": 1, "prompt_count": 2, "directories": ["/w/shop"]},
            {"name": "gentle-ai", "observation_count": 14092},
            {"name": "api", "observation_count": 3},
            {"name": "empty"},
            {"observation_count": 9},
            {"name": "", "observation_count": 9},
            {"name": "gentle-desk", "observation_count": 101, "session_count": 774, "prompt_count": 954},
        ]});
        let projects = parse_projects(value);
        assert_eq!(
            projects
                .iter()
                .map(|p| (
                    p.name.as_str(),
                    p.observation_count,
                    p.session_count,
                    p.prompt_count
                ))
                .collect::<Vec<_>>(),
            [
                ("gentle-ai", 14092, 0, 0),
                ("gentle-desk", 101, 774, 954),
                ("api", 3, 0, 0),
                ("shop", 3, 1, 2),
                ("empty", 0, 0, 0),
            ]
        );
        assert!(parse_projects(serde_json::json!({"error": "x"})).is_empty());
        assert!(parse_projects(serde_json::json!([{"name": "shop"}])).is_empty());
    }

    #[test]
    fn current_project_parses_nonblank_names_only() {
        assert_eq!(
            parse_project_current(serde_json::json!({"project": "gentle-desk"})),
            Some("gentle-desk".into())
        );
        assert_eq!(
            parse_project_current(serde_json::json!({"project": "  "})),
            None
        );
        assert_eq!(parse_project_current(serde_json::json!({})), None);
    }

    #[test]
    fn observations_parse_search_and_recent_shapes_and_skip_bad_rows() {
        let value = serde_json::json!([
            {"id": 7, "sync_id": "s", "session_id": "x", "type": "decision", "title": "Use GPUI", "content": "Because…",
             "project": "gentle-desk", "scope": "project", "topic_key": "arch/ui", "revision_count": 2,
             "duplicate_count": 0, "created_at": "2026-11-06T10:00:00Z", "updated_at": "2026-11-06T10:05:00Z", "rank": -1.5},
            {"id": 8, "type": "config", "title": "No project", "content": "body", "project": null},
            {"unexpected": true}
        ]);
        let items = parse_observations(value);
        assert_eq!(items.len(), 2);
        assert_eq!(
            (
                items[0].id,
                items[0].kind.as_str(),
                items[0].topic_key.as_deref(),
                items[0].revision_count
            ),
            (7, "decision", Some("arch/ui"), 2)
        );
        assert_eq!(items[1].project, None);
        assert!(parse_observations(serde_json::json!({"error": "x"})).is_empty());
    }

    #[test]
    fn sessions_parse_with_and_without_optional_fields() {
        let value = serde_json::json!([
            {"id": "s1", "project": "gentle-desk", "started_at": "2026-12-19 00:04:18",
             "ended_at": "2026-12-19 01:25:07", "observation_count": 0},
            {"id": "s2", "project": "gentle-desk", "started_at": "2026-12-18 22:27:22",
             "summary": "Worked on the view", "observation_count": 4},
            {"project": "missing-id"}
        ]);
        let sessions = parse_sessions(value);
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[0].ended_at.as_deref(), Some("2026-12-19 01:25:07"));
        assert_eq!(sessions[1].summary.as_deref(), Some("Worked on the view"));
        assert_eq!(sessions[1].observation_count, 4);
        assert!(parse_sessions(serde_json::json!({"error": "x"})).is_empty());
    }

    #[test]
    fn a_recent_page_shows_what_was_asked_and_knows_if_more_remain() {
        let rows = |n: i64| -> Vec<_> {
            parse_observations(serde_json::Value::Array(
                (1..=n).map(|id| serde_json::json!({ "id": id })).collect(),
            ))
        };
        let ids = |(items, more): (Vec<Observation>, bool)| {
            (items.iter().map(|o| o.id).collect::<Vec<_>>(), more)
        };
        assert_eq!(ids(recent_page(rows(3), 2)), (vec![1, 2], true));
        assert_eq!(ids(recent_page(rows(2), 2)), (vec![1, 2], false));
        assert_eq!(ids(recent_page(rows(1), 2)), (vec![1], false));
    }

    #[test]
    fn structured_sections_parse_bold_and_plain_headers() {
        let input = "\
**What**: Fixed N+1 query in UserList.
**Why**: N+1 caused 200ms overhead
on every page load.
**Where:** internal/repo/user_list.go
Learned: preload() avoids the N+1.";

        let sections = parse_sections(input).expect("should parse structured sections");
        assert_eq!(
            sections,
            vec![
                ContentSection {
                    kind: SectionKind::What,
                    body: "Fixed N+1 query in UserList.".to_string(),
                },
                ContentSection {
                    kind: SectionKind::Why,
                    body: "N+1 caused 200ms overhead\non every page load.".to_string(),
                },
                ContentSection {
                    kind: SectionKind::Where,
                    body: "internal/repo/user_list.go".to_string(),
                },
                ContentSection {
                    kind: SectionKind::Learned,
                    body: "preload() avoids the N+1.".to_string(),
                },
            ]
        );
    }

    #[test]
    fn freeform_markdown_falls_back_to_none() {
        assert_eq!(
            parse_sections("## Goal\nWorking on memory view\n\n- item 1"),
            None
        );
        assert_eq!(parse_sections("Intro line\n**What**: something"), None);
        assert_eq!(parse_sections("   \n  "), None);
    }

    #[test]
    fn delete_arguments_are_exact() {
        assert_eq!(
            delete_project_args("gentle-desk"),
            vec!["delete", "project", "gentle-desk", "--hard"]
        );
        assert_eq!(
            delete_session_args("01a28b0c-8edd"),
            vec!["delete", "session", "01a28b0c-8edd"]
        );
    }

    #[test]
    fn project_delete_output_reads_the_three_counts() {
        let stdout =
            "Project \"gentle-desk\" hard-deleted: 12 observation(s), 3 prompt(s), 5 session(s)\n";
        assert_eq!(
            parse_delete_project_output(stdout),
            DeleteCounts {
                observations: 12,
                prompts: 3,
                sessions: 5
            }
        );
        assert_eq!(
            parse_delete_project_output("unexpected wording"),
            DeleteCounts::default()
        );
    }
}
