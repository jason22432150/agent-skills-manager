use asm_core::AgentKind;
use std::process::ExitCode;

fn help() {
    println!("Agent Skills Manager (asm)");
    println!("Usage: asm <command>");
    println!("Commands:");
    println!("  agents      List supported agent adapters (not installed agents)");
    println!("  --help      Show this help message");
    println!("  --version   Show version");
    println!("Note: Filesystem detection and scanning are not implemented yet.");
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
            println!("Supported adapters (installation not checked):");
            for agent in AgentKind::ALL {
                println!("- {}", agent.display_name());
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
        assert!(run(&["agents".to_owned()]).is_ok());
        assert!(run(&["--help".to_owned()]).is_ok());
    }

    #[test]
    fn unknown_commands_fail_closed() {
        assert!(run(&["install".to_owned()]).is_err());
        assert!(run(&["scan".to_owned()]).is_err());
    }
}
