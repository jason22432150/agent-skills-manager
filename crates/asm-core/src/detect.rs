//! Read-only, explicitly scoped agent discovery.
use crate::{AgentKind, RootScope, SkillRoot, Verification};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentDetection {
    pub agent: AgentKind,
    pub executable: Option<PathBuf>,
    pub config_dir: PathBuf,
    pub config_exists: bool,
    pub roots: Vec<SkillRoot>,
    pub version: Option<String>,
}

impl AgentDetection {
    pub fn status(&self) -> &'static str {
        if self.executable.is_some() {
            "Executable found; installation unverified"
        } else if self.config_exists {
            "Config directory found; executable unverified"
        } else {
            "Not detected"
        }
    }
}

fn adapter(agent: AgentKind) -> (&'static str, &'static [&'static str]) {
    match agent {
        AgentKind::Codex => (".codex", &["codex"]),
        AgentKind::ClaudeCode => (".claude", &["claude"]),
        AgentKind::Cursor => (".cursor", &["cursor", "cursor-agent", "agent"]),
        AgentKind::OpenCode => (".config/opencode", &["opencode"]),
        AgentKind::Kiro => (".kiro", &["kiro", "kiro-cli"]),
        AgentKind::Antigravity => (".gemini", &["antigravity"]),
    }
}

fn root(agent: AgentKind, path: PathBuf, scope: RootScope) -> SkillRoot {
    SkillRoot {
        agent,
        path,
        scope,
        verification: Verification::Unverified,
    }
}

/// Candidate roots are not evidence of actual agent loading.
pub fn discover(
    home: &Path,
    search_path: &[PathBuf],
    project: Option<&Path>,
) -> Vec<AgentDetection> {
    use RootScope::*;
    AgentKind::ALL
        .into_iter()
        .map(|agent| {
            let (config, names) = adapter(agent);
            let config_dir = home.join(config);
            let executable = search_path
                .iter()
                .filter(|dir| dir.is_absolute())
                .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
                .find(|path| executable_file(path));
            let global: &[(&str, RootScope)] = match agent {
                AgentKind::Codex => &[
                    (".agents/skills", Global),
                    (".codex/skills", Global),
                    (".codex/skills/.system", Builtin),
                ],
                AgentKind::ClaudeCode => &[
                    (".claude/skills", Global),
                    (".claude/.agents/skills", UnknownNested),
                ],
                AgentKind::Cursor => &[
                    (".cursor/skills", Global),
                    (".agents/skills", Global),
                    (".claude/skills", Global),
                    (".codex/skills", Global),
                    (".cursor/skills-cursor", Builtin),
                ],
                AgentKind::OpenCode => &[
                    (".config/opencode/skills", Global),
                    (".claude/skills", Global),
                    (".agents/skills", Global),
                ],
                AgentKind::Kiro => &[(".kiro/skills", Global), (".agents/skills", Global)],
                AgentKind::Antigravity => &[
                    (".gemini/config/skills", Global),
                    (".gemini/antigravity-cli/skills", Global),
                    (".gemini/skills", Global),
                    (".gemini/antigravity/skills", Global),
                ],
            };
            let mut roots: Vec<_> = global
                .iter()
                .map(|(path, scope)| root(agent, home.join(path), *scope))
                .collect();
            if let Some(project) = project {
                let paths: &[&str] = match agent {
                    AgentKind::Codex => &[".agents/skills"],
                    AgentKind::ClaudeCode => &[".claude/skills"],
                    AgentKind::Cursor => &[
                        ".cursor/skills",
                        ".agents/skills",
                        ".claude/skills",
                        ".codex/skills",
                    ],
                    AgentKind::OpenCode => {
                        &[".opencode/skills", ".claude/skills", ".agents/skills"]
                    }
                    AgentKind::Kiro => &[".kiro/skills", ".agents/skills"],
                    AgentKind::Antigravity => &[".agents/skills", ".agent/skills"],
                };
                roots.extend(
                    paths
                        .iter()
                        .map(|path| root(agent, project.join(path), Project)),
                );
            }
            AgentDetection {
                agent,
                executable,
                config_exists: config_dir.is_dir(),
                config_dir,
                roots,
                version: None,
            }
        })
        .collect()
}

fn executable_file(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            loop {
                let path = std::env::temp_dir().join(format!(
                    "asm-detect-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("{error}"),
                }
            }
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn config_only_is_not_installation() {
        let fixture = Fixture::new();
        fs::create_dir(fixture.0.join(".cursor")).unwrap();
        let agents = discover(&fixture.0, &[], None);
        let cursor = agents
            .iter()
            .find(|agent| agent.agent == AgentKind::Cursor)
            .unwrap();
        assert!(cursor.config_exists);
        assert!(cursor.executable.is_none());
        assert!(cursor.version.is_none());
        assert!(cursor
            .roots
            .iter()
            .all(|root| root.verification == Verification::Unverified));
        assert_eq!(agents.len(), 6);
    }

    #[test]
    fn project_roots_remain_scoped() {
        let fixture = Fixture::new();
        let project = fixture.0.join("project");
        let agents = discover(&fixture.0, &[], Some(&project));
        for agent in agents {
            for root in agent.roots {
                if root.scope == RootScope::Project {
                    assert!(root.path.starts_with(&project));
                } else {
                    assert!(root.path.starts_with(&fixture.0));
                }
            }
        }
        assert!(!project.exists());
    }

    #[cfg(unix)]
    #[test]
    fn executable_metadata_only_does_not_run_program() {
        use std::os::unix::fs::PermissionsExt;
        let fixture = Fixture::new();
        let bin = fixture.0.join("bin");
        fs::create_dir(&bin).unwrap();
        let codex = bin.join("codex");
        fs::write(&codex, b"not a valid executable").unwrap();
        fs::set_permissions(&codex, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(discover(&fixture.0, std::slice::from_ref(&bin), None)[0]
            .executable
            .is_none());
        fs::set_permissions(&codex, fs::Permissions::from_mode(0o700)).unwrap();
        let agents = discover(&fixture.0, &[bin], None);
        assert_eq!(agents[0].executable.as_ref(), Some(&codex));
        assert!(agents[0].version.is_none());
    }
}
