//! Proof `one-server-per-repository`: worktrees of one repository in one real rust-analyzer, each asked about as its own
//! agent would. Each is answered from its own files; an edit made just before a question is in its answer; a worktree with a
//! broken manifest or broken sources changes nothing for another, nor keeps a later one out; a server that is killed is "not
//! ready" for who waits, and the next question starts another; a worktree that is gone leaves.

use rust_ide_one::lsp::Trouble;
use rust_ide_one::shared::{uri, Shared};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(60);

/// Worktrees `a`, `b`, `c` of one repository's text, and the one server for them.
fn worktrees(name: &str) -> (Arc<Shared>, [PathBuf; 3]) {
    let base = std::env::var_os("AGENT_BUILD")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("shared-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let config = base.join("config/rust-analyzer");
    std::fs::create_dir_all(&config).expect("folder");
    let settings = Path::new(env!("CARGO_MANIFEST_DIR")).join("settings/rust-analyzer.toml");
    let text = std::fs::read_to_string(settings).expect("our settings");
    std::fs::write(
        config.join("rust-analyzer.toml"),
        format!("checkOnSave = false\n{text}"),
    )
    .expect("settings");
    let roots = ["a", "b", "c"].map(|tree| {
        let root = base.join(tree);
        std::fs::create_dir_all(root.join("src")).expect("folder");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"steps\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        )
        .expect("manifest");
        write(
            &root,
            "pub fn boot() {}\n\npub fn once() {\n    boot();\n}\n",
        );
        root.canonicalize().expect("canonical")
    });
    let (home, target) = (base.join("config"), base.join("target"));
    let shared = Shared::new(move |_| {
        let mut command = Command::new("rust-analyzer");
        command
            .env("XDG_CONFIG_HOME", &home)
            .env("CARGO_TARGET_DIR", &target);
        command
    });
    (Arc::new(shared), roots)
}

fn write(root: &Path, text: &str) {
    std::fs::write(root.join("src/lib.rs"), text).expect("source");
}

/// The lines (from 1) where `boot` is used, in this worktree and in any other, as an agent working in `root` asks.
fn uses(shared: &Shared, root: &Path) -> Result<(Vec<u64>, usize), Trouble> {
    let server = shared.ready_for(root)?;
    let lib = uri(&root.join("src/lib.rs"));
    let answer = server.ask(
        "textDocument/references",
        json!({"textDocument": {"uri": lib}, "position": {"line": 0, "character": 7}, "context": {"includeDeclaration": false}}),
        WAIT,
    )?;
    let places: Vec<Value> = answer.as_array().cloned().unwrap_or_default();
    let mut own: Vec<u64> = places
        .iter()
        .filter(|p| p["uri"] == lib)
        .filter_map(|p| p["range"]["start"]["line"].as_u64())
        .map(|line| line + 1)
        .collect();
    own.sort();
    let others = places.len() - own.len();
    Ok((own, others))
}

#[test]
fn each_worktree_is_answered_from_its_own_files_as_they_are_now() {
    let (shared, [a, b, _]) = worktrees("own");
    write(
        &b,
        "pub fn boot() {}\n\n\npub fn twice() {\n    boot();\n    boot();\n}\n",
    );
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    assert_eq!(uses(&shared, &b), Ok((vec![5, 6], 0)));
    let (server, held) = shared.holds();
    assert_eq!(held, [a.clone(), b.clone()], "both in one server");
    for lines in 1..=5 {
        let more = "// more\n".repeat(lines);
        write(
            &a,
            &format!("pub fn boot() {{}}\nfn f() {{ boot() }}\n{more}"),
        );
        assert_eq!(uses(&shared, &a), Ok((vec![2], 0)), "edit {lines}");
        write(
            &a,
            &format!(
                "pub fn boot() {{}}\n{}fn f() {{ boot() }}\n",
                "\n".repeat(lines)
            ),
        );
        assert_eq!(
            uses(&shared, &a),
            Ok((vec![lines as u64 + 2], 0)),
            "an edit made just before the question is in its answer"
        );
    }
    assert_eq!(uses(&shared, &b), Ok((vec![5, 6], 0)), "b as it was");
    assert_eq!(shared.holds().0, server, "one server all along");
}

#[test]
fn a_broken_worktree_changes_nothing_for_another_and_keeps_none_out() {
    let (shared, [a, b, c]) = worktrees("broken");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    let whole = std::fs::read_to_string(b.join("Cargo.toml")).expect("manifest");
    std::fs::write(b.join("Cargo.toml"), "[package\nname = ").expect("broken manifest");
    let told = uses(&shared, &b).expect_err("no answer from a workspace cargo cannot read");
    assert!(
        matches!(&told, Trouble::NotReady(why) if why.contains("cargo cannot read")),
        "{told:?}"
    );
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)), "a is as it was");
    assert_eq!(uses(&shared, &c), Ok((vec![4], 0)), "c joins all the same");
    std::fs::write(b.join("Cargo.toml"), whole).expect("mended");
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)), "b is back once mended");
    write(&b, "pub fn boot( {{{ \n");
    let _ = uses(&shared, &b);
    assert_eq!(
        uses(&shared, &a),
        Ok((vec![4], 0)),
        "broken sources stay b's"
    );
}

#[test]
fn a_killed_server_is_not_ready_for_who_waits_and_the_next_question_starts_another() {
    let (shared, [a, b, _]) = worktrees("killed");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    let pid = shared.holds().0.expect("a server");
    let held = shared.ready_for(&a).expect("ready");
    let killed = Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .status()
        .expect("kill");
    assert!(killed.success());
    let told = held.ask("workspace/symbol", json!({"query": "boot"}), WAIT);
    assert!(matches!(told, Err(Trouble::NotReady(_))), "{told:?}");
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    assert_ne!(shared.holds().0, Some(pid), "another server");
}

#[test]
fn a_worktree_that_is_gone_leaves_and_the_last_one_ends_the_server() {
    let (shared, [a, b, _]) = worktrees("gone");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    std::fs::remove_dir_all(&b).expect("the worktree is removed");
    shared.leave_unused(WAIT);
    assert_eq!(shared.holds().1, std::slice::from_ref(&a));
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    shared.leave_unused(Duration::ZERO);
    assert_eq!(shared.holds(), (None, vec![]), "nobody asks: no server");
}

fn tool(shared: &Shared, root: &Path, name: &str, arguments: Value) -> Result<String, Trouble> {
    rust_ide_one::tools::call(shared, root, name, &arguments)
}

const PHONE: &str = "pub struct Phone;\n\nimpl Phone {\n    pub fn ready(&self) -> bool {\n        true\n    }\n}\n\n/// é 𝄞\npub fn ask(p: &Phone) -> bool { /* é 𝄞 */ p.ready() }\n";

#[test]
fn the_tools_answer_each_agent_from_its_own_worktree() {
    let (shared, [a, b, _]) = worktrees("tools");
    write(&a, PHONE);
    write(
        &b,
        &format!("{PHONE}\npub fn again(p: &Phone) {{\n    p.ready();\n}}\n"),
    );
    for root in [&a, &b] {
        // each a repository of its own, as a worktree has its .git
        std::fs::write(root.join(".git"), "").expect("a worktree's mark");
    }
    let (in_a, in_b) = (a.display().to_string(), b.display().to_string());
    let ready = json!({"symbolName": "Phone::ready"});
    // a column counts UTF-16 units (LSP 3.17), from 1
    let before = PHONE.lines().nth(9).and_then(|l| l.split("ready").next());
    let column = before.expect("the use").encode_utf16().count() + 1;

    let text = tool(&shared, &a, "references", ready.clone()).expect("answered");
    assert!(
        text.contains(&format!("References in File: 1\nAt: L10:C{column}\n")),
        "{text}"
    );
    let text = tool(&shared, &b, "references", ready.clone()).expect("answered");
    assert!(
        text.contains("References in File: 2") && text.contains(&in_b),
        "{text}"
    );
    assert!(!text.contains(&in_a), "a's file in b's answer: {text}");
    let text = tool(&shared, &a, "references", ready.clone()).expect("answered");
    assert!(!text.contains(&in_b), "b's file in a's answer: {text}");

    let text = tool(&shared, &a, "definition", ready).expect("answered");
    let shown =
        "Container Name: Phone\nRange: L4:C1 - L6:C6\n\n4|    pub fn ready(&self) -> bool {\n";
    assert!(text.contains(shown) && !text.contains(&in_b), "{text}");
    let text = tool(&shared, &a, "references", json!({"symbolName": "ask"})).expect("answered");
    assert!(
        text.contains("nothing in this workspace refers to it"),
        "{text}"
    );
    let text = tool(&shared, &a, "references", json!({"symbolName": "again"})).expect("answered");
    assert!(
        text.starts_with("No symbol named again"),
        "it is b's: {text}"
    );

    let lib = a.join("src/lib.rs");
    let at = |line, column| json!({"filePath": lib, "line": line, "column": column});
    let text = tool(&shared, &a, "hover", at(4, 12)).expect("answered");
    assert!(text.contains("pub fn ready(&self) -> bool"), "{text}");
    let text = tool(&shared, &a, "hover", at(2, 1)).expect("answered");
    assert!(text.starts_with("No hover information"), "{text}");

    let mut asked = at(4, 12);
    asked["newName"] = json!("is_up");
    let text = tool(&shared, &a, "rename_symbol", asked).expect("renamed");
    assert!(
        text.starts_with(
            "Successfully renamed symbol to 'is_up'.\nUpdated 2 occurrences across 1 files:"
        ),
        "{text}"
    );
    let source = std::fs::read_to_string(&lib).expect("a's source");
    assert_eq!(source, PHONE.replace("ready", "is_up"));
    let of_b = std::fs::read_to_string(b.join("src/lib.rs")).expect("b's source");
    assert!(of_b.contains("p.ready()"), "b's file is as it was");
    let text = tool(&shared, &a, "references", json!({"symbolName": "is_up"})).expect("answered");
    assert!(
        text.contains("References in File: 1"),
        "the rename is known at once: {text}"
    );
}

#[test]
fn diagnostics_hold_the_servers_and_the_compilers_findings_and_hold_up_nobody() {
    let (shared, [a, b, _]) = worktrees("findings");
    write(&a, "pub fn moved() -> usize {\n    let v = vec![1];\n    drop(v);\n    v.len()\n}\n\npub fn wrong() -> u32 {\n    missing()\n}\n");
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    let checking = {
        let (shared, a) = (shared.clone(), a.clone());
        std::thread::spawn(move || {
            tool(
                &shared,
                &a,
                "diagnostics",
                json!({"filePath": a.join("src/lib.rs")}),
            )
        })
    };
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    assert!(
        !checking.is_finished(),
        "b was answered while a's check ran"
    );
    let text = checking.join().expect("asked").expect("answered");
    assert!(
        text.contains("E0425") && !text.contains("NOT COMPLETE"),
        "{text}"
    );
    write(
        &a,
        "pub fn moved() -> usize {\n    let v = vec![1];\n    drop(v);\n    v.len()\n}\n",
    );
    let text = tool(
        &shared,
        &a,
        "diagnostics",
        json!({"filePath": a.join("src/lib.rs")}),
    )
    .expect("answered");
    assert!(
        text.contains("E0382") && !text.contains("E0425"),
        "what was mended is gone: {text}"
    );
    write(&a, "pub fn fine() {}\n");
    let text = tool(
        &shared,
        &a,
        "diagnostics",
        json!({"filePath": a.join("src/lib.rs")}),
    )
    .expect("answered");
    assert!(text.starts_with("No diagnostics found for"), "{text}");
}

#[test]
fn renaming_a_module_moves_its_file() {
    let (shared, [a, _, _]) = worktrees("module");
    write(
        &a,
        "mod phone;\n\npub fn ask() -> bool {\n    phone::ready()\n}\n",
    );
    std::fs::write(
        a.join("src/phone.rs"),
        "pub fn ready() -> bool {\n    true\n}\n",
    )
    .expect("module");
    let asked =
        json!({"filePath": a.join("src/lib.rs"), "line": 1, "column": 5, "newName": "device"});
    let text = tool(&shared, &a, "rename_symbol", asked).expect("renamed");
    assert!(
        text.contains("Updated 2 occurrences") && text.contains("moved "),
        "{text}"
    );
    let lib = std::fs::read_to_string(a.join("src/lib.rs")).expect("source");
    assert_eq!(
        lib,
        "mod device;\n\npub fn ask() -> bool {\n    device::ready()\n}\n"
    );
    assert!(a.join("src/device.rs").exists() && !a.join("src/phone.rs").exists());
    let text = tool(
        &shared,
        &a,
        "references",
        json!({"symbolName": "device::ready"}),
    )
    .expect("answered");
    assert!(text.contains("References in File: 1\nAt: L4:C13"), "{text}");
}
