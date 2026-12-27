//! rust-ide-broker: the one owner of the bridges agents' sessions ask for (src/broker.rs). Started by the first front
//! that needs it; ends when it has held nothing for a while. Its whole invocation surface is the declaration below.
use anyhow::{anyhow, Result};
use argenv_resolve::*;
use rust_ide_one::broker::{
    ask, default_socket, owned, serve, Broker, Request, Settings, Unreachable,
};
use rust_ide_one::front::Installed;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

contract! {
    CONFIG: String = Input {
        key: "config",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_FRONT_CONFIG")),
        summary: "The JSON file rust-ide-compose writes: the bridge's binary, each server's installed wrapper, each lint's program (default: the package's, /usr/lib/rust-ide-one/rust-ide-front.json)",
        ..Input::EMPTY
    };
    SOCKET: String = Input {
        key: "socket",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_BROKER_SOCKET")),
        summary: "The socket the broker listens on (default: rust-ide-one/broker.sock in the user's runtime directory)",
        ..Input::EMPTY
    };
    MEMORY_MIB: i64 = Input {
        key: "memory_mib",
        ty: Type::Int,
        default: Some(8192),
        env: Some(Env::new("RUST_IDE_BROKER_MEMORY_MIB")),
        summary: "The machine-wide budget for bridges, in MiB of proportional memory: to start one that does not fit, the bridge idle longest is ended first; a bridge in use never is",
        ..Input::EMPTY
    };
    IDLE_SECONDS: i64 = Input {
        key: "idle_seconds",
        ty: Type::Int,
        default: Some(600),
        env: Some(Env::new("RUST_IDE_BROKER_IDLE_SECONDS")),
        summary: "Seconds a bridge may stand unused before it is ended",
        ..Input::EMPTY
    };
    SHARED: bool = Input {
        key: "shared",
        ty: Type::Bool,
        env: Some(Env::new("RUST_IDE_BROKER_SHARED")),
        summary: "Whether one rust-analyzer serves all worktrees of a repository, driven by the broker itself, in place of a bridge per workspace (default: yes, unless --share off was said)",
        ..Input::EMPTY
    };
    SHARE: String = Input {
        key: "share",
        ty: Type::String,
        arg: Some(Arg { value_name: "on|off", ..Arg::long("share") }),
        summary: "Say for every session from now on whether worktrees share one rust-analyzer (on), or each workspace has a bridge of its own as before 0.2.0 (off), and end the running broker: the next call starts one that does so",
        ..Input::EMPTY
    };
    LINGER_SECONDS: i64 = Input {
        key: "linger_seconds",
        ty: Type::Int,
        default: Some(300),
        env: Some(Env::new("RUST_IDE_BROKER_LINGER_SECONDS")),
        summary: "Seconds the broker stays up with no bridge and nobody asking, before it ends",
        ..Input::EMPTY
    };
    MEMORY_LOG: String = Input {
        key: "memory_log",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_BROKER_MEMORY_LOG")),
        summary: "Where each bridge's memory is recorded, a line per start and per stop (default: rust-ide-one/bridge-memory.jsonl under XDG_STATE_HOME)",
        ..Input::EMPTY
    };
    STATUS_FILE: String = Input {
        key: "status_file",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_BROKER_STATUS_FILE")),
        summary: "Where the broker writes what it holds every few seconds, for the patrol (default: rust-ide-one/bridges.json under the state home)",
        ..Input::EMPTY
    };
    BUILD: String = Input {
        key: "build",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_BROKER_BUILD")),
        summary: "Where the bridges' cargo build folders are kept, one per project (default: rust-ide-one/bridges under the cache home): the broker's, not any session's run",
        ..Input::EMPTY
    };
    RUNTIME_DIR: String = Input {
        key: "runtime_dir",
        ty: Type::Path,
        env: Some(Env::new("XDG_RUNTIME_DIR")),
        summary: "The user's runtime directory, where the socket is when none is given",
        ..Input::EMPTY
    };
    STATE_HOME: String = Input {
        key: "state_home",
        ty: Type::Path,
        env: Some(Env::new("XDG_STATE_HOME")),
        summary: "The user's state home (default: .local/state in the home), for the log and the status file",
        ..Input::EMPTY
    };
    CACHE_HOME: String = Input {
        key: "cache_home",
        ty: Type::Path,
        env: Some(Env::new("XDG_CACHE_HOME")),
        summary: "The user's cache home (default: .cache in the home), for the build folders",
        ..Input::EMPTY
    };
    HOME_DIR: String = Input {
        key: "home",
        ty: Type::Path,
        env: Some(Env::new("HOME")),
        summary: "The user's home, where the state and cache homes are when they are not given",
        ..Input::EMPTY
    };
    STATUS: bool = Input {
        key: "status",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("status")),
        summary: "Print what the broker holds (the budget, what is used, each bridge) as JSON and stop: the patrol's measure",
        ..Input::EMPTY
    };
    SHUTDOWN: bool = Input {
        key: "shutdown",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("shutdown")),
        summary: "Tell the running broker to end every bridge and itself",
        ..Input::EMPTY
    };
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rust-ide-broker: {e:#}");
        std::process::exit(1);
    }
}

/// One run: the status or the end of a running broker, or this process becoming the broker.
fn run() -> Result<()> {
    assert!(
        Contract::problems().is_empty(),
        "declaration errors: {:#?}",
        Contract::problems()
    );
    let asked = Contract::parse_and_lint(OnProblems::FailOnError);
    let socket = default_socket(
        Contract::SOCKET.get_from_or_default(&asked).as_deref(),
        Contract::RUNTIME_DIR.get_from_or_default(&asked).as_deref(),
    )?;
    if Contract::STATUS.get_from_or_default(&asked) == Some(true) {
        return print_status(&socket);
    }
    if let Some(word) = Contract::SHARE.get_from_or_default(&asked) {
        share(&asked, &word)?;
        return end(&socket);
    }
    if Contract::SHUTDOWN.get_from_or_default(&asked) == Some(true) {
        return end(&socket);
    }
    let installed = installed(&asked)?;
    let secs = |input: &Input<i64>, name: &str| {
        input
            .get_from_or_default(&asked)
            .filter(|n| *n >= 1)
            .map(i64::unsigned_abs)
            .ok_or_else(|| anyhow!("{name} is a whole number, at least 1"))
    };
    let settings = Settings {
        shared: Contract::SHARED
            .get_from_or_default(&asked)
            .unwrap_or_else(|| !unshared(&asked).exists()),
        budget_mib: secs(&Contract::MEMORY_MIB, "RUST_IDE_BROKER_MEMORY_MIB")?,
        idle: Duration::from_secs(secs(
            &Contract::IDLE_SECONDS,
            "RUST_IDE_BROKER_IDLE_SECONDS",
        )?),
        linger: Duration::from_secs(secs(
            &Contract::LINGER_SECONDS,
            "RUST_IDE_BROKER_LINGER_SECONDS",
        )?),
        log: Contract::MEMORY_LOG
            .get_from_or_default(&asked)
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| state_dir(&asked).join("bridge-memory.jsonl")),
        status_file: Contract::STATUS_FILE
            .get_from_or_default(&asked)
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| state_dir(&asked).join("bridges.json")),
        build_home: Contract::BUILD
            .get_from_or_default(&asked)
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                home_under(&asked, &Contract::CACHE_HOME, ".cache").join("rust-ide-one/bridges")
            }),
    };
    for file in [&settings.status_file, &settings.log] {
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::create_dir_all(&settings.build_home)?;
    serve(Arc::new(Broker::new(installed, settings)), &socket)
}

/// Ends the running broker, if one runs, and every bridge with it; returns once it is gone, so that the next call meets
/// a new one and never one that is closing.
fn end(socket: &std::path::Path) -> Result<()> {
    match ask(socket, &Request::Shutdown, Duration::from_secs(60)) {
        Ok(_) => {}
        // none runs: nothing to end
        Err(e) if e.downcast_ref::<Unreachable>().is_some() => return Ok(()),
        Err(e) => return Err(e.context("the broker did not end")),
    }
    let began = std::time::Instant::now();
    while owned(socket) {
        if began.elapsed() > Duration::from_secs(20) {
            return Err(anyhow!("the broker was told to end and still runs"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

/// The mark that says `--share off`: there while each workspace is to have a bridge of its own.
fn unshared(asked: &Resolution) -> PathBuf {
    state_dir(asked).join("a-bridge-per-workspace")
}

fn share(asked: &Resolution, word: &str) -> Result<()> {
    let mark = unshared(asked);
    match word {
        "off" => {
            std::fs::create_dir_all(state_dir(asked))?;
            std::fs::write(
                &mark,
                "rust-ide-broker --share off; --share on takes this file away\n",
            )?;
        }
        "on" if mark.exists() => std::fs::remove_file(&mark)?,
        "on" => {}
        other => return Err(anyhow!("--share takes on or off, not {other}")),
    }
    Ok(())
}

/// What a running broker holds, or that none runs.
fn print_status(socket: &std::path::Path) -> Result<()> {
    match ask(socket, &Request::Status, Duration::from_secs(30)) {
        Ok(status) => println!("{}", serde_json::to_string_pretty(&status)?),
        Err(_) => println!("{}", serde_json::json!({"running": false, "bridges": []})),
    }
    Ok(())
}

fn installed(asked: &Resolution) -> Result<Installed> {
    let path = Contract::CONFIG
        .get_from_or_default(asked)
        .filter(|c| !c.is_empty())
        .map(PathBuf::from)
        .or_else(|| rust_ide_one::compose::built_for("rust-ide-front.json"))
        .ok_or_else(|| anyhow!("RUST_IDE_FRONT_CONFIG is not set: run the installed command"))?;
    Ok(serde_json::from_str(&std::fs::read_to_string(&path)?)?)
}

fn state_dir(asked: &Resolution) -> PathBuf {
    home_under(asked, &Contract::STATE_HOME, ".local/state").join("rust-ide-one")
}

/// A user-level home: the given one, else the same folder under the user's home.
fn home_under(asked: &Resolution, given: &Input<String>, below_home: &str) -> PathBuf {
    given
        .get_from_or_default(asked)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(
                Contract::HOME_DIR
                    .get_from_or_default(asked)
                    .unwrap_or_default(),
            )
            .join(below_home)
        })
}
