//! Read-only, explicitly scoped agent discovery.
use crate::{AgentKind, RootScope, SkillRoot, Verification};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AgentDetection {
    pub agent: AgentKind,
    pub executable: Option<PathBuf>,
    pub config_dir: PathBuf,
    pub config_exists: bool,
    pub roots: Vec<SkillRoot>,
    pub version: Option<String>,
    pub version_source: Option<PathBuf>,
    pub app_bundle: Option<PathBuf>,
    pub related_paths: Vec<PathBuf>,
}

impl AgentDetection {
    pub fn status(&self) -> &'static str {
        if self.executable.is_some() {
            "Executable found; installation unverified"
        } else if self.app_bundle.is_some() {
            "Application bundle found; installation unverified"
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
    discover_with_locations(home, search_path, project, &[], None)
}

/// Explicit locations keep tests independent of the real machine.
pub fn discover_with_locations(
    home: &Path,
    search_path: &[PathBuf],
    project: Option<&Path>,
    app_dirs: &[PathBuf],
    system_dir: Option<&Path>,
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
            let mut related_paths = Vec::new();
            match agent {
                AgentKind::Codex => {
                    if let Some(system) = system_dir {
                        roots.push(root(agent, system.join("codex/skills"), System));
                    }
                }
                AgentKind::Cursor => {
                    roots.push(root(agent, home.join(".cursor/plugins"), Plugin));
                }
                AgentKind::Kiro => related_paths.push(home.join(".kiro/powers")),
                AgentKind::Antigravity => {
                    roots.push(root(agent, home.join(".gemini/antigravity-backup"), Backup));
                    let plugins = home.join(".gemini/config/plugins");
                    if let Ok(entries) = std::fs::read_dir(plugins) {
                        let mut paths: Vec<_> = entries
                            .filter_map(Result::ok)
                            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                            .map(|entry| entry.path().join("skills"))
                            .collect();
                        paths.sort();
                        roots.extend(paths.into_iter().map(|path| root(agent, path, Plugin)));
                    }
                }
                _ => {}
            }
            if let Some(project) = project.filter(|path| path.is_absolute()) {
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
                if agent == AgentKind::Codex {
                    roots.extend(
                        codex_project_dirs(project)
                            .into_iter()
                            .map(|dir| root(agent, dir.join(".agents/skills"), Project)),
                    );
                } else {
                    roots.extend(
                        paths
                            .iter()
                            .map(|path| root(agent, project.join(path), Project)),
                    );
                }
            }
            let app_bundle = find_bundle(agent, app_dirs);
            let version_info = app_bundle.as_deref().and_then(bundle_version);
            AgentDetection {
                agent,
                executable,
                config_exists: config_dir.is_dir(),
                config_dir,
                roots,
                version: version_info.as_ref().map(|(value, _)| value.clone()),
                version_source: version_info.map(|(_, source)| source),
                app_bundle,
                related_paths,
            }
        })
        .collect()
}

/// Stop at the nearest repository boundary; without one, use only the supplied directory.
fn codex_project_dirs(project: &Path) -> Vec<&Path> {
    let mut dirs = Vec::new();
    for dir in project.ancestors() {
        dirs.push(dir);
        if dir.join(".git").symlink_metadata().is_ok() {
            return dirs;
        }
    }
    vec![project]
}

/// Read a bounded XML plist without launching an application.
/// Binary or unsupported metadata remains unknown.
fn bundle_version(bundle: &Path) -> Option<(String, PathBuf)> {
    use std::io::Read;
    let source = bundle.join("Contents/Info.plist");
    let metadata = source.symlink_metadata().ok()?;
    if !metadata.is_file() || metadata.len() > 1_048_576 {
        return None;
    }
    let mut xml = String::new();
    std::fs::File::open(&source)
        .ok()?
        .take(1_048_577)
        .read_to_string(&mut xml)
        .ok()?;
    if xml.len() > 1_048_576 {
        return None;
    }
    // Accept only a simple literal version field; reject ambiguous occurrences.
    let key = "<key>CFBundleShortVersionString</key>";
    if !xml.contains("<plist") || xml.matches(key).count() != 1 {
        return None;
    }
    let (_, tail) = xml.split_once(key)?;
    let value = tail.trim_start().strip_prefix("<string>")?;
    let (value, _) = value.split_once("</string>")?;
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
    {
        return None;
    }
    Some((value.to_owned(), source))
}

fn find_bundle(agent: AgentKind, app_dirs: &[PathBuf]) -> Option<PathBuf> {
    let names: &[&str] = match agent {
        AgentKind::Codex => &["Codex.app"],
        AgentKind::ClaudeCode => &[],
        AgentKind::Cursor => &["Cursor.app"],
        AgentKind::OpenCode => &["OpenCode.app"],
        AgentKind::Kiro => &["Kiro.app"],
        AgentKind::Antigravity => &["Antigravity.app"],
    };
    app_dirs
        .iter()
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|path| path.join("Contents/Info.plist").is_file())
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

    #[test]
    fn explicit_locations_classify_candidates() {
        let fixture = Fixture::new();
        let apps = fixture.0.join("Applications");
        let bundle = apps.join("Cursor.app");
        fs::create_dir_all(bundle.join("Contents")).unwrap();
        fs::write(bundle.join("Contents/Info.plist"), b"fixture").unwrap();
        let plugin = fixture.0.join(".gemini/config/plugins/example/skills");
        fs::create_dir_all(&plugin).unwrap();
        let system = fixture.0.join("etc");
        let agents = discover_with_locations(&fixture.0, &[], None, &[apps], Some(&system));
        assert_eq!(agents[2].app_bundle.as_ref(), Some(&bundle));
        assert!(agents[0]
            .roots
            .iter()
            .any(|root| root.scope == RootScope::System));
        assert!(agents[5]
            .roots
            .iter()
            .any(|root| root.path == plugin && root.scope == RootScope::Plugin));
        assert!(agents[5]
            .roots
            .iter()
            .any(|root| root.scope == RootScope::Backup));
        assert_eq!(
            agents[4].related_paths,
            vec![fixture.0.join(".kiro/powers")]
        );
        assert!(agents.iter().all(|agent| agent.version.is_none()));
    }

    #[test]
    fn codex_stops_at_repository_root() {
        let fixture = Fixture::new();
        let repo = fixture.0.join("repo");
        let nested = repo.join("src/nested");
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::create_dir_all(&nested).unwrap();
        let dirs = codex_project_dirs(&nested);
        assert_eq!(
            dirs,
            vec![nested.as_path(), nested.parent().unwrap(), repo.as_path()]
        );
        assert_eq!(codex_project_dirs(&fixture.0), vec![fixture.0.as_path()]);
    }

    #[test]
    fn bundle_version_is_read_only_and_bounded() {
        let fixture = Fixture::new();
        let bundle = fixture.0.join("Cursor.app");
        fs::create_dir_all(bundle.join("Contents")).unwrap();
        let plist = bundle.join("Contents/Info.plist");
        let xml = b"<plist><dict><key>CFBundleShortVersionString</key><string>2.3.4</string></dict></plist>";
        fs::write(&plist, xml).unwrap();
        assert_eq!(
            bundle_version(&bundle),
            Some(("2.3.4".to_owned(), plist.clone()))
        );
        assert_eq!(fs::read(&plist).unwrap(), xml);
        fs::write(&plist, b"bplist00").unwrap();
        assert!(bundle_version(&bundle).is_none());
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
