//! Proofs of the kernel's languages through the agents' front (decision 2026-12-03-c-devicetree-kconfig-served): C by
//! clangd from the compilation database of the build (`rust-ide-compdb`), devicetree and Kconfig by their own servers.
//!
//! The C proof needs a kernel worktree and the object tree of a build of it, which are the machine's and take minutes to
//! make; it is `#[ignore]`d and run on the lab with
//!   RUST_IDE_KERNEL_WORKTREE=<worktree> RUST_IDE_KERNEL_OBJTREE=<its O= folder> cargo test --test kernel -- --ignored
//! (the worktree is rebuilt in its drivers/clk/qcom after the rename, and restored with git). The devicetree and Kconfig
//! proofs run on small captured files.

mod common;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn text(answer: &Value) -> String {
    answer["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// Asks again, while the server is starting or indexing, until `done` likes the answer or `limit` is up; the last answer.
fn ask_until(
    front: &mut common::Mcp,
    tool: &str,
    arguments: Value,
    limit: Duration,
    done: impl Fn(&str) -> bool,
) -> String {
    let began = Instant::now();
    loop {
        let said = text(&front.ask("tools/call", json!({"name": tool, "arguments": arguments})));
        if done(&said) || began.elapsed() > limit {
            return said;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

fn env_path(name: &str) -> PathBuf {
    PathBuf::from(
        std::env::var_os(name)
            .unwrap_or_else(|| panic!("{name} names the kernel worktree/objtree for this proof")),
    )
}

/// A session in a folder with no project and a broker of its own, for a project the session does not start in.
fn session(project: &Path) -> (common::Mcp, common::BrokerEnv) {
    let folder = project.with_file_name(format!(
        "session-of-{}",
        project.file_name().expect("a name").to_string_lossy()
    ));
    std::fs::create_dir_all(&folder).expect("a folder with no project");
    let broker = common::BrokerEnv::new(&folder);
    let (front, _) = common::Mcp::start(broker.front(), &folder);
    (front, broker)
}

fn fixture_project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let base = std::env::var_os("AGENT_BUILD")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("kernel-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join(".git")).expect("a repository");
    for (path, body) in files {
        let file = base.join(path);
        std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
        std::fs::write(&file, body).expect("file");
    }
    base
}

const SOC_DTSI: &str =
    "/ {\n\tsoc {\n\t\tuart0: serial@1000 {\n\t\t\tcompatible = \"x,uart\";\n\t\t};\n\t};\n};\n";
const BOARD_DTS: &str = "/dts-v1/;\n#include \"soc.dtsi\"\n\n&uart0 {\n\tstatus = \"okay\";\n};\n";

#[test]
fn a_devicetree_label_resolves_to_its_node_through_a_rename_and_nothing_started_before() {
    let project = fixture_project("dts", &[("soc.dtsi", SOC_DTSI), ("board.dts", BOARD_DTS)]);
    let (mut front, broker) = session(&project);
    assert!(
        broker.bridges().is_empty(),
        "a session that touches no file starts no server"
    );
    // `&uart0` is on line 4 of board.dts. dts-lsp has no hover or workspace symbols, so a label is followed by renaming it:
    // the reference in board.dts and the node's label in soc.dtsi change together only if the server resolved one to the other.
    let board = project.join("board.dts");
    let said = ask_until(
        &mut front,
        "rename_symbol",
        json!({"filePath": board, "line": 4, "column": 3, "newName": "console0"}),
        Duration::from_secs(60),
        |t| !t.contains("could not answer") && !t.contains("Method not found"),
    );
    let soc = std::fs::read_to_string(project.join("soc.dtsi")).expect("soc.dtsi");
    let board = std::fs::read_to_string(board).expect("board.dts");
    assert!(
        soc.contains("console0: serial") && board.contains("&console0"),
        "the label did not resolve to its node ({said}):\n{soc}\n{board}"
    );
    let servers: Vec<String> = broker.bridges().into_iter().map(|(_, s)| s).collect();
    assert_eq!(servers, ["dts-lsp"], "one server for the kind touched");
}

const KCONFIG: &str = "config QCOM_FOO\n\tbool \"Foo\"\n\thelp\n\t  The foo driver.\n\nconfig QCOM_BAR\n\tbool \"Bar\"\n\tdepends on QCOM_FOO\n";

#[test]
fn a_kconfig_symbol_resolves_to_its_definition_by_the_name_the_file_keeps() {
    let project = fixture_project(
        "kconfig",
        &[
            ("drivers/Kconfig", KCONFIG),
            (
                "lib/Kconfig.debug",
                "config DEBUG_X\n\tbool \"X\"\n\tselect QCOM_FOO\n",
            ),
        ],
    );
    let (mut front, _broker) = session(&project);
    let _ = ask_until(
        &mut front,
        "hover",
        json!({"filePath": project.join("drivers/Kconfig"), "line": 8, "column": 14}),
        Duration::from_secs(5),
        |_| true,
    );
    let said = ask_until(
        &mut front,
        "definition",
        json!({"symbolName": "QCOM_FOO"}),
        Duration::from_secs(60),
        |t| t.contains("QCOM_FOO"),
    );
    assert!(
        said.contains("drivers/Kconfig") && said.contains("QCOM_FOO"),
        "{said}"
    );
    // The other kernel spelling, Kconfig.debug, is the same kind: its `select QCOM_FOO` is a reference to that symbol.
    let refs = ask_until(
        &mut front,
        "references",
        json!({"symbolName": "QCOM_FOO"}),
        Duration::from_secs(60),
        |t| t.contains("Kconfig.debug"),
    );
    assert!(
        refs.contains("Kconfig.debug") && refs.contains("drivers/Kconfig"),
        "{refs}"
    );
    let table = rust_ide_one::languages::Table::declared();
    assert_eq!(
        table
            .kind_of(&project.join("lib/Kconfig.debug"))
            .map(|k| k.id.as_str()),
        Some("kconfig")
    );
}

#[test]
#[ignore = "needs a built kernel worktree: RUST_IDE_KERNEL_WORKTREE and RUST_IDE_KERNEL_OBJTREE (see the file's header)"]
fn a_driver_function_is_found_and_renamed_across_files_and_the_build_agrees() {
    let tree = env_path("RUST_IDE_KERNEL_WORKTREE");
    let objtree = env_path("RUST_IDE_KERNEL_OBJTREE");
    // The proof renames files of the worktree and puts them back with git: only a clean tree is given to it.
    let dirty = Command::new("git")
        .args(["status", "--porcelain", "--", "drivers", "include"])
        .current_dir(&tree)
        .output()
        .expect("git runs");
    assert!(
        dirty.status.success() && dirty.stdout.is_empty(),
        "{} has changes in drivers or include: the proof restores them with git, so it needs a clean tree",
        tree.display()
    );
    let _restore = Restore(tree.clone());
    let made = Command::new(env!("CARGO_BIN_EXE_rust-ide-compdb"))
        .arg("--objtree")
        .arg(&objtree)
        .arg("--write")
        .arg(tree.join("compile_commands.json"))
        .output()
        .expect("runs");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );

    let name = "qcom_cc_really_probe";
    let defined = tree.join("drivers/clk/qcom/common.c");
    let users: Vec<String> = std::fs::read_dir(tree.join("drivers/clk/qcom"))
        .expect("folder")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "c"))
        .filter(|p| std::fs::read_to_string(p).is_ok_and(|t| t.contains(&format!("{name}("))))
        .filter(|p| {
            objtree
                .join("drivers/clk/qcom")
                .join(p.file_stem().unwrap())
                .with_extension("o")
                .exists()
        })
        .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    assert!(
        users.len() > 20,
        "the function is used across files of the build: {users:?}"
    );

    let (mut front, broker) = session(&tree);
    assert!(
        broker.bridges().is_empty(),
        "nothing started in a session that touched no C"
    );
    // The line of the definition: where the name's `int qcom_cc_really_probe(` is.
    let source = std::fs::read_to_string(&defined).expect("common.c");
    let line = source
        .lines()
        .position(|l| l.starts_with("int qcom_cc_really_probe("))
        .expect("definition")
        + 1;
    // A call naming a file is what tells the front which kernel tree: clangd starts there, for that tree only.
    let began = Instant::now();
    let opened = ask_until(
        &mut front,
        "hover",
        json!({"filePath": defined, "line": line, "column": 5}),
        Duration::from_secs(600),
        |t| t.contains(name),
    );
    assert!(
        opened.contains(name),
        "clangd never answered for {name}: {opened}"
    );
    assert_eq!(
        broker.bridges().len(),
        1,
        "one clangd for the one kernel tree"
    );
    let refs = ask_until(
        &mut front,
        "references",
        json!({"symbolName": name}),
        Duration::from_secs(900),
        |t| users.iter().all(|u| t.contains(u.as_str())),
    );
    let found_in = began.elapsed();
    for user in &users {
        assert!(
            refs.contains(user.as_str()),
            "references miss {user}: {}",
            &refs[..refs.len().min(400)]
        );
    }
    eprintln!(
        "references on {name}: {} files, first answer complete after {found_in:?}",
        users.len()
    );

    let renamed = text(&front.ask(
        "tools/call",
        json!({"name": "rename_symbol", "arguments": {"filePath": defined, "line": line, "column": 5, "newName": "qcom_cc_really_probe_renamed"}}),
    ));
    let changed = users
        .iter()
        .filter(|u| {
            std::fs::read_to_string(tree.join("drivers/clk/qcom").join(u))
                .is_ok_and(|t| t.contains("qcom_cc_really_probe_renamed"))
        })
        .count();
    let still_old = users
        .iter()
        .filter(|u| {
            std::fs::read_to_string(tree.join("drivers/clk/qcom").join(u))
                .is_ok_and(|t| t.contains(&format!("{name}(")))
        })
        .count();
    // The build is the check: the renamed tree compiles where it was built.
    let built = Command::new("timeout")
        .args([
            "1200",
            "nice",
            "-n",
            "19",
            "make",
            "LLVM=1",
            "ARCH=arm64",
            "-j3",
            "drivers/clk/qcom/",
        ])
        .arg(format!("O={}", objtree.display()))
        .current_dir(&tree)
        .output()
        .expect("make runs");
    // Restore the worktree whatever the build said.
    let restored = Command::new("git")
        .args(["checkout", "--", "drivers", "include"])
        .current_dir(&tree)
        .status()
        .expect("git");
    assert!(restored.success());
    assert_eq!(changed, users.len(), "every user was renamed ({renamed})");
    assert_eq!(
        still_old, 0,
        "no call of the old name is left in the files of the build"
    );
    assert!(
        built.status.success(),
        "the build of the renamed tree failed:\n{}",
        String::from_utf8_lossy(&built.stderr)
    );
}

/// Puts the worktree's drivers and include back as committed when the proof ends, however it ends.
struct Restore(PathBuf);

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = Command::new("git")
            .args(["checkout", "--", "drivers", "include"])
            .current_dir(&self.0)
            .status();
    }
}
