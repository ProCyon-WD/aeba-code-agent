//! Offline administrative CLI. Pass the same data directory as the Core.
use std::{env, io, path::PathBuf, process::ExitCode};

const USAGE: &str = "codeagent-aeba --data-dir <Core 绝对数据目录> [status|on|off|learner local|llm|auto-learn on|off|learn-interval N|learn|learn-status|review|list|activate ID|revoke ID|stats]";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let flag = args.next();
    if args.len() == 0
        && flag
            .as_deref()
            .is_some_and(|f| f == "--help" || f == "-h" || f == "help")
    {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(dir) = args
        .next()
        .filter(|_| flag.as_deref().is_some_and(|f| f == "--data-dir"))
    else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let command = args
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    match codeagent_plugin_aeba::manage(&PathBuf::from(dir), &command) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            match error.kind() {
                io::ErrorKind::InvalidInput => ExitCode::from(2),
                _ => ExitCode::FAILURE,
            }
        }
    }
}
