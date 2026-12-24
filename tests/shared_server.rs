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
