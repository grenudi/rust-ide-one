//! Proof `bridge-memory`: what a running bridge and its rust-analyzer hold, read from the process table
//! (/proc: proportional set size now, and the peak resident size each live process reached), so the limit
//! `bridge-memory` has data with its day. It measures; it bounds nothing, because no budget is set. The fixture
//! is small; BRIDGE_MEMORY_WORKSPACE (with BRIDGE_MEMORY_FILE, an absolute path of a Rust file in it, and
//! BRIDGE_MEMORY_LINE and BRIDGE_MEMORY_COLUMN of a symbol, default 1 and 8) measures a real workspace - rust-analyzer
//! then runs cargo check there, into the launcher's own build folder, not the workspace's. Processes that already
//! ended (finished rustc, build scripts) are not seen, so the sums are a lower bound of what the family held.

mod common;
use serde_json::json;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

/// The number after `key:` in a /proc status-like file, in kB; a missing key is a failure, not a zero.
fn kb(text: &str, key: &str) -> u64 {
    let prefix = format!("{key}:");
    let line = text
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("{key} is not in /proc's answer"));
    line[prefix.len()..]
        .split_whitespace()
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("{key}: {line}"))
}

/// One process's name, peak resident size (VmHWM) and proportional set size (Pss), in kB.
fn memory_of(pid: u32) -> Option<(String, u64, u64)> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let rollup = std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?;
    let name = status
        .lines()
        .next()
        .unwrap_or("")
        .trim_start_matches("Name:")
        .trim()
        .to_string();
    Some((name, kb(&status, "VmHWM"), kb(&rollup, "Pss")))
}

fn measure(workspace: &std::path::Path, file: &std::path::Path, line: u32, column: u32) {
    let mut launcher = Command::new(common::plugin().join("bin/rust-ide-bridge"));
    launcher.env("CLAUDE_PROJECT_DIR", workspace);
    let (mut bridge, _) = common::Mcp::start(launcher, workspace);
    let began = Instant::now();
    // Ask until rust-analyzer has loaded the workspace and knows the symbol: hover answers with text then.
    loop {
        let answer = bridge.ask(
            "tools/call",
            json!({"name": "hover", "arguments": {"filePath": file, "line": line, "column": column}}),
        );
        let result = &answer["result"];
        let said = result["content"][0]["text"].as_str().unwrap_or_default();
        let answered = result["isError"] != true
            && !said.is_empty()
            && !said.contains("No hover")
            && !said.contains("content modified");
        if answered {
            break;
        }
        assert!(
            began.elapsed() < Duration::from_secs(600),
            "rust-analyzer never answered: {answer}"
        );
        std::thread::sleep(Duration::from_secs(3));
    }
    let loaded = began.elapsed();
    std::thread::sleep(Duration::from_secs(5));
    let (mut peak, mut pss, mut analyzer_peak) = (0, 0, 0);
    for pid in common::family(bridge.child.id()) {
        let Some((name, hwm, p)) = memory_of(pid) else {
            continue;
        };
        eprintln!(
            "bridge-memory: {name} (pid {pid}) peak resident {} MiB, proportional {} MiB",
            hwm / 1024,
            p / 1024
        );
        if name == "rust-analyzer" {
            analyzer_peak = hwm;
        }
        peak += hwm;
        pss += p;
    }
    eprintln!(
        "bridge-memory: loaded in {loaded:?}; the live processes' peaks add up to {} MiB (an upper bound of a simultaneous peak, a lower bound of the family's history), proportional {} MiB",
        peak / 1024,
        pss / 1024
    );
    assert!(analyzer_peak > 100 * 1024, "rust-analyzer was not read, or held under 100 MiB after loading a workspace: {analyzer_peak} kB");
    assert!(pss > 0, "no proportional size was read");
}

#[test]
fn a_bridge_on_the_fixture_holds_what_it_holds() {
    let ws = common::lint_workspace("memory");
    measure(&ws, &ws.join("src/lib.rs"), 1, 8);
}

#[test]
#[ignore = "names a real workspace: BRIDGE_MEMORY_WORKSPACE and BRIDGE_MEMORY_FILE"]
fn a_bridge_on_a_real_workspace_holds_what_it_holds() {
    let ws =
        PathBuf::from(std::env::var("BRIDGE_MEMORY_WORKSPACE").expect("BRIDGE_MEMORY_WORKSPACE"));
    let file = PathBuf::from(std::env::var("BRIDGE_MEMORY_FILE").expect("BRIDGE_MEMORY_FILE"));
    assert!(file.is_absolute(), "BRIDGE_MEMORY_FILE is an absolute path");
    let at = |name: &str, default: u32| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    measure(
        &ws,
        &file,
        at("BRIDGE_MEMORY_LINE", 1),
        at("BRIDGE_MEMORY_COLUMN", 8),
    );
}
