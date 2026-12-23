use std::{
    env,
    io::{self, Write},
    path::PathBuf,
    process::{Command, ExitCode},
};

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err((code, message)) => {
            let _ = writeln!(io::stderr().lock(), "{message}");
            ExitCode::from(code)
        }
    }
}

fn write_dependency_tree(tree: &str) -> io::Result<()> {
    #[cfg(unix)]
    let mut output = {
        use std::os::fd::AsFd;
        // Stdout treats EBADF as a successful write. The CLI must report it
        // before starting the child, so write through a duplicate descriptor.
        std::fs::File::from(io::stdout().as_fd().try_clone_to_owned()?)
    };
    #[cfg(not(unix))]
    let mut output = io::stdout().lock();

    output.write_all(tree.as_bytes())?;
    output.flush()
}

fn run() -> Result<u8, (u8, String)> {
    let mut args = env::args_os().skip(1);
    let command = args.next();
    let build = command.as_deref() == Some("build".as_ref());
    if !build && command.as_deref() != Some("check-deps".as_ref()) {
        return Err(usage());
    }
    if args.next().as_deref() != Some("--plan".as_ref()) {
        return Err(usage());
    }
    let plan = PathBuf::from(args.next().ok_or_else(usage)?);
    let rest: Vec<_> = args.collect();
    if (!build && !rest.is_empty())
        || (build && !rest.is_empty() && (rest[0] != "--" || rest.len() == 1))
    {
        return Err(usage());
    }
    let tree = cordis_build::check(&plan).map_err(|error| (1, error.to_string()))?;
    write_dependency_tree(&tree)
        .map_err(|error| (1, format!("cannot write dependency tree: {error}")))?;
    if !build {
        return Ok(0);
    }
    let default = ["cargo".into(), "build".into()];
    let child = if rest.len() > 1 { &rest[1..] } else { &default };
    let mut command = Command::new(&child[0]);
    command.args(&child[1..]);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Keep the caller's PID and cancellation target attached to the build.
        Err((1, format!("cannot start build command: {}", command.exec())))
    }
    #[cfg(not(unix))]
    {
        let status = command
            .status()
            .map_err(|error| (1, format!("cannot start build command: {error}")))?;
        Ok(status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .unwrap_or(1))
    }
}

fn usage() -> (u8, String) {
    (2, "usage: cordis check-deps --plan PATH\n       cordis build --plan PATH [-- COMMAND ARGS...]\nCLI prechecks the current plan; build.rs must check and generate the plan used by the build.".into())
}
