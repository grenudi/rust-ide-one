//! rust-ide-front: the MCP server an agent's session loads (plugin/.mcp.json). Its whole invocation surface is the
//! declaration below. It answers at once and starts nothing itself: a tool call for a server goes to the bridge broker
//! (rust-ide-broker), which owns every bridge on the machine under one budget.
use anyhow::{anyhow, Result};
use argenv_resolve::*;
use rust_ide_one::broker::default_socket;
use rust_ide_one::front::{
    target_dir, use_and_prune, with_caller_folder, Front, Installed, TARGET_LIFETIME,
};
use rust_ide_one::languages::Table;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;

contract! {
    CONFIG: String = Input {
        key: "config",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_FRONT_CONFIG")),
        summary: "The JSON file rust-ide-compose writes for the front: the broker's and the bridge's binaries, each server's installed wrapper, each lint's program (default: the package's, /usr/lib/rust-ide-one/rust-ide-front.json)",
        ..Input::EMPTY
    };
    SOCKET: String = Input {
        key: "socket",
        ty: Type::Path,
        env: Some(Env::new("RUST_IDE_BROKER_SOCKET")),
        summary: "The socket of the bridge broker (default: rust-ide-one/broker.sock in the user's runtime directory)",
        ..Input::EMPTY
    };
    RUNTIME_DIR: String = Input {
        key: "runtime_dir",
        ty: Type::Path,
        env: Some(Env::new("XDG_RUNTIME_DIR")),
        summary: "The user's runtime directory, where the broker's socket is when none is given",
        ..Input::EMPTY
    };
    AGENT_BUILD: String = Input {
        key: "agent_build",
        ty: Type::Path,
        env: Some(Env::new("AGENT_BUILD")),
        summary: "The build home of an agent's run, where a server started for the LSP tool keeps its cargo build folder (else rust-ide-one/lsp under the cache home, never /tmp: a build folder is large; one unused for 14 days is removed by the next server started)",
        ..Input::EMPTY
    };
    CACHE_HOME: String = Input {
        key: "cache_home",
        ty: Type::Path,
        env: Some(Env::new("XDG_CACHE_HOME")),
        summary: "The user's cache home (default: .cache in the home), the build home when AGENT_BUILD is not set",
        ..Input::EMPTY
    };
    HOME_DIR: String = Input {
        key: "home",
        ty: Type::Path,
        env: Some(Env::new("HOME")),
        summary: "The user's home, where the cache home is when it is not given",
        ..Input::EMPTY
    };
    RUN_SERVER: String = Input {
        key: "run_server",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("run-server") }),
        summary: "Run the named server of the language table (its installed wrapper) in place of this program, with the working folder's own cargo build folder in the build home: what the plugin's .lsp.json starts for Claude Code's LSP tool",
        ..Input::EMPTY
    };
    CALLER_FOLDER: bool = Input {
        key: "caller_folder",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("caller-folder")),
        summary: "Read a PreToolUse hook's input and print the tool call with the folder its caller works in added (callerFolder): what the plugin's hooks.json runs before references and definition",
        ..Input::EMPTY
    };
    PRINT_LSP_JSON: bool = Input {
        key: "print_lsp_json",
        ty: Type::Bool,
        default: Some(false),
        arg: Some(Arg::long("print-lsp-json")),
        summary: "Print the plugin's .lsp.json rendered from the language table (settings/languages.json) and stop",
        ..Input::EMPTY
    };
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rust-ide-front: {e:#}");
        std::process::exit(1);
    }
}

/// One run: a server started for the LSP tool, the rendering of the table, or a session answered until its input ends.
fn run() -> Result<()> {
    assert!(
        Contract::problems().is_empty(),
        "declaration errors: {:#?}",
        Contract::problems()
    );
    let asked = Contract::parse_and_lint(OnProblems::FailOnError);
    if let Some(name) = Contract::RUN_SERVER.get_from_or_default(&asked) {
        if name.is_empty() {
            return Err(anyhow!(
                "--run-server takes the name of a server of the language table"
            ));
        }
        return run_server(&asked, &name);
    }
    if Contract::PRINT_LSP_JSON.get_from_or_default(&asked) == Some(true) {
        println!(
            "{}",
            serde_json::to_string_pretty(&Table::declared().lsp_json())?
        );
        return Ok(());
    }
    if Contract::CALLER_FOLDER.get_from_or_default(&asked) == Some(true) {
        if let Some(answer) = with_caller_folder(&serde_json::from_reader(std::io::stdin())?) {
            println!("{answer}");
        }
        return Ok(());
    }
    let socket = default_socket(
        Contract::SOCKET.get_from_or_default(&asked).as_deref(),
        Contract::RUNTIME_DIR.get_from_or_default(&asked).as_deref(),
    )?;
    serve(&mut Front::new(
        config_file(&asked)?,
        socket,
        std::env::current_dir()?,
    ))
}

/// Answers each message of the session, one line each, until its input ends.
fn serve(front: &mut Front) -> Result<()> {
    let mut out = std::io::stdout();
    for line in std::io::stdin().lock().split(b'\n') {
        let line = String::from_utf8_lossy(&line?).into_owned();
        if line.trim().is_empty() {
            continue;
        }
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
    }
    Ok(())
}

/// Replaces this program with the named server's installed wrapper, its cargo build folder the working folder's own
/// (keyed by its whole path, in the build home) so that two servers never share one.
fn run_server(asked: &Resolution, name: &str) -> Result<()> {
    use std::os::unix::process::CommandExt;
    let config = config_file(asked)?;
    let wrapper = config
        .servers
        .get(name)
        .ok_or_else(|| anyhow!("the table has no server '{name}' installed"))?;
    let build = build_home(asked);
    std::fs::create_dir_all(&build)?;
    let target = target_dir(&build, "lsp", &std::env::current_dir()?);
    // An unused folder is removed here, so the cache has an end; failing to is no reason to refuse the server.
    if let Err(error) = use_and_prune(&build, &target, TARGET_LIFETIME) {
        eprintln!("rust-ide-front: build folders not pruned: {error}");
    }
    Err(anyhow!(rust_ide_one::proc::below_the_desk(wrapper)
        .envs(rust_ide_one::builds::env_of(&target))
        .exec()))
}

/// Where a server started for the LSP tool keeps its cargo build folder: an agent's run build home when it has one, else
/// rust-ide-one/lsp in the user's cache home - on disk, never in /tmp (a tmpfs the build folders filled).
fn build_home(asked: &Resolution) -> PathBuf {
    let given = |input: &Input<String>| input.get_from_or_default(asked).filter(|p| !p.is_empty());
    given(&Contract::AGENT_BUILD)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            given(&Contract::CACHE_HOME)
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(given(&Contract::HOME_DIR).unwrap_or_default()).join(".cache")
                })
                .join("rust-ide-one/lsp")
        })
}

/// What rust-ide-compose resolved for the front, from the file RUST_IDE_FRONT_CONFIG names.
fn config_file(asked: &Resolution) -> Result<Installed> {
    let path = Contract::CONFIG
        .get_from_or_default(asked)
        .filter(|c| !c.is_empty())
        .map(PathBuf::from)
        .or_else(|| rust_ide_one::compose::built_for("rust-ide-front.json"))
        .ok_or_else(|| anyhow!("RUST_IDE_FRONT_CONFIG is not set: run the installed command"))?;
    Ok(serde_json::from_str(&std::fs::read_to_string(&path)?)?)
}
