use asm_core::detect::{discover_with_locations, AgentDetection};
use asm_core::{AgentKind, RootScope, SkillRoot, Verification};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Default)]
struct AgentOptions {
    json: bool,
    project: Option<PathBuf>,
    roots: Vec<(AgentKind, PathBuf)>,
}

fn help() {
    println!("Agent Skills Manager (asm)");
    println!("Usage: asm <command>");
    println!("  agents [--json] [--project PATH] [--root AGENT PATH]...");
    println!("  --help      Show this help message");
    println!("  --version   Show version");
    println!("Agent IDs: codex, claude_code, cursor, open_code, kiro, antigravity");
    println!("Manual roots apply only to this invocation; no settings are written.");
    println!("Note: Skill scanning is not implemented yet.");
}

fn agent_kind(id: &str) -> Result<AgentKind, String> {
    match id {
        "codex" => Ok(AgentKind::Codex),
        "claude_code" => Ok(AgentKind::ClaudeCode),
        "cursor" => Ok(AgentKind::Cursor),
        "open_code" => Ok(AgentKind::OpenCode),
        "kiro" => Ok(AgentKind::Kiro),
        "antigravity" => Ok(AgentKind::Antigravity),
        _ => Err(format!("Unknown agent ID: {id}")),
    }
}

fn absolute_path(value: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(value);
    if value.is_empty() || value.starts_with("--") || !path.is_absolute() {
        return Err("Expected an absolute path".into());
    }
    Ok(path)
}

fn parse_agents(args: &[String]) -> Result<AgentOptions, String> {
    let mut options = AgentOptions::default();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--json" if !options.json => options.json = true,
            "--project" if options.project.is_none() => {
                options.project = Some(absolute_path(args.next().ok_or("Missing project path")?)?);
            }
            "--root" => {
                let agent = agent_kind(args.next().ok_or("Missing agent ID")?)?;
                let path = absolute_path(args.next().ok_or("Missing root path")?)?;
                options.roots.push((agent, path));
            }
            _ => return Err(format!("Unknown or repeated option: {flag}")),
        }
    }
    Ok(options)
}

fn add_manual_roots(agents: &mut [AgentDetection], roots: &[(AgentKind, PathBuf)]) {
    for (kind, path) in roots {
        if let Some(agent) = agents.iter_mut().find(|agent| agent.agent == *kind) {
            if !agent.roots.iter().any(|root| root.path == *path) {
                agent.roots.push(SkillRoot {
                    agent: *kind,
                    path: path.clone(),
                    scope: RootScope::Manual,
                    verification: Verification::Unverified,
                });
            }
        }
    }
}

fn json_output(agents: &[AgentDetection]) -> Result<String, String> {
    serde_json::to_string_pretty(&serde_json::json!({
        "schema_version": 1,
        "agents": agents.iter().map(|agent| {
            serde_json::to_value(agent).map(|mut value| {
                value["status"] = serde_json::Value::String(agent.status().to_owned());
                value
            })
        }).collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())?
    }))
    .map_err(|error| error.to_string())
}

fn list_agents(options: AgentOptions) -> Result<(), String> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or("Home directory unavailable")?;
    let search_path = std::env::var_os("PATH")
        .map(|value| std::env::split_paths(&value).collect::<Vec<_>>())
        .unwrap_or_default();
    let app_dirs = if cfg!(target_os = "macos") {
        vec![PathBuf::from("/Applications"), home.join("Applications")]
    } else {
        Vec::new()
    };
    let system_dir = cfg!(unix).then(|| PathBuf::from("/etc"));
    let mut agents = discover_with_locations(
        &home,
        &search_path,
        options.project.as_deref(),
        &app_dirs,
        system_dir.as_deref(),
    );
    add_manual_roots(&mut agents, &options.roots);
    if options.json {
        println!("{}", json_output(&agents)?);
    } else {
        for agent in agents {
            println!("{}: {}", agent.agent.display_name(), agent.status());
            println!("  Config: {:?}", agent.config_dir);
            println!("  Executable: {:?}", agent.executable);
            println!("  App bundle: {:?}", agent.app_bundle);
            println!("  Version: {:?}", agent.version);
            println!("  Version source: {:?}", agent.version_source);
            for path in agent.related_paths {
                println!("  Related (not a skill root): {path:?}");
            }
            for root in agent.roots {
                println!("  {:?}: {:?} (unverified)", root.scope, root.path);
            }
        }
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [] => {
            help();
            Ok(())
        }
        [flag] if flag == "--help" || flag == "-h" || flag == "help" => {
            help();
            Ok(())
        }
        [flag] if flag == "--version" || flag == "-V" => {
            println!("asm {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        [command, rest @ ..] if command == "agents" => list_agents(parse_agents(rest)?),
        _ => Err("Unknown command. Run `asm --help` for usage.".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn known_commands_succeed() {
        assert!(run(&["--help".to_owned()]).is_ok());
    }

    #[test]
    fn unknown_commands_fail_closed() {
        assert!(run(&["install".to_owned()]).is_err());
        assert!(run(&["scan".to_owned()]).is_err());
        assert!(parse_agents(&strings(&["--project"])).is_err());
        assert!(parse_agents(&strings(&["--project", "relative"])).is_err());
        assert!(parse_agents(&strings(&["--json", "--json"])).is_err());
        assert!(parse_agents(&strings(&["--root", "unknown", "/tmp"])).is_err());
    }

    #[test]
    fn json_schema_and_manual_roots() {
        let home = std::env::temp_dir().join("asm-cli-synthetic-home");
        let path = home.join("custom");
        let mut agents = discover_with_locations(&home, &[], None, &[], None);
        let roots = vec![(AgentKind::Cursor, path.clone()); 2];
        add_manual_roots(&mut agents, &roots);
        let value: serde_json::Value =
            serde_json::from_str(&json_output(&agents).unwrap()).unwrap();
        assert_eq!(value["schema_version"], 1);
        assert_eq!(value["agents"].as_array().unwrap().len(), 6);
        let cursor = &value["agents"][2];
        assert_eq!(cursor["agent"], "cursor");
        let manual: Vec<_> = cursor["roots"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|root| root["scope"] == "manual")
            .collect();
        assert_eq!(manual.len(), 1);
        assert_eq!(manual[0]["verification"], "unverified");
        assert_eq!(manual[0]["path"], path.to_str().unwrap());
    }
}
