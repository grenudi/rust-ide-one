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
    let settings = |name: &str| {
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("settings")
            .join(name);
        std::fs::read_to_string(file).expect("our settings")
    };
    let agents = rust_ide_one::compose::overlaid(
        &settings("rust-analyzer.toml"),
        &settings("rust-analyzer-agents.toml"),
    );
    std::fs::write(
        config.join("rust-analyzer.toml"),
        agents.expect("laid over"),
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
        std::fs::write(root.join(".git"), "").expect("a worktree's mark");
        root.canonicalize().expect("canonical")
    });
    let (config, builds) = (base.join("config"), base.join("builds"));
    let home = base.join("builds");
    let shared = Shared::new(move || {
        let mut command = Command::new("rust-analyzer");
        command
            .env("XDG_CONFIG_HOME", &config)
            .env("CARGO", env!("CARGO_BIN_EXE_rust-ide-cargo"))
            .env("RUST_IDE_BUILDS", &builds);
        command
    })
    .building_in(home);
    (Arc::new(shared), roots)
}

fn write(root: &Path, text: &str) {
    std::fs::write(root.join("src/lib.rs"), text).expect("source");
}

/// The lines (from 1) where `boot` is used, in this worktree and in any other, as an agent working in `root` asks.
fn uses(shared: &Shared, root: &Path) -> Result<(Vec<u64>, usize), Trouble> {
    let ready = shared.ready_for(root)?;
    let server = ready.server();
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
    let server = shared.ready_for(&a).expect("ready").server();
    let killed = Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .status()
        .expect("kill");
    assert!(killed.success());
    let told = server.ask("workspace/symbol", json!({"query": "boot"}), WAIT);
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
    shared.leave_unused(Duration::from_secs(3600), |_| {});
    assert_eq!(shared.holds().1, std::slice::from_ref(&a));
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    shared.leave_unused(Duration::ZERO, |_| {});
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

#[test]
fn a_worktree_that_comes_back_is_answered_from_its_files_as_they_are_now() {
    let (shared, [a, b, _]) = worktrees("back");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    // b is not asked about any more and leaves; a, asked since, stays, so the server goes on, and still has b's text
    let since = std::time::Instant::now();
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    shared.leave_unused(since.elapsed(), |_| {});
    assert_eq!(shared.holds().1, std::slice::from_ref(&a));
    let text = "// one\n// two\npub fn boot() {}\n\npub fn other() {\n    boot();\n}\n";
    write(&b, text);
    let told = tool(&shared, &b, "references", json!({"symbolName": "other"})).expect("answered");
    assert!(
        told.contains("(defined at ") && told.contains("lib.rs:5"),
        "{told}"
    );
    let told = tool(&shared, &b, "references", json!({"symbolName": "boot"})).expect("answered");
    assert!(told.contains("At: L6:C5"), "{told}");
    let asked =
        json!({"filePath": b.join("src/lib.rs"), "line": 3, "column": 8, "newName": "start"});
    tool(&shared, &b, "rename_symbol", asked).expect("renamed");
    let now = std::fs::read_to_string(b.join("src/lib.rs")).expect("source");
    assert_eq!(
        now,
        text.replace("boot", "start"),
        "a rename never lands elsewhere"
    );
}

/// While it was away another joined, and the server sorted its files among the libraries: there no name is searched for, no
/// finding is given and nothing is renamed.
#[test]
fn a_worktree_that_comes_back_after_another_joined_is_searched_again() {
    let (shared, [a, b, c]) = worktrees("sorted");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    let since = std::time::Instant::now();
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    shared.leave_unused(since.elapsed(), |_| {});
    assert_eq!(shared.holds().1, std::slice::from_ref(&a));
    assert_eq!(uses(&shared, &c), Ok((vec![4], 0)));
    for name in ["references", "definition"] {
        let told = tool(&shared, &b, name, json!({"symbolName": "boot"})).expect("answered");
        assert!(
            told.contains(&*b.join("src/lib.rs").to_string_lossy()),
            "{name}: {told}"
        );
    }
    let asked =
        json!({"filePath": b.join("src/lib.rs"), "line": 1, "column": 8, "newName": "start"});
    tool(&shared, &b, "rename_symbol", asked).expect("renamed");
    let now = std::fs::read_to_string(b.join("src/lib.rs")).expect("source");
    assert_eq!(
        now,
        "pub fn start() {}\n\npub fn once() {\n    start();\n}\n"
    );
}

#[test]
fn two_checks_at_once_are_each_waited_for() {
    let (shared, [a, b, _]) = worktrees("checks");
    for (root, name) in [(&a, "steps-a"), (&b, "steps-b")] {
        let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("manifest");
        std::fs::write(
            root.join("Cargo.toml"),
            manifest.replace("\"steps\"", &format!("\"{name}\"")),
        )
        .expect("named apart");
        write(
            root,
            "pub fn moved() -> usize {\n    let v = vec![1];\n    drop(v);\n    v.len()\n}\n",
        );
        shared.ready_for(root).expect("joined");
    }
    for round in 0..3 {
        std::thread::scope(|s| {
            for root in [&a, &b] {
                let shared = &shared;
                s.spawn(move || {
                    let file = root.join("src/lib.rs");
                    let text = tool(shared, root, "diagnostics", json!({"filePath": file}))
                        .expect("answered");
                    assert!(
                        text.contains("E0382") || text.contains("NOT COMPLETE"),
                        "round {round}: {text}"
                    );
                });
            }
        });
        for root in [&a, &b] {
            let text = format!("// {round}\npub fn moved() -> usize {{\n    let v = vec![1];\n    drop(v);\n    v.len()\n}}\n");
            write(root, &text);
        }
    }
}

#[test]
fn a_worktree_inside_anothers_folder_is_no_part_of_it() {
    let (shared, [a, _, _]) = worktrees("nested");
    let inner = a.join("worktrees/inner");
    std::fs::create_dir_all(inner.join("src")).expect("folder");
    std::fs::copy(a.join("Cargo.toml"), inner.join("Cargo.toml")).expect("manifest");
    write(
        &inner,
        "pub fn boot() {}\n\npub fn of_the_inner() {\n    boot();\n}\n",
    );
    std::fs::write(inner.join(".git"), "").expect("a worktree's mark");
    assert_eq!(uses(&shared, &inner), Ok((vec![4], 0)));
    let text = tool(&shared, &a, "references", json!({"symbolName": "boot"})).expect("answered");
    assert!(
        text.contains(&a.join("src/lib.rs").display().to_string()),
        "{text}"
    );
    assert!(
        !text.contains(&inner.display().to_string()),
        "another agent's worktree: {text}"
    );
}

#[test]
fn a_broken_cargo_setting_in_one_worktree_stops_nobody_else_and_is_over_once_mended() {
    let (shared, [a, b, c]) = worktrees("setting");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    let setting = b.join(".cargo/config.toml");
    std::fs::create_dir_all(b.join(".cargo")).expect("folder");
    std::fs::write(&setting, "[build\n").expect("broken setting");
    let told = uses(&shared, &b).expect_err("cargo cannot read it");
    assert!(
        matches!(&told, Trouble::NotReady(why) if why.contains("cargo cannot read")),
        "{told:?}"
    );
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    assert_eq!(uses(&shared, &c), Ok((vec![4], 0)));
    std::fs::remove_file(&setting).expect("mended");
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
}

const MOVED: &str =
    "pub fn moved() -> usize {\n    let v = vec![1];\n    drop(v);\n    v.len()\n}\n";

fn findings(shared: &Shared, root: &Path) -> String {
    tool(
        shared,
        root,
        "diagnostics",
        json!({"filePath": root.join("src/lib.rs")}),
    )
    .expect("answered")
}

#[test]
fn a_broken_file_is_never_clean_while_other_worktrees_come_and_go() {
    let (shared, [a, b, c]) = worktrees("coming");
    write(&a, MOVED);
    shared.ready_for(&a).expect("joined");
    // it ends of itself, so that a failed ask is told and not waited on for ever
    let until = std::time::Instant::now() + Duration::from_secs(40);
    std::thread::scope(|s| {
        s.spawn(|| {
            while std::time::Instant::now() < until {
                for root in [&b, &c] {
                    let _ = shared.ready_for(root);
                    std::thread::sleep(Duration::from_millis(700));
                }
                // both leave: a was asked about since
                let since = std::time::Instant::now();
                let _ = shared.ready_for(&a);
                shared.leave_unused(since.elapsed(), |_| {});
            }
        });
        for n in 0.. {
            write(&a, &format!("// {n}\n{MOVED}"));
            let text = findings(&shared, &a);
            assert!(
                text.contains("E0382") || text.contains("NOT COMPLETE"),
                "ask {n}: {text}"
            );
            if std::time::Instant::now() > until {
                assert!(text.contains("E0382"), "told once they are quiet: {text}");
                break;
            }
        }
    });
}

#[test]
fn a_crate_beside_the_workspace_is_read_as_it_is_now_and_a_rename_in_it_lands_right() {
    let (shared, [a, _, _]) = worktrees("beside");
    let lib = a.join("lib");
    std::fs::create_dir_all(lib.join("src")).expect("folder");
    std::fs::rename(a.join("Cargo.toml"), a.join("whole.toml"))
        .expect("the workspace goes a folder down");
    let app = a.join("app");
    std::fs::create_dir_all(app.join("src")).expect("folder");
    std::fs::write(app.join("Cargo.toml"), "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nlib = { path = \"../lib\" }\n\n[workspace]\n").expect("manifest");
    std::fs::write(
        lib.join("Cargo.toml"),
        "[package]\nname = \"lib\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("manifest");
    write(&lib, "pub fn value() -> u32 {\n    1\n}\n");
    write(&app, "pub fn n() -> u32 {\n    lib::value()\n}\n");
    let hover = json!({"filePath": app.join("src/lib.rs"), "line": 2, "column": 10});
    let text = tool(&shared, &app, "hover", hover.clone()).expect("answered");
    assert!(text.contains("-> u32"), "{text}");
    write(&lib, "pub fn first() -> u8 {\n    0\n}\npub fn other() -> u8 {\n    0\n}\npub fn value() -> u64 {\n    1\n}\n");
    let text = tool(&shared, &app, "hover", hover).expect("answered");
    assert!(text.contains("-> u64"), "as it is now: {text}");
    let mut asked = json!({"filePath": app.join("src/lib.rs"), "line": 2, "column": 10});
    asked["newName"] = json!("amount");
    tool(&shared, &app, "rename_symbol", asked).expect("renamed");
    let now = std::fs::read_to_string(lib.join("src/lib.rs")).expect("source");
    assert!(
        now.contains("fn amount() -> u64") && now.contains("fn first()"),
        "{now}"
    );
}

#[test]
fn what_kept_the_compiler_from_a_file_is_said_and_never_clean() {
    let (shared, [a, b, _]) = worktrees("kept");
    write(&a, MOVED);
    std::fs::write(
        a.join("build.rs"),
        "fn main() {\n    panic!(\"no such tool\");\n}\n",
    )
    .expect("build script");
    let text = findings(&shared, &a);
    assert!(
        text.contains("NOT COMPLETE") && text.contains("build"),
        "its build script failed: {text}"
    );
    // an error in another file of the crate can keep the compiler from this one
    write(&b, "mod other;\n\npub fn fine() {}\n");
    std::fs::write(
        b.join("src/other.rs"),
        "pub fn wrong() -> u32 {\n    \"no number\"\n}\n",
    )
    .expect("source");
    let text = findings(&shared, &b);
    assert!(
        text.contains("NOT COMPLETE") && text.contains("could not compile"),
        "{text}"
    );
}

#[test]
fn a_worktree_the_server_cannot_load_for_no_fault_found_stops_nobody_twice() {
    let (shared, [a, b, _]) = worktrees("thrash");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    // only the server's own cargo fails for b: a file lies where its build folder would be
    let builds = a.parent().expect("base").join("builds");
    let folder = rust_ide_one::builds::folder_for(&builds, &b).expect("b's folder");
    std::fs::remove_dir_all(&folder).expect("removed");
    std::fs::write(&folder, "").expect("in its place");
    assert!(uses(&shared, &b).is_err());
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    let server = shared.holds().0;
    for _ in 0..3 {
        let told = uses(&shared, &b).expect_err("still");
        assert!(matches!(told, Trouble::NotReady(_)), "{told:?}");
        assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    }
    assert_eq!(
        shared.holds().0,
        server,
        "no restart for what is known not to load"
    );
    std::fs::remove_file(&folder).expect("mended");
    write(
        &b,
        "pub fn boot() {}\n\n\npub fn once() {\n    boot();\n}\n",
    );
    assert_eq!(
        uses(&shared, &b),
        Ok((vec![5], 0)),
        "tried again once its files changed"
    );
}

#[test]
fn one_server_holds_so_many_and_the_one_unasked_longest_makes_room() {
    let (shared, [a, _, _]) = worktrees("many");
    let roots: Vec<PathBuf> = (0..=rust_ide_one::shared::MOST_JOINED)
        .map(|n| beside(&a, &format!("tree-{n}")))
        .collect();
    shared.make_room_after(Duration::ZERO);
    for root in &roots {
        assert_eq!(uses(&shared, root), Ok((vec![4], 0)));
    }
    let held = shared.holds().1;
    assert_eq!(held.len(), rust_ide_one::shared::MOST_JOINED);
    assert!(!held.contains(&roots[0]), "the first asked about made room");
    assert_eq!(
        uses(&shared, &roots[0]),
        Ok((vec![4], 0)),
        "and comes back when asked for"
    );
    let asked = json!({"symbolName": "boot"});
    let told = tool(&shared, &roots[1], "references", asked).expect("answered");
    assert!(told.contains("At: L4:C5"), "and is searched again: {told}");
}

#[test]
fn two_askers_in_one_worktree_are_both_told_the_whole() {
    let (shared, [a, _, _]) = worktrees("both");
    write(&a, MOVED);
    findings(&shared, &a);
    // the second begins at one moment after another of the first's check and the second it waits for what was published
    for n in 0..10 {
        write(&a, &format!("// {n}\npub fn fine() {{}}\n"));
        std::thread::scope(|s| {
            for late in [0, 300 + 170 * n] {
                let (shared, a) = (&shared, &a);
                s.spawn(move || {
                    std::thread::sleep(Duration::from_millis(late));
                    let text = findings(shared, a);
                    assert!(!text.contains("NOT COMPLETE"), "{late} ms late: {text}");
                });
            }
        });
    }
}

#[test]
fn a_slow_worktree_and_those_that_crowd_it_are_each_answered() {
    let (shared, [a, _, _]) = worktrees("waits");
    // its first load outlasts the others' joining
    std::fs::write(
        a.join("build.rs"),
        "fn main() {\n    std::thread::sleep(std::time::Duration::from_secs(12));\n}\n",
    )
    .expect("build script");
    let others: Vec<PathBuf> = (0..rust_ide_one::shared::MOST_JOINED)
        .map(|n| beside(&a, &format!("busy-{n}")))
        .collect();
    shared.make_room_after(Duration::ZERO);
    let (last, held) = others.split_last().expect("some");
    for root in held {
        assert_eq!(uses(&shared, root), Ok((vec![4], 0)));
    }
    std::thread::scope(|s| {
        let slow = s.spawn(|| tool(&shared, &a, "references", json!({"symbolName": "boot"})));
        while !shared.holds().1.contains(&a) {
            std::thread::sleep(Duration::from_millis(50));
        }
        // no worktree is safe from making room, and more ask than the server holds
        for root in held.iter().chain([last]) {
            s.spawn(|| {
                for _ in 0..3 {
                    assert_eq!(uses(&shared, root), Ok((vec![4], 0)));
                }
            });
        }
        let text = slow.join().expect("asked").expect("answered");
        assert!(text.contains("References in File: 1"), "{text}");
    });
}

#[test]
fn a_check_ends_with_its_server() {
    use rust_ide_one::proc::{alive, family};
    let (shared, [a, _, _]) = worktrees("ends");
    std::fs::write(
        a.join("build.rs"),
        "fn main() {\n    println!(\"cargo:rerun-if-changed=slow\");\n    if std::path::Path::new(\"slow\").exists() {\n        std::thread::sleep(std::time::Duration::from_secs(40));\n    }\n}\n",
    )
    .expect("build script");
    shared.ready_for(&a).expect("joined");
    std::fs::write(a.join("slow"), "").expect("from now on it is slow");
    let server = shared.holds().0.expect("runs");
    let is_script = |pid: &u32| {
        std::fs::read_to_string(format!("/proc/{pid}/comm"))
            .is_ok_and(|name| name.starts_with("build"))
    };
    std::thread::scope(|s| {
        let asked = s.spawn(|| {
            tool(
                &shared,
                &a,
                "diagnostics",
                json!({"filePath": a.join("src/lib.rs")}),
            )
        });
        let since = std::time::Instant::now();
        let mut checking = family(server);
        while !checking.iter().any(is_script) {
            assert!(since.elapsed() < WAIT, "the check began");
            std::thread::sleep(Duration::from_millis(100));
            checking = family(server);
        }
        shared.end();
        std::thread::sleep(Duration::from_secs(2));
        let left: Vec<u32> = checking.into_iter().filter(|p| alive(*p)).collect();
        assert!(left.is_empty(), "still running: {left:?}");
        assert!(matches!(
            asked.join().expect("asked"),
            Err(Trouble::NotReady(_))
        ));
    });
}

/// The one whose turn comes after the server died was brought in by the one before it, into the dead server: the next one
/// must be told of it, or it is asked about a worktree it was not given and later edits are never told.
#[test]
fn a_server_that_dies_between_two_turns_loses_neither() {
    let (shared, [a, b, c]) = worktrees("turns");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    let still = shared.ready_for(&a).expect("ready");
    let killed = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        for root in [&b, &c] {
            let (shared, killed) = (&shared, &killed);
            s.spawn(move || {
                let ready = shared.ready_for(root).expect("ready");
                if !killed.swap(true, std::sync::atomic::Ordering::SeqCst) {
                    let pid = shared.holds().0.expect("a server");
                    let kill = ["-KILL", "--", &format!("-{pid}")];
                    let status = Command::new("kill").args(kill).status();
                    assert!(status.expect("kill").success());
                    while !ready.server().is_over() {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                }
            });
        }
        // both wait for their turn before the first has it
        std::thread::sleep(Duration::from_secs(4));
        drop(still);
    });
    for root in [&b, &c] {
        write(
            root,
            "pub fn boot() {}\n\npub fn once() {\n    boot();\n    boot();\n}\n",
        );
        assert_eq!(uses(&shared, root), Ok((vec![4, 5], 0)));
        assert!(shared.holds().1.contains(root), "{:?}", shared.holds());
    }
}

/// The server holds the worktrees it was told of and no other: the one it was started for leaves like any other, and once it
/// has left its broken manifest is nobody's trouble.
#[test]
fn the_worktree_a_server_was_started_for_leaves_it_too() {
    let (shared, [a, b, _]) = worktrees("first");
    assert_eq!(uses(&shared, &a), Ok((vec![4], 0)));
    let since = std::time::Instant::now();
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    shared.leave_unused(since.elapsed(), |_| {});
    assert_eq!(shared.holds().1, std::slice::from_ref(&b));
    let server = shared.holds().0;
    std::fs::write(a.join("Cargo.toml"), "[package\n").expect("broken");
    // a new file has the server read its workspaces anew
    std::fs::write(b.join("src/more.rs"), "").expect("source");
    assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
    assert_eq!(shared.holds().0, server, "the same server");
}

/// A crate outside the repository belongs to whose worktree builds with it: by its path, or in the place of a crate from the
/// registry. One both build with is in both their answers.
#[test]
fn a_crate_only_another_worktree_builds_with_is_in_nobody_elses_answer() {
    let (shared, [a, b, _]) = worktrees("whose");
    let krate = |name: &str, folder: &str, text: &str| {
        let root = a.with_file_name(folder);
        std::fs::create_dir_all(root.join("src")).expect("folder");
        let manifest =
            format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2021\"\n");
        std::fs::write(root.join("Cargo.toml"), manifest).expect("manifest");
        write(&root, text);
    };
    krate("both", "both", "pub fn of_both() {}\n");
    krate("lib", "lib-of-a", "pub fn value() {}\n");
    krate(
        "lib",
        "lib-of-b",
        "pub fn value() {}\npub fn secret_of_b() {}\n",
    );
    krate("patched", "patched-of-b", "pub fn patched_by_b() {}\n");
    krate("linked", "linked-of-b", "pub fn linked_by_b() {}\n");
    std::os::unix::fs::symlink(
        a.with_file_name("linked-of-b"),
        a.with_file_name("link-of-b"),
    )
    .expect("link");
    let both = "\n[dependencies]\nboth = { path = \"../both\" }\nlib = { path = ";
    let of_a = "\"../lib-of-a\" }\n";
    let of_b = "\"../lib-of-b\" }\nlinked = { path = \"../link-of-b\" }\npatched = \"1\"\n\n[patch.crates-io]\npatched = { path = \"../patched-of-b\" }\n";
    for (root, needs) in [(&a, of_a), (&b, of_b)] {
        let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("manifest");
        let text = manifest + both + needs;
        std::fs::write(root.join("Cargo.toml"), text).expect("manifest");
        std::fs::create_dir_all(root.join(".cargo")).expect("folder");
        let offline = "[net]\noffline = true\n";
        std::fs::write(root.join(".cargo/config.toml"), offline).expect("setting");
    }
    write(&b, "pub fn uses() {\n    both::of_both();\n    lib::value();\n    patched::patched_by_b();\n}\n");
    write(
        &a,
        "pub fn uses() {\n    both::of_both();\n    lib::value();\n}\n",
    );
    let ask = |root: &Path, tell: &str, name: &str| {
        tool(&shared, root, tell, json!({"symbolName": name})).expect("answered")
    };
    let since = std::time::Instant::now();
    for left in [false, true] {
        for name in ["secret_of_b", "patched_by_b", "linked_by_b"] {
            let text = ask(&b, "definition", name);
            assert!(text.contains(&format!("pub fn {name}")), "b's own: {text}");
        }
        ask(&a, "definition", "value");
        if left {
            // what b left behind is still b's
            shared.leave_unused(since.elapsed(), |_| {});
            let last = std::time::Instant::now();
            ask(&a, "definition", "value");
            shared.leave_unused(last.elapsed(), |_| {});
            assert_eq!(shared.holds().1, std::slice::from_ref(&a));
        }
        for name in ["secret_of_b", "patched_by_b", "linked_by_b"] {
            let text = ask(&a, "definition", name);
            assert!(text.starts_with("No symbol named"), "left {left}: {text}");
        }
        let text = ask(&a, "references", "value");
        assert!(
            text.contains("lib.rs") && !text.contains("of-b"),
            "left {left}: {text}"
        );
        assert!(ask(&a, "definition", "uses").contains("/a/src/lib.rs"));
        let text = ask(&a, "definition", "of_both");
        assert!(text.contains("/both/src/lib.rs"), "left {left}: {text}");
    }
}

/// However cargo comes to a crate outside the worktree, it is the asker's own, also when another builds with it too; and what
/// is changed in it is known.
#[test]
fn what_cargo_builds_with_is_ones_own_however_it_is_named() {
    let (shared, [a, b, _]) = worktrees("named");
    let base = a.parent().expect("base");
    let put = |file: &str, text: &str| {
        let path = base.join(file);
        std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        std::fs::write(path, text).expect("file");
    };
    let package = |name: &str, needs: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2021\"\n\n[dependencies]\n{needs}\n")
    };
    // the crate, its folder, how a comes to it
    let crates = [
        ("by_config", "by-config", "by_config = \"1\""),
        ("by_paths", "by-paths", "by_paths = \"1\""),
        ("by_table", "by-table", "by_table = \"1\""),
        (
            "by_unlisted",
            "by-unlisted",
            "x = { path = \"../holder/x\" }",
        ),
        ("by_vendored", "by-vendored", "v = { path = \"vendor/v\" }"),
        ("by_link", "real", "by_link = { path = \"../link\" }"),
        (
            "in_its_own_repository",
            "repository",
            "in_its_own_repository = { path = \"../repository\" }",
        ),
    ];
    let text = |name: &str| format!("pub fn of_{name}() {{}}\n");
    for (name, folder, _) in &crates {
        put(
            &format!("{folder}/Cargo.toml"),
            &(package(name, "") + "[workspace]\n"),
        );
        put(&format!("{folder}/src/lib.rs"), &text(name));
    }
    put("repository/.git", "");
    std::os::unix::fs::symlink(base.join("real"), base.join("link")).expect("link");
    put("holder/Cargo.toml", "[workspace]\nmembers = []\n");
    put(
        "holder/x/Cargo.toml",
        &package("x", "by_unlisted = { path = \"../../by-unlisted\" }"),
    );
    put("holder/x/src/lib.rs", "");
    put(
        "a/vendor/v/Cargo.toml",
        &package("v", "by_vendored = { path = \"../../../by-vendored\" }"),
    );
    put("a/vendor/v/src/lib.rs", "");
    let needs: Vec<&str> = crates.iter().map(|(_, _, needs)| *needs).collect();
    let patches = "\n[patch.crates-io]\nby_table = {\n    path = \"../by-table\",\n}\nby_paths = { path = \"../by-paths\" }\n\n[workspace]\nexclude = [\"vendor\"]\n";
    put(
        "a/Cargo.toml",
        &(package("steps", &needs.join("\n")) + patches),
    );
    put("a/.cargo/config.toml", "paths = [\"../by-paths\"]\n\n[net]\noffline = true\n\n[patch.crates-io]\nby_config = { path = \"../by-config\" }\n");
    // and one of b's holds a's whole worktree
    put("src/lib.rs", "");
    put(
        "Cargo.toml",
        "[package]\nname = \"around\"\nversion = \"1.0.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    let plain: Vec<String> = crates
        .iter()
        .map(|(name, folder, _)| format!("{name} = {{ path = \"../{folder}\" }}"))
        .collect();
    put(
        "b/Cargo.toml",
        &(package(
            "steps",
            &(plain.join("\n") + "\naround = { path = \"..\" }"),
        ) + "\n[workspace]\n"),
    );
    let find = |name: &str| {
        tool(&shared, &a, "definition", json!({"symbolName": name})).expect("answered")
    };
    for with_b in [false, true] {
        if with_b {
            assert_eq!(uses(&shared, &b), Ok((vec![4], 0)));
            assert_eq!(uses(&shared, &base.join("repository")).map(|_| ()), Ok(()));
        }
        let missed: Vec<&str> = crates
            .iter()
            .map(|(name, _, _)| *name)
            .filter(|name| !find(&format!("of_{name}")).contains(&format!("pub fn of_{name}")))
            .collect();
        assert!(missed.is_empty(), "with b {with_b}: {missed:?}");
    }
    for (name, folder, _) in &crates {
        put(
            &format!("{folder}/src/lib.rs"),
            &(text(name) + &format!("pub fn new_{name}() {{}}\n")),
        );
    }
    assert!(find("boot").contains("/a/src/lib.rs"));
    let stale: Vec<&str> = crates
        .iter()
        .map(|(name, _, _)| *name)
        .filter(|name| !find(&format!("new_{name}")).contains(&format!("pub fn new_{name}")))
        .collect();
    assert!(stale.is_empty(), "{stale:?}");
}

#[test]
fn nobody_is_told_what_ails_anothers_worktree() {
    let (shared, [a, b, _]) = worktrees("ails");
    let manifest = std::fs::read_to_string(b.join("Cargo.toml")).expect("manifest");
    let needs = "\n[dependencies]\nno-such-crate = \"1\"\n";
    std::fs::create_dir_all(b.join(".cargo")).expect("folder");
    std::fs::write(b.join(".cargo/config.toml"), "[net]\noffline = true\n").expect("setting");
    std::fs::write(b.join("Cargo.toml"), manifest + needs).expect("manifest");
    tool(&shared, &b, "references", json!({"symbolName": "boot"})).expect("answered all the same");
    let text = tool(&shared, &a, "references", json!({"symbolName": "once"})).expect("answered");
    assert!(
        text.contains("nothing in this workspace refers to it"),
        "{text}"
    );
    assert!(
        !text.contains("no-such-crate") && !text.contains(&*b.to_string_lossy()),
        "{text}"
    );
}

/// What a worktree holds, and so what is true of it.
#[derive(Clone, Copy, Debug)]
struct Holds {
    /// Empty lines before its text, so that no two states are answered alike.
    above: usize,
    /// Whether the compiler refuses its text.
    refused: bool,
    /// Whether a second file uses `boot` too.
    more: bool,
    /// Whether cargo can read its manifest.
    reads: bool,
}

impl Holds {
    fn put(self, root: &Path) {
        let refused = if self.refused { MOVED } else { "" };
        let more = if self.more { "pub mod more;\n" } else { "" };
        let above = "\n".repeat(self.above);
        write(
            root,
            &format!(
                "{above}pub fn boot() {{}}\npub fn once() {{\n    boot();\n}}\n{more}{refused}"
            ),
        );
        let second = root.join("src/more.rs");
        if self.more {
            std::fs::write(second, "pub fn twice() {\n    crate::boot();\n}\n").expect("source");
        } else {
            let _ = std::fs::remove_file(second);
        }
        let package =
            "[package]\nname = \"steps\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";
        let manifest = if self.reads { package } else { "[package\n" };
        std::fs::write(root.join("Cargo.toml"), manifest).expect("manifest");
    }

    /// Asks about `root` and says what is wrong with the answer. Only who asks `alone` must get the compiler's whole answer:
    /// others who join during a check may keep it from being whole, which it then says.
    fn wrong(self, shared: &Shared, root: &Path, compiler: bool, alone: bool) -> Option<String> {
        let ask = || {
            if compiler {
                let file = root.join("src/lib.rs");
                return tool(shared, root, "diagnostics", json!({"filePath": file}));
            }
            tool(shared, root, "references", json!({"symbolName": "boot"}))
        };
        // another may kill the server while it is asked: "not ready, ask again" is an honest answer, but not for ever
        let mut asked = ask();
        for _ in 0..5 {
            if alone || asked.is_ok() || !self.reads {
                break;
            }
            asked = ask();
        }
        let told = match asked {
            Err(why) if self.reads => return Some(format!("no answer: {why:?}")),
            Err(_) => return None,
            Ok(told) if !self.reads => return Some(format!("an answer from no workspace: {told}")),
            Ok(told) => told,
        };
        let right = if compiler {
            match told.contains("NOT COMPLETE") {
                true => !alone,
                false => told.contains("E0382") == self.refused,
            }
        } else {
            let own = root.to_string_lossy();
            told.contains(&format!("At: L{}:C5", self.above + 3))
                && told.contains("more.rs") == self.more
                && told.split("/shared-any-").skip(1).all(|place| {
                    own.split("/shared-any-")
                        .nth(1)
                        .is_some_and(|o| place.starts_with(o))
                })
        };
        (!right).then_some(told)
    }
}

/// An order nobody chose, which can be played again: splitmix64 from the number it began with.
struct Order(u64);

impl Order {
    /// `RUST_IDE_ONE_ORDER`, any number, plays another order than the usual one.
    fn asked_for() -> Order {
        let order = std::env::var("RUST_IDE_ONE_ORDER").ok();
        Order(order.map_or(1, |n| n.parse().expect("a number")))
    }

    fn any(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (mixed ^ (mixed >> 31)) as usize % below
    }
}

/// One worktree more than the server holds, each with a line more above its text.
fn too_many(a: &Path) -> Vec<(PathBuf, Holds)> {
    (0..=rust_ide_one::shared::MOST_JOINED)
        .map(|above| {
            let root = beside(a, &format!("tree-{above}"));
            let holds = Holds {
                above,
                refused: false,
                more: false,
                reads: true,
            };
            holds.put(&root);
            (root, holds)
        })
        .collect()
}

/// Edits, breaks, mends or leaves one of `trees` and asks about it, so many times: every answer is what its files say.
fn play(
    shared: &Shared,
    trees: &mut [(PathBuf, Holds)],
    mut order: Order,
    steps: u32,
    alone: bool,
) {
    let mut done = Vec::new();
    let mut last = std::time::Instant::now();
    for _ in 0..steps {
        let which = order.any(trees.len());
        let (root, holds) = &mut trees[which];
        let what = match order.any(8) {
            0 => {
                holds.above = order.any(9);
                "edited"
            }
            1 => {
                holds.refused = !holds.refused;
                "refused or not"
            }
            2 => {
                holds.more = !holds.more;
                "a file more or less"
            }
            3 => {
                holds.reads = !holds.reads;
                "manifest broken or mended"
            }
            // the server lives on with the one asked about last, and knows those that left
            4 | 5 => {
                shared.leave_unused(last.elapsed(), |_| {});
                "the others left"
            }
            6 if order.any(4) == 0 => {
                shared.leave_unused(Duration::ZERO, |_| {});
                "all left"
            }
            6 => {
                if let Some(pid) = shared.holds().0 {
                    let kill = ["-KILL", "--", &format!("-{pid}")];
                    let _ = Command::new("kill").args(kill).status();
                }
                "the server was killed"
            }
            _ => "only asked",
        };
        if matches!(
            what,
            "edited" | "refused or not" | "a file more or less" | "manifest broken or mended"
        ) {
            holds.put(root);
        }
        let compiler = order.any(3) == 0;
        done.push(format!(
            "{}: {what}, compiler {compiler}, {holds:?}",
            root.display()
        ));
        last = std::time::Instant::now();
        let wrong = holds.wrong(shared, root, compiler, alone);
        println!(
            "{:3} s {}",
            last.elapsed().as_secs(),
            done.last().expect("one")
        );
        if let Some(wrong) = wrong {
            panic!("after\n{}\nit was told: {wrong}", done.join("\n"));
        }
    }
}

#[test]
fn in_any_order_every_answer_is_what_the_files_say() {
    let (shared, [a, _, _]) = worktrees("any");
    shared.make_room_after(Duration::ZERO);
    play(&shared, &mut too_many(&a), Order::asked_for(), 24, true);
}

/// Each worktree has an agent of its own, all at work at once, and none is safe from making room or being taken for unused.
#[test]
fn of_many_at_once_each_is_told_what_its_own_files_say() {
    let (shared, [a, _, _]) = worktrees("any-at-once");
    shared.make_room_after(Duration::ZERO);
    let mut order = Order::asked_for();
    std::thread::scope(|s| {
        for mut tree in too_many(&a) {
            let (shared, order) = (&shared, Order(order.any(usize::MAX) as u64));
            s.spawn(move || play(shared, std::slice::from_mut(&mut tree), order, 8, false));
        }
    });
}

/// One more worktree of the repository `a` is of.
fn beside(a: &Path, name: &str) -> PathBuf {
    let root = a.with_file_name(name);
    std::fs::create_dir_all(root.join("src")).expect("folder");
    std::fs::copy(a.join("Cargo.toml"), root.join("Cargo.toml")).expect("manifest");
    std::fs::write(root.join(".git"), "").expect("a worktree's mark");
    write(
        &root,
        "pub fn boot() {}\n\npub fn once() {\n    boot();\n}\n",
    );
    root
}
