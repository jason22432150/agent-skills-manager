//! Shared, read-only models for Agent Skills Manager.
//!
//! Discovery uses filesystem metadata without executing agent binaries.

pub mod detect;
pub mod paths;

use std::path::PathBuf;

/// Distinguishes presence on disk from a verified, effective skill load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verification {
    Confirmed,
    Unverified,
}

/// A known AI agent, independently of whether its executable is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    Codex,
    ClaudeCode,
    Cursor,
    OpenCode,
    Kiro,
    Antigravity,
}

impl AgentKind {
    pub const ALL: [Self; 6] = [
        Self::Codex,
        Self::ClaudeCode,
        Self::Cursor,
        Self::OpenCode,
        Self::Kiro,
        Self::Antigravity,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::ClaudeCode => "Claude Code",
            Self::Cursor => "Cursor",
            Self::OpenCode => "OpenCode",
            Self::Kiro => "Kiro",
            Self::Antigravity => "Antigravity",
        }
    }
}

/// Root classification must never be treated as proof of actual loading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RootScope {
    Global,
    Project,
    Builtin,
    Plugin,
    Backup,
    Source,
    UnknownNested,
    Manual,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SkillRoot {
    pub agent: AgentKind,
    pub path: PathBuf,
    pub scope: RootScope,
    pub verification: Verification,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillInstallation {
    pub root: SkillRoot,
    pub path: PathBuf,
    pub is_symlink: bool,
    pub symlink_target: Option<PathBuf>,
    pub broken_symlink: bool,
    /// None means no verified content fingerprint is available.
    pub content_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    pub source_url: Option<String>,
    pub repository: Option<String>,
    pub revision: Option<String>,
    /// Never infer installation time from filesystem modification timestamps.
    pub installed_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveStatus {
    pub exists_on_disk: bool,
    pub in_known_search_path: Verification,
    pub listed_by_agent: Verification,
    pub loaded_by_agent: Verification,
}

impl Default for EffectiveStatus {
    fn default() -> Self {
        Self {
            exists_on_disk: false,
            in_known_search_path: Verification::Unverified,
            listed_by_agent: Verification::Unverified,
            loaded_by_agent: Verification::Unverified,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_agents_have_distinct_names() {
        let mut names: Vec<_> = AgentKind::ALL
            .iter()
            .map(|kind| kind.display_name())
            .collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), AgentKind::ALL.len());
    }

    #[test]
    fn defaults_do_not_claim_agent_loaded_a_skill() {
        let status = EffectiveStatus::default();
        assert!(!status.exists_on_disk);
        assert_eq!(status.loaded_by_agent, Verification::Unverified);
        assert_eq!(status.listed_by_agent, Verification::Unverified);
    }

    #[test]
    fn backup_is_not_a_verified_active_search_path() {
        let backup = SkillRoot {
            agent: AgentKind::Cursor,
            path: PathBuf::from("/tmp/example-backup"),
            scope: RootScope::Backup,
            verification: Verification::Unverified,
        };
        assert_eq!(backup.scope, RootScope::Backup);
        assert_ne!(backup.verification, Verification::Confirmed);
    }
}
