use asm_core::detect::discover_with_locations;
use std::path::PathBuf;
use std::process::ExitCode;

fn help() {
    println!("Agent Skills Manager (asm)");
    println!("Usage: asm <command>");
    println!("Commands:");
    println!("  agents      Detect agent executable and configuration candidates");
    println!("  --help      Show this help message");
    println!("  --version   Show version");
    println!("Note: Skill scanning is not implemented yet.");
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
        [command] if command == "agents" => {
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
            for agent in
                discover_with_locations(&home, &search_path, None, &app_dirs, system_dir.as_deref())
            {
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
            Ok(())
        }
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

    #[test]
    fn known_commands_succeed() {
        assert!(run(&["--help".to_owned()]).is_ok());
    }

    #[test]
    fn unknown_commands_fail_closed() {
        assert!(run(&["install".to_owned()]).is_err());
        assert!(run(&["scan".to_owned()]).is_err());
    }
}
