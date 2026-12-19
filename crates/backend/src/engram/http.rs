//! Engram's local HTTP client.
//!
//! Base URL: `ENGRAM_URL` when non-blank, else `http://127.0.0.1:${ENGRAM_PORT}`,
//! else `http://127.0.0.1:7437`. Optional `ENGRAM_HTTP_TOKEN` travels as a
//! Bearer header. Proxies are disabled and redirects are refused, so the token
//! cannot leak through an environment proxy or a redirect.

use std::time::Duration;

use gentle_core::engram::{self, Observation, ProjectSummary, SessionSummary};

use super::EngramError;

const TIMEOUT: Duration = Duration::from_secs(8);
pub const DEFAULT_PORT: u16 = 7437;

/// A configured client for one Engram server.
#[derive(Debug, Clone)]
pub struct EngramHttp {
    client: Result<reqwest::blocking::Client, String>,
    base_url: String,
    token: Option<String>,
}

impl EngramHttp {
    /// The client for this process's environment.
    pub fn from_process() -> Self {
        let base_url = base_url_from_env(
            std::env::var("ENGRAM_URL").ok(),
            std::env::var("ENGRAM_PORT").ok(),
        );
        let token = std::env::var("ENGRAM_HTTP_TOKEN")
            .ok()
            .filter(|token| !token.trim().is_empty());
        Self::new(base_url, token)
    }

    pub fn new(base_url: String, token: Option<String>) -> Self {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::blocking::Client::builder()
            .timeout(TIMEOUT)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| error.to_string());
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            token: token.filter(|token| !token.trim().is_empty()),
        }
    }

    /// `GET /projects`: all known projects with their counts.
    pub fn projects(&self) -> Result<Vec<ProjectSummary>, EngramError> {
        let value = self
            .get("/projects", &[])
            .map_err(|error| match error {
                EngramError::NotFound(detail) => EngramError::Unsupported(detail),
                other => other,
            })?;
        Ok(engram::parse_projects(value))
    }

    /// `GET /project/current?cwd=...`: the project the folder resolves to.
    pub fn current_project(&self, cwd: Option<&str>) -> Result<Option<String>, EngramError> {
        let query: Vec<(&str, String)> = cwd
            .map(str::trim)
            .filter(|cwd| !cwd.is_empty())
            .map(|cwd| vec![("cwd", cwd.to_string())])
            .unwrap_or_default();
        let value = self.get("/project/current", &query)?;
        Ok(engram::parse_project_current(value))
    }

    /// `GET /observations/recent` for one project or all projects. Asks for
    /// `shown + 1` rows so the extra probe row can say whether more exist.
    pub fn recent_observations(
        &self,
        project: Option<&str>,
        shown: usize,
    ) -> Result<(Vec<Observation>, bool), EngramError> {
        let mut query = scope_query(project);
        query.push(("limit", shown.saturating_add(1).to_string()));
        let value = self.get("/observations/recent", &query)?;
        let items = engram::parse_observations(value);
        Ok(engram::recent_page(items, shown))
    }

    /// `GET /search` for one project or all projects (no pagination).
    pub fn search(
        &self,
        text: &str,
        project: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Observation>, EngramError> {
        let mut query = vec![("q", text.to_string())];
        query.extend(scope_query(project));
        query.push(("limit", limit.to_string()));
        let value = self.get("/search", &query)?;
        Ok(engram::parse_observations(value))
    }

    /// `GET /sessions/recent` for one project.
    pub fn recent_sessions(
        &self,
        project: &str,
        limit: usize,
    ) -> Result<Vec<SessionSummary>, EngramError> {
        let query = vec![
            ("project", project.to_string()),
            ("limit", limit.to_string()),
        ];
        let value = self.get("/sessions/recent", &query)?;
        Ok(engram::parse_sessions(value))
    }

    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<serde_json::Value, EngramError> {
        let client = self
            .client
            .as_ref()
            .map_err(|reason| EngramError::Failed(reason.clone()))?;
        let base = format!("{}{}", self.base_url, path);
        let url = if query.is_empty() {
            reqwest::Url::parse(&base)
        } else {
            reqwest::Url::parse_with_params(&base, query.iter())
        }
        .map_err(|error| EngramError::Failed(error.to_string()))?;
        let mut request = client.get(url);
        if let Some(token) = &self.token {
            request = request.header(reqwest::header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let response = request
            .send()
            .map_err(|error| EngramError::Unreachable(error.to_string()))?;
        let status = response.status();
        let text = response.text().unwrap_or_default();
        if status.is_success() {
            return serde_json::from_str(&text).map_err(|error| {
                EngramError::Failed(format!("Engram answered an unreadable body: {error}"))
            });
        }
        let detail = error_detail(&text).unwrap_or_else(|| format!("Engram answered {status}"));
        Err(match status.as_u16() {
            401 | 403 => EngramError::Unauthorized(detail),
            404 => EngramError::NotFound(detail),
            _ => EngramError::Failed(detail),
        })
    }
}

/// The base URL from the two environment values, blank treated as unset.
pub fn base_url_from_env(url: Option<String>, port: Option<String>) -> String {
    if let Some(url) = url.map(|value| value.trim().to_owned()).filter(|value| !value.is_empty()) {
        return url.trim_end_matches('/').to_string();
    }
    let port = port
        .and_then(|value| value.trim().parse::<u16>().ok())
        .filter(|port| *port > 0)
        .unwrap_or(DEFAULT_PORT);
    format!("http://127.0.0.1:{port}")
}

fn scope_query(project: Option<&str>) -> Vec<(&'static str, String)> {
    match project.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => vec![("project", name.to_string())],
        None => vec![("all_projects", "true".to_string())],
    }
}

fn error_detail(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
        if let Some(error) = value["error"].as_str().filter(|error| !error.trim().is_empty()) {
            return Some(error.trim().to_owned());
        }
    }
    if trimmed.starts_with('<') {
        return None;
    }
    Some(trimmed.chars().take(400).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_url_prefers_explicit_url_then_port_then_default() {
        assert_eq!(
            base_url_from_env(Some("http://127.0.0.1:9000/".into()), Some("1234".into())),
            "http://127.0.0.1:9000"
        );
        assert_eq!(
            base_url_from_env(Some("   ".into()), Some("1234".into())),
            "http://127.0.0.1:1234"
        );
        assert_eq!(
            base_url_from_env(None, Some("nope".into())),
            "http://127.0.0.1:7437"
        );
        assert_eq!(base_url_from_env(None, None), "http://127.0.0.1:7437");
    }

    #[test]
    fn error_detail_prefers_json_error_and_rejects_html() {
        assert_eq!(
            error_detail(r#"{"error":"project not found"}"#).as_deref(),
            Some("project not found")
        );
        assert_eq!(error_detail("plain detail"), Some("plain detail".into()));
        assert_eq!(error_detail("<html>nope</html>"), None);
        assert_eq!(error_detail("   "), None);
    }
}
