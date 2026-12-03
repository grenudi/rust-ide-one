//! Proof `bridge-ends`: when its input closes the bridge and its rust-analyzer exit within seconds and leave
//! no process (mcp-language-server PR #140, carried by the flake). The control: the bridge without the patch
//! lingers (seen 2026-12-02); when upstream merges the fix that test fails and the patch is dropped.

mod common;
use std::process::Command;
use std::time::{Duration, Instant};

/// Running: its /proc entry exists and is not a zombie (an exited child waits for its parent to collect it).
fn alive(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    stat.rsplit(") ")
        .next()
        .is_some_and(|rest| !rest.starts_with('Z'))
}

/// Every process whose parent is a thread of `pid`, asked of /proc.
fn children(pid: u32) -> Vec<u32> {
    let mut found = Vec::new();
    for task in std::fs::read_dir(format!("/proc/{pid}/task"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let text = std::fs::read_to_string(task.path().join("children")).unwrap_or_default();
        found.extend(
            text.split_whitespace()
                .filter_map(|p| p.parse::<u32>().ok()),
        );
    }
    found
}

/// Starts the bridge, closes its input, and returns what is still running after `wait`.
fn left_running_after_close(
    command: Command,
    workspace: &std::path::Path,
    wait: Duration,
) -> Vec<u32> {
    let (mut bridge, _) = common::Mcp::start(command, workspace);
    std::thread::sleep(Duration::from_secs(5));
    let mut family = vec![bridge.child.id()];
    // The first diagnostics run starts cargo under rust-analyzer: take the family when it is there too.
    let _ = bridge.ask("tools/call", serde_json::json!({"name": "hover", "arguments": {"filePath": workspace.join("src/lib.rs"), "line": 1, "column": 8}}));
    std::thread::sleep(Duration::from_secs(3));
    let mut i = 0;
    while i < family.len() {
        let more = children(family[i]);
        family.extend(more);
        i += 1;
    }
    assert!(
        family.len() > 1,
        "the bridge started a language server: {family:?}"
    );
    bridge.close_input();
    let began = Instant::now();
    while began.elapsed() < wait && family.iter().any(|p| alive(*p)) {
        std::thread::sleep(Duration::from_millis(200));
    }
    let left: Vec<u32> = family.iter().copied().filter(|p| alive(*p)).collect();
    for pid in &left {
        let _ = Command::new("kill").arg(pid.to_string()).status();
    }
    left
}

#[test]
fn closing_the_input_ends_the_bridge_and_its_rust_analyzer() {
    let ws = common::lint_workspace("ends");
    let mut launcher = Command::new(common::checkout().join("bin/rust-ide-bridge"));
    launcher.env("CLAUDE_PROJECT_DIR", &ws);
    let left = left_running_after_close(launcher, &ws, Duration::from_secs(15));
    assert!(
        left.is_empty(),
        "still running 15 s after the input closed: {left:?}"
    );
}

#[test]
fn without_the_patch_the_bridge_lingers() {
    let ws = common::lint_workspace("lingers");
    let left = left_running_after_close(common::bare_bridge(&ws), &ws, Duration::from_secs(15));
    assert!(
        !left.is_empty(),
        "the unpatched bridge ended too: PR #140 may have merged upstream - drop the patch"
    );
}
