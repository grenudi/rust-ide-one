//! rust-ide-front: the MCP server an agent's session loads (plugin/.mcp.json). Its whole invocation surface is the
//! declaration below. It answers at once and starts a bridge only for a Rust project the session works in.
use anyhow::{anyhow, Result};
use argenv_resolve::*;
use rust_ide_one::front::Front;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::Duration;

contract! {
    BRIDGE: String = Input {
        key: "bridge",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_BRIDGE")),
        summary: "The bridge to start for a project: rust-ide-bridge from the installed composition (the installed command sets it)",
        ..Input::EMPTY
    };
    IDLE_MINUTES: i64 = Input {
        key: "idle_minutes",
        ty: Type::Int,
        default: Some(20),
        env: Some(Env::new("RUST_IDE_FRONT_IDLE_MINUTES")),
        summary: "Minutes a project's bridge may stand unused before it is stopped",
        ..Input::EMPTY
    };
    MAX_BRIDGES: i64 = Input {
        key: "max_bridges",
        ty: Type::Int,
        default: Some(4),
        env: Some(Env::new("RUST_IDE_FRONT_MAX_BRIDGES")),
        summary: "Most bridges one session may hold at once (each is up to about 2 GB on a big workspace); at the limit the one unused longest is stopped",
        ..Input::EMPTY
    };
    MEMORY_LOG: String = Input {
        key: "memory_log",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_FRONT_MEMORY_LOG")),
        summary: "Where each bridge's memory is recorded, a line per start and per stop (default: rust-ide-one/bridge-memory.jsonl under XDG_STATE_HOME)",
        ..Input::EMPTY
    };
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rust-ide-front: {e:#}");
        std::process::exit(1);
    }
}

/// One session: what was asked, then its messages answered one by one until its input ends, the bridges recorded and
/// ended with it.
fn run() -> Result<()> {
    assert!(
        Contract::problems().is_empty(),
        "declaration errors: {:#?}",
        Contract::problems()
    );
    let asked = Contract::parse_and_lint(OnProblems::FailOnError);
    let mut front = front_from(&asked)?;
    let messages = read_input();
    let served = serve(&mut front, &messages);
    front.finish();
    served
}

fn front_from(asked: &Resolution) -> Result<Front> {
    let bridge = Contract::BRIDGE
        .get_from_or_default(asked)
        .filter(|b| !b.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            anyhow!("RUST_IDE_BRIDGE is not set: run the installed command (nix run .#install)")
        })?;
    let minutes = Contract::IDLE_MINUTES
        .get_from_or_default(asked)
        .filter(|m| *m >= 1)
        .ok_or_else(|| {
            anyhow!("RUST_IDE_FRONT_IDLE_MINUTES is a whole number of minutes, at least 1")
        })?;
    let most = Contract::MAX_BRIDGES
        .get_from_or_default(asked)
        .filter(|m| *m >= 1)
        .ok_or_else(|| anyhow!("RUST_IDE_FRONT_MAX_BRIDGES is a whole number, at least 1"))?;
    let log = Contract::MEMORY_LOG
        .get_from_or_default(asked)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(default_log);
    Ok(Front::new(
        bridge,
        Duration::from_secs(minutes.unsigned_abs().saturating_mul(60)),
        most.unsigned_abs() as usize,
        log,
        std::env::current_dir()?,
    ))
}

/// The session's lines, read on a thread so that the loop can keep house while it waits. A line that is not UTF-8 is
/// passed on as lossy text (and answered as a parse error), never taken for the session's end.
fn read_input() -> Receiver<String> {
    let (tell, messages) = channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().split(b'\n').map_while(Result::ok) {
            if tell
                .send(String::from_utf8_lossy(&line).into_owned())
                .is_err()
            {
                break;
            }
        }
    });
    messages
}

/// Answers each message; between them, and every 5 s, the front keeps house. Ends when the input does.
fn serve(front: &mut Front, messages: &Receiver<String>) -> Result<()> {
    let mut out = std::io::stdout();
    loop {
        match messages.recv_timeout(Duration::from_secs(5)) {
            Ok(line) if line.trim().is_empty() => {}
            Ok(line) => {
                let answer = match serde_json::from_str::<Value>(&line) {
                    Ok(message) => front.handle(&message),
                    Err(_) => Some(
                        json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "a message is one line of JSON"}}),
                    ),
                };
                if let Some(answer) = answer {
                    writeln!(out, "{answer}")?;
                    out.flush()?;
                }
                front.tick();
            }
            Err(RecvTimeoutError::Timeout) => front.tick(),
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

fn default_log() -> PathBuf {
    let state = std::env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")
        });
    state.join("rust-ide-one/bridge-memory.jsonl")
}
