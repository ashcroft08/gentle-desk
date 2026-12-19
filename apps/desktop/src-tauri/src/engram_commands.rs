//! The Engram viewer's bridge commands: local HTTP reads and CLI hard-deletes.
//!
//! Every command runs off the window's thread (`spawn_blocking`) and returns
//! typed views or a typed [`EngramErrorView`]. The destructive commands require
//! `confirmed = true`, which only the confirmation dialog sends.

use std::sync::Arc;

use gentle_backend::engram::{
    CommandRunner, EngramCli, EngramError, EngramHttp, ProgramEnv,
};
use gentle_core::engram::{self, DeleteCounts, Observation, ProjectSummary, SessionSummary};

use crate::contract::{
    EngramDeleteResultView, EngramErrorKind, EngramErrorView, EngramObservationQuery,
    EngramObservationView, EngramObservationsView, EngramProjectView, EngramSectionKind,
    EngramSectionView, EngramSessionView,
};

const SESSION_PAGE: usize = 50;

/// The bridge's Engram reader and deleter, built once from the process
/// environment (or injected by a test through `Bridge::with_engram`).
#[derive(Clone)]
pub struct EngramService {
    http: EngramHttp,
    cli: EngramCli,
}

impl EngramService {
    pub fn from_process() -> Self {
        Self::new(EngramHttp::from_process(), EngramCli::from_process())
    }

    pub fn new(http: EngramHttp, cli: EngramCli) -> Self {
        Self { http, cli }
    }

    /// Constructs the CLI half with an explicit environment and runner; used by
    /// tests to avoid the real binary.
    pub fn for_test(http: EngramHttp, env: ProgramEnv, runner: Arc<dyn CommandRunner>) -> Self {
        Self::new(http, EngramCli::with_env(env, runner))
    }

    fn projects(&self) -> Result<Vec<EngramProjectView>, EngramErrorView> {
        self.http
            .projects()
            .map(|projects| projects.into_iter().map(project_view).collect())
            .map_err(error_view)
    }

    fn current_project(&self, cwd: Option<String>) -> Result<Option<String>, EngramErrorView> {
        self.http
            .current_project(cwd.as_deref())
            .map_err(error_view)
    }

    fn observations(
        &self,
        query: EngramObservationQuery,
    ) -> Result<EngramObservationsView, EngramErrorView> {
        let project = selected_project(&query);
        let text = query
            .query
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty());
        if let Some(text) = text {
            let limit = if query.limit == 0 { 40 } else { query.limit } as usize;
            let items = self
                .http
                .search(text, project, limit)
                .map_err(error_view)?;
            return Ok(EngramObservationsView {
                items: items.into_iter().map(observation_view).collect(),
                more: false,
            });
        }
        let shown = if query.limit == 0 {
            engram::RECENT_PAGE
        } else {
            query.limit as usize
        };
        let (items, more) = self
            .http
            .recent_observations(project, shown)
            .map_err(error_view)?;
        Ok(EngramObservationsView {
            items: items.into_iter().map(observation_view).collect(),
            more,
        })
    }

    fn sessions(&self, project: String) -> Result<Vec<EngramSessionView>, EngramErrorView> {
        let project = project.trim().to_owned();
        if project.is_empty() {
            return Ok(Vec::new());
        }
        self.http
            .recent_sessions(&project, SESSION_PAGE)
            .map(|sessions| sessions.into_iter().map(session_view).collect())
            .map_err(error_view)
    }

    fn delete_project(
        &self,
        name: String,
        confirmed: bool,
    ) -> Result<EngramDeleteResultView, EngramErrorView> {
        if !confirmed {
            return Err(EngramError::Refused("deletion requires confirmation".into()).into());
        }
        self.cli
            .delete_project(&name)
            .map(delete_result_view)
            .map_err(error_view)
    }

    fn delete_session(&self, id: String, confirmed: bool) -> Result<(), EngramErrorView> {
        if !confirmed {
            return Err(EngramError::Refused("deletion requires confirmation".into()).into());
        }
        self.cli.delete_session(&id).map_err(error_view)
    }
}

fn selected_project(query: &EngramObservationQuery) -> Option<&str> {
    if query.all_projects {
        return None;
    }
    query
        .project
        .as_deref()
        .map(str::trim)
        .filter(|project| !project.is_empty())
}

fn count(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn revision_count(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

fn project_view(project: ProjectSummary) -> EngramProjectView {
    EngramProjectView {
        name: project.name,
        observations: count(project.observation_count),
        sessions: count(project.session_count),
        prompts: count(project.prompt_count),
    }
}

fn section_kind(kind: engram::SectionKind) -> EngramSectionKind {
    match kind {
        engram::SectionKind::What => EngramSectionKind::What,
        engram::SectionKind::Why => EngramSectionKind::Why,
        engram::SectionKind::Where => EngramSectionKind::Where,
        engram::SectionKind::Learned => EngramSectionKind::Learned,
    }
}

fn observation_view(observation: Observation) -> EngramObservationView {
    let sections = engram::parse_sections(&observation.content).map(|sections| {
        sections
            .into_iter()
            .map(|section| EngramSectionView {
                kind: section_kind(section.kind),
                body: section.body,
            })
            .collect()
    });
    EngramObservationView {
        id: observation.id as f64,
        kind: observation.kind,
        title: observation.title,
        content: observation.content,
        project: observation.project,
        scope: observation.scope,
        topic_key: observation.topic_key,
        revision_count: revision_count(observation.revision_count),
        created_at: observation.created_at,
        updated_at: observation.updated_at,
        sections,
    }
}

fn session_view(session: SessionSummary) -> EngramSessionView {
    EngramSessionView {
        id: session.id,
        project: session.project,
        started_at: session.started_at,
        ended_at: session.ended_at,
        summary: session.summary,
        observation_count: count(session.observation_count),
    }
}

fn delete_result_view(counts: DeleteCounts) -> EngramDeleteResultView {
    EngramDeleteResultView {
        observations: count(counts.observations),
        prompts: count(counts.prompts),
        sessions: count(counts.sessions),
    }
}

fn error_view(error: EngramError) -> EngramErrorView {
    let kind = match &error {
        EngramError::Unreachable(_) => EngramErrorKind::Unreachable,
        EngramError::Unauthorized(_) => EngramErrorKind::Unauthorized,
        EngramError::Unsupported(_) => EngramErrorKind::Unsupported,
        EngramError::NotFound(_) => EngramErrorKind::NotFound,
        EngramError::BinaryMissing(_) => EngramErrorKind::BinaryMissing,
        EngramError::Refused(_) => EngramErrorKind::Refused,
        EngramError::Failed(_) => EngramErrorKind::Failed,
    };
    let detail = error.detail().trim();
    EngramErrorView {
        kind,
        detail: (!detail.is_empty()).then(|| detail.to_owned()),
    }
}

impl From<EngramError> for EngramErrorView {
    fn from(error: EngramError) -> Self {
        error_view(error)
    }
}

#[tauri::command]
#[specta::specta]
pub async fn engram_projects(
    bridge: tauri::State<'_, crate::commands::Bridge>,
) -> Result<Vec<EngramProjectView>, EngramErrorView> {
    let service = bridge.engram();
    tauri::async_runtime::spawn_blocking(move || service.projects())
        .await
        .map_err(|error| EngramErrorView::failed(error.to_string()))?
}

#[tauri::command]
#[specta::specta]
pub async fn engram_current_project(
    bridge: tauri::State<'_, crate::commands::Bridge>,
    cwd: Option<String>,
) -> Result<Option<String>, EngramErrorView> {
    let service = bridge.engram();
    tauri::async_runtime::spawn_blocking(move || service.current_project(cwd))
        .await
        .map_err(|error| EngramErrorView::failed(error.to_string()))?
}

#[tauri::command]
#[specta::specta]
pub async fn engram_observations(
    bridge: tauri::State<'_, crate::commands::Bridge>,
    query: EngramObservationQuery,
) -> Result<EngramObservationsView, EngramErrorView> {
    let service = bridge.engram();
    tauri::async_runtime::spawn_blocking(move || service.observations(query))
        .await
        .map_err(|error| EngramErrorView::failed(error.to_string()))?
}

#[tauri::command]
#[specta::specta]
pub async fn engram_sessions(
    bridge: tauri::State<'_, crate::commands::Bridge>,
    project: String,
) -> Result<Vec<EngramSessionView>, EngramErrorView> {
    let service = bridge.engram();
    tauri::async_runtime::spawn_blocking(move || service.sessions(project))
        .await
        .map_err(|error| EngramErrorView::failed(error.to_string()))?
}

#[tauri::command]
#[specta::specta]
pub async fn engram_delete_project(
    bridge: tauri::State<'_, crate::commands::Bridge>,
    name: String,
    confirmed: bool,
) -> Result<EngramDeleteResultView, EngramErrorView> {
    let service = bridge.engram();
    tauri::async_runtime::spawn_blocking(move || service.delete_project(name, confirmed))
        .await
        .map_err(|error| EngramErrorView::failed(error.to_string()))?
}

#[tauri::command]
#[specta::specta]
pub async fn engram_delete_session(
    bridge: tauri::State<'_, crate::commands::Bridge>,
    id: String,
    confirmed: bool,
) -> Result<(), EngramErrorView> {
    let service = bridge.engram();
    tauri::async_runtime::spawn_blocking(move || service.delete_session(id, confirmed))
        .await
        .map_err(|error| EngramErrorView::failed(error.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::EngramErrorKind;

    #[test]
    fn observation_mapping_parses_structured_sections_and_keeps_freeform_null() {
        let structured: Observation = serde_json::from_value(serde_json::json!({
            "id": 42, "type": "decision", "title": "Keep it",
            "content": "**What**: one\n**Why**: two", "project": "shop",
            "scope": "project", "topic_key": "arch/ui", "revision_count": 3,
            "created_at": "2026-01-01", "updated_at": "2026-01-02"
        }))
        .unwrap();
        let view = observation_view(structured);
        assert_eq!(view.id, 42.0);
        assert_eq!(view.kind, "decision");
        assert_eq!(view.revision_count, 3);
        let sections = view.sections.expect("sections");
        assert_eq!(sections[0].kind, EngramSectionKind::What);
        assert_eq!(sections[0].body, "one");
        assert_eq!(sections[1].kind, EngramSectionKind::Why);

        let freeform: Observation = serde_json::from_value(serde_json::json!({
            "id": 7, "type": "config", "title": "Plain", "content": "just text"
        }))
        .unwrap();
        assert_eq!(observation_view(freeform).sections, None);
    }

    #[test]
    fn counts_clamp_and_errors_keep_the_closed_kind() {
        assert_eq!(count(u64::MAX), u32::MAX);
        assert_eq!(revision_count(-5), 0);
        let error = error_view(EngramError::Unreachable("connection refused".into()));
        assert_eq!(error.kind, EngramErrorKind::Unreachable);
        assert_eq!(error.detail.as_deref(), Some("connection refused"));
        let empty = error_view(EngramError::Failed("   ".into()));
        assert_eq!(empty.kind, EngramErrorKind::Failed);
        assert_eq!(empty.detail, None);
    }

    #[test]
    fn delete_requires_confirmation_before_touching_the_cli() {
        struct NeverRuns;
        impl CommandRunner for NeverRuns {
            fn run(
                &self,
                _program: &std::path::Path,
                _args: &[std::ffi::OsString],
            ) -> Result<gentle_backend::engram::CommandOutput, String> {
                panic!("unconfirmed delete must not run the binary");
            }
        }
        let service = EngramService::for_test(
            EngramHttp::new("http://127.0.0.1:1".into(), None),
            ProgramEnv::default(),
            Arc::new(NeverRuns),
        );
        let project = service
            .delete_project("shop".into(), false)
            .expect_err("refused");
        assert_eq!(project.kind, EngramErrorKind::Refused);
        let session = service
            .delete_session("s1".into(), false)
            .expect_err("refused");
        assert_eq!(session.kind, EngramErrorKind::Refused);
    }
}
