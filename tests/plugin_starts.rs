//! Proof `plugin-starts`: the plugin's launcher, as .mcp.json declares it, starts the installed bridge and it
//! answers initialize well inside Claude Code's start timeout (30 s by default), building nothing: a `nix` on
//! the launcher's PATH that would record a call is never called. The server starts in the project's
//! directory with no CLAUDE_PROJECT_DIR, the case the launcher's fallback serves.

mod common;
use serde_json::Value;
use std::process::Command;
use std::time::Duration;

#[test]
fn the_launcher_starts_the_installed_bridge_and_builds_nothing() {
    let ws = common::lint_workspace("starts");
    let trap = ws.join("trap");
    std::fs::create_dir_all(&trap).expect("trap");
    let called = ws.join("nix-was-called");
    let stub = trap.join("nix");
    std::fs::write(&stub, format!("#!/bin/sh\ntouch {}\n", called.display())).expect("stub");
    Command::new("chmod")
        .arg("+x")
        .arg(&stub)
        .status()
        .expect("chmod");

    let declared: Value = serde_json::from_str(
        &std::fs::read_to_string(common::checkout().join(".mcp.json")).expect(".mcp.json"),
    )
    .expect("JSON");
    let command = declared["mcpServers"]["rust"]["command"]
        .as_str()
        .expect("command")
        .replace(
            "${CLAUDE_PLUGIN_ROOT}",
            &common::checkout().to_string_lossy(),
        );
    let mut launcher = Command::new(command);
    launcher
        .env("PATH", format!("{}:/usr/bin:/bin", trap.display()))
        .env_remove("CLAUDE_PROJECT_DIR");
    let (_bridge, took) = common::Mcp::start(launcher, &ws);
    assert!(
        took < Duration::from_secs(10),
        "it answered initialize after {took:?}"
    );
    assert!(
        !called.exists(),
        "the launcher ran nix: a session's start builds nothing"
    );
    eprintln!("plugin-starts: initialize answered in {took:?}");
}
