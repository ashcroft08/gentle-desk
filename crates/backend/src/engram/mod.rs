//! Engram integration: local HTTP reads and CLI hard-deletes.
//!
//! Reads use the same local JSON API gentle-shell-gpui's Memory screen uses;
//! deletes shell out to the `engram` binary because Engram exposes no HTTP
//! project-delete route.

pub mod cli;
pub mod http;

pub use cli::{resolve_program, CommandOutput, CommandRunner, EngramCli, ProgramEnv, RealRunner};
pub use http::EngramHttp;

use std::fmt;

/// The closed failure vocabulary of Engram reads and deletes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngramError {
    /// The local HTTP server could not be reached.
    Unreachable(String),
    /// The server required a Bearer token that was missing or wrong.
    Unauthorized(String),
    /// The installed Engram server does not serve the route (404 on `/projects`).
    Unsupported(String),
    /// The requested resource was not found.
    NotFound(String),
    /// No `engram` binary could be resolved for a delete.
    BinaryMissing(String),
    /// The bridge refused an unconfirmed destructive request.
    Refused(String),
    /// Any other failure, carrying the detail Engram or the CLI reported.
    Failed(String),
}

impl EngramError {
    pub fn detail(&self) -> &str {
        match self {
            Self::Unreachable(detail)
            | Self::Unauthorized(detail)
            | Self::Unsupported(detail)
            | Self::NotFound(detail)
            | Self::BinaryMissing(detail)
            | Self::Refused(detail)
            | Self::Failed(detail) => detail,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Unreachable(_) => "unreachable",
            Self::Unauthorized(_) => "unauthorized",
            Self::Unsupported(_) => "unsupported",
            Self::NotFound(_) => "not_found",
            Self::BinaryMissing(_) => "binary_missing",
            Self::Refused(_) => "refused",
            Self::Failed(_) => "failed",
        }
    }
}

impl fmt::Display for EngramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind(), self.detail())
    }
}

impl std::error::Error for EngramError {}
