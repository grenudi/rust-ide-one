//! Proof `one-settings`: a setting with a visible effect (check.command = clippy, in settings/rust-analyzer.toml)
//! shows a clippy lint through each client that starts the wrapper - Claude Code's lspServers launcher, Zed's
//! binary.path, and the bridge. Plain `cargo check` does not report the lint, so seeing it is the file's doing.

mod common;
use serde_json::{json, Value};
use std::process::Command;
use std::time::Duration;

/// Clippy through rust-analyzer's check-on-save is slow on CI, where the file's four proofs each run cargo at once: three of six
/// runs on 2026-12-07/08 ended at 240 s with only rustc's warning (backlog clippy-bridge-flake). Ends when that item does.
const WAIT: Duration = Duration::from_secs(600);

fn lsp_through(command: Command, name: &str, wait: Duration, until: &str) -> Vec<String> {
    let ws = common::lint_workspace(name);
    let mut lsp = common::Lsp::start(command, &ws);
    lsp.diagnostic_codes(&ws.join("src/lib.rs"), wait, until)
}

#[test]
fn clippy_shows_through_zed_binary_path() {
    let zed: Value = serde_json::from_str(
        &std::fs::read_to_string(common::installed().join("zed-settings.json"))
            .expect("zed-settings.json"),
    )
    .expect("JSON");
    let command = Command::new(
        zed["lsp"]["rust-analyzer"]["binary"]["path"]
            .as_str()
            .expect("binary.path"),
    );
    let codes = lsp_through(command, "zed", WAIT, "ptr_arg");
    assert!(
        codes.iter().any(|c| c.contains("ptr_arg")),
        "no clippy lint through Zed's path: {codes:?}"
    );
}

#[test]
fn clippy_shows_through_the_plugins_lsp_launcher() {
    let lsp: Value = serde_json::from_str(
        &std::fs::read_to_string(common::plugin().join(".lsp.json")).expect(".lsp.json"),
    )
    .expect("JSON");
    let declared = lsp["rust"]["command"]
        .as_str()
        .expect("command")
        .replace("${CLAUDE_PLUGIN_ROOT}", &common::plugin().to_string_lossy());
    let mut launcher = Command::new(declared);
    launcher.args(
        lsp["rust"]["args"]
            .as_array()
            .expect("args")
            .iter()
            .filter_map(|a| a.as_str()),
    );
    // an agents' server runs no check by itself (settings/rust-analyzer-agents.toml): asked for one, it runs clippy;
    // asked again while it still loads, since it ignores what comes before
    let ws = common::lint_workspace("lsp");
    let file = ws.join("src/lib.rs");
    let mut lsp = common::Lsp::start(launcher, &ws);
    let began = std::time::Instant::now();
    let mut codes = Vec::new();
    while began.elapsed() < WAIT && !codes.iter().any(|c: &String| c.contains("ptr_arg")) {
        lsp.notify(
            "rust-analyzer/runFlycheck",
            json!({"textDocument": {"uri": format!("file://{}", file.display())}}),
        );
        codes = lsp.diagnostic_codes(&file, Duration::from_secs(20), "ptr_arg");
    }
    assert!(
        codes.iter().any(|c| c.contains("ptr_arg")),
        "no clippy lint through lspServers: {codes:?}"
    );
}

#[test]
fn clippy_shows_through_the_bridge() {
    let ws = common::lint_workspace("bridge");
    let (mut bridge, _) = common::Mcp::start(common::bridge(&ws), &ws);
    let file = ws.join("src/lib.rs");
    let began = std::time::Instant::now();
    loop {
        let answer = bridge.ask(
            "tools/call",
            json!({"name": "diagnostics", "arguments": {"filePath": file, "contextLines": 0, "showLineNumbers": false}}),
        );
        let said = answer["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if said.contains("clippy::ptr_arg") {
            return;
        }
        assert!(
            began.elapsed() < WAIT,
            "no clippy lint through the bridge: {said}\nthe bridge's log without its file watcher's lines, the last 150:\n{}",
            std::fs::read_to_string(&bridge.log)
                .unwrap_or_default()
                .lines()
                .filter(|l| !l.contains("[watcher]"))
                .map(|l| l.chars().take(400).collect::<String>())
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .take(150)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n")
        );
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// The control: the same rust-analyzer without the settings file reports no clippy lint, so the lint seen
/// above is the file's doing and the proof can fail.
#[test]
fn without_the_file_there_is_no_clippy_lint() {
    let empty = common::lint_workspace("empty-config");
    let mut command = Command::new(common::bare_rust_analyzer());
    command.env("XDG_CONFIG_HOME", &empty);
    let codes = lsp_through(
        command,
        "bare",
        Duration::from_secs(120),
        "unused_variables",
    );
    assert!(
        codes.iter().any(|c| c.contains("unused_variables")),
        "rustc's own warning never came, so the check did not run and absence proves nothing: {codes:?}"
    );
    assert!(
        codes.iter().all(|c| !c.contains("ptr_arg")),
        "clippy ran without the settings file, the proof shows nothing: {codes:?}"
    );
}
