//! rust-ide-cargo: the cargo of a rust-analyzer that serves several workspaces at once. rust-analyzer finds its cargo by the
//! variable CARGO (its crates/toolchain) and gives every run of it one environment, and so one build folder, where cargo
//! would take one worktree's work for another's (src/builds.rs). This one looks where it is run - rust-analyzer runs
//! cargo in the workspace it is for - and hands on to the real cargo, with that workspace's own folder.
//!
//! It is given cargo's arguments and passes them on untouched, so it has none of its own. RUST_IDE_BUILDS names the home of
//! the build folders; without it (a server for one workspace, which was given its folder) nothing is changed.
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let mut cargo = Command::new("cargo");
    cargo.args(std::env::args_os().skip(1)).env_remove("CARGO");
    if let Some(home) = std::env::var_os("RUST_IDE_BUILDS").filter(|home| !home.is_empty()) {
        match own_folder(&PathBuf::from(home)) {
            Ok(folder) => {
                cargo.envs(rust_ide_one::builds::env_of(&folder));
            }
            // never in a folder that may be another workspace's: no build is an answer, a wrong one is not
            Err(why) => {
                eprintln!("rust-ide-cargo: no build folder of its own: {why}");
                std::process::exit(101);
            }
        }
    }
    if std::env::args_os()
        .nth(1)
        .is_some_and(|word| word == "clippy")
    {
        std::process::exit(checked(cargo));
    }
    let error = cargo.exec();
    eprintln!("rust-ide-cargo: cargo could not be run: {error}");
    std::process::exit(101);
}

/// Runs the check, what it says passed on as it comes, and leaves in the build folder how it ended: rust-analyzer tells
/// the findings of the files that were compiled, and nothing of those the compiler never came to.
fn checked(mut cargo: Command) -> i32 {
    use std::io::{BufRead, Write};
    let folder = cargo
        .get_envs()
        .find(|(name, _)| *name == "CARGO_TARGET_DIR")
        .and_then(|(_, folder)| folder.map(PathBuf::from));
    let mut child = match cargo.stderr(std::process::Stdio::piped()).spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("rust-ide-cargo: cargo could not be run: {error}");
            return 101;
        }
    };
    let mut errors = Vec::new();
    if let Some(said) = child.stderr.take() {
        for line in std::io::BufReader::new(said)
            .split(b'\n')
            .map_while(Result::ok)
        {
            let text = String::from_utf8_lossy(&line).into_owned();
            if text.trim_start().starts_with("error") && errors.len() < 6 {
                errors.push(text.trim().to_string());
            }
            let mut on = std::io::stderr().lock();
            let _ = on.write_all(&line).and_then(|()| on.write_all(b"\n"));
        }
    }
    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(101);
    if let Some(folder) = folder {
        rust_ide_one::builds::check_ended(&folder, code, &errors);
    }
    code
}

fn own_folder(home: &std::path::Path) -> std::io::Result<PathBuf> {
    let here = std::env::current_dir()?;
    // outside any workspace (a question about cargo itself) the place stands for itself
    let root = rust_ide_one::front::rust_root(&here, &here).unwrap_or(here);
    rust_ide_one::builds::folder_for(home, &root)
}
