//! Proof `rename-after-edit`: a file edited on disk after the bridge opened it is renamed from its new text,
//! never corrupted (mcp-language-server PR #141, carried by its package). The control: the bridge without the
//! patch asks rust-analyzer about the text it opened, so it refuses ("No references found at position") and leaves the file as edited; when upstream merges the fix that test fails and the patch
//! is dropped.

mod common;
use serde_json::json;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const BEFORE: &str = "pub fn alpha() -> usize {\n    1\n}\n";
/// The same file edited on disk: lines added above, and a second use, so a rename at the old offsets lands wrong.
const AFTER: &str = "// edited on disk after the bridge opened this file\n// a second line\npub fn alpha() -> usize {\n    1\n}\n\npub fn twice() -> usize {\n    alpha() + alpha()\n}\n";

/// Opens the file through the bridge (a hover), edits it on disk, then renames `alpha`; returns
/// the bridge's answer and the file's text afterwards.
fn rename_after_edit(command: Command, ws: &Path) -> (String, String) {
    let file = ws.join("src/lib.rs");
    std::fs::write(&file, BEFORE).expect("source");
    let (mut bridge, _) = common::Mcp::start(command, ws);
    let began = Instant::now();
    loop {
        let found = bridge.ask(
            "tools/call",
            json!({"name": "hover", "arguments": {"filePath": file, "line": 1, "column": 8}}),
        );
        let said = found["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();

        if said.contains("alpha") {
            break;
        }
        assert!(
            began.elapsed() < Duration::from_secs(240),
            "rust-analyzer never answered: {said}"
        );
        std::thread::sleep(Duration::from_secs(3));
    }
    std::fs::write(&file, AFTER).expect("edit on disk");
    let answer = bridge.ask(
        "tools/call",
        json!({"name": "rename_symbol", "arguments": {"filePath": file, "line": 3, "column": 8, "newName": "beta"}}),
    );
    let said = answer["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    (said, std::fs::read_to_string(&file).expect("file"))
}

#[test]
fn a_rename_after_an_edit_on_disk_uses_the_new_text() {
    let ws = common::lint_workspace("fresh");
    let launcher = common::bridge(&ws);
    let (said, text) = rename_after_edit(launcher, &ws);
    let expected = AFTER.replace("alpha", "beta");
    assert_eq!(
        text, expected,
        "the rename ({said}) did not rename the edited text"
    );
}

#[test]
fn without_the_patch_the_rename_misses_the_edit() {
    let ws = common::lint_workspace("stale");
    let (said, text) = rename_after_edit(common::bare_bridge(&ws), &ws);
    assert!(
        // it asks about the text it opened: refused there, or (seen on a loaded machine) nothing found to rename
        !said.starts_with("Successfully") && text == AFTER,
        "the unpatched bridge no longer fails on the edited file (answer {said:?}): PR #141 may have merged upstream - drop the patch. file: {text}"
    );
}
