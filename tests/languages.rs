//! Proofs of the one language table (settings/languages.json): an agent that works on a file of any kind in the table gets
//! that kind's server for that project, started when it is touched - a TOML part with a misspelled key gets the owner's
//! schema error, a Nix file nil's diagnostics, a Markdown file marksman's broken link, a shell script shellcheck's, JSON
//! and YAML their syntax errors, a Makefile its lint - and what Zed is told and what the plugin declares come from the
//! same table. (Nothing starting in a session that touches none is proved in tests/front.rs.)

mod common;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// A project the session does not start in: a repository (a .git folder marks it) holding the files of each kind.
fn project(name: &str) -> (PathBuf, PathBuf) {
    let project = common::lint_workspace(name);
    std::fs::remove_dir_all(project.join("src")).expect("only the kinds under test");
    std::fs::remove_file(project.join("Cargo.toml")).expect("not a Cargo project");
    std::fs::create_dir_all(project.join(".git")).expect("a repository");
    let session = project.with_file_name(format!("session-lang-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&session).expect("a folder with no project");
    (session, project)
}

/// Asks `diagnostics` for a file, again while the server is still starting or has nothing yet, until `expect` shows in the
/// answer or time is up; returns the last answer.
fn diagnostics(front: &mut common::Mcp, file: &Path, expect: &str) -> String {
    let began = Instant::now();
    loop {
        let answer = front.ask(
            "tools/call",
            json!({"name": "diagnostics", "arguments": {"filePath": file, "contextLines": 0, "showLineNumbers": false}}),
        );
        let text = answer["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if text.contains(expect) || began.elapsed() > Duration::from_secs(90) {
            return text;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

fn session_with(files: &[(&str, &str)], name: &str) -> (PathBuf, common::Mcp, common::BrokerEnv) {
    let (session, project) = project(name);
    for (path, text) in files {
        let file = project.join(path);
        std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
        std::fs::write(&file, text).expect("file");
    }
    let broker = common::BrokerEnv::new(&project);
    let (front, _) = common::Mcp::start(broker.front(), &session);
    (project, front, broker)
}

#[test]
fn a_toml_part_with_a_misspelled_key_gets_the_owners_schema_error() {
    // osfact's part, captured (its first lines) with the key `packages` misspelled, and its published schema captured,
    // pinned by a relative #:schema line so that the proof does not need the network
    let part = include_str!("fixtures/osfact-part.toml").replace("packages =", "packges =").replace(
        "https://raw.githubusercontent.com/linux-phone-oco/lab-tools/main/osfact/schema/part.schema.json",
        "./part.schema.json",
    );
    let (project, mut front, _broker) = session_with(
        &[
            ("parts/modem-userland.toml", part.as_str()),
            (
                "parts/part.schema.json",
                include_str!("fixtures/osfact-part.schema.json"),
            ),
        ],
        "toml",
    );
    let said = diagnostics(
        &mut front,
        &project.join("parts/modem-userland.toml"),
        "not allowed",
    );
    assert!(
        said.contains("packges") && said.contains("not allowed"),
        "{said}"
    );
}

#[test]
fn a_nix_file_gets_nils_diagnostics() {
    let (project, mut front, _broker) = session_with(
        &[(
            "shell.nix",
            "{ pkgs }:\npkgs.mkShell { buildInputs = [ undefinedthing ]; }\n",
        )],
        "nix",
    );
    let said = diagnostics(&mut front, &project.join("shell.nix"), "Undefined name");
    assert!(said.contains("Undefined name"), "{said}");
}

#[test]
fn a_markdown_file_gets_marksmans_broken_link() {
    let (project, mut front, _broker) =
        session_with(&[("doc.md", "# T\n[broken](nope.md)\n")], "markdown");
    let said = diagnostics(&mut front, &project.join("doc.md"), "non-existent");
    assert!(said.contains("non-existent document 'nope.md'"), "{said}");
}

#[test]
fn a_shell_script_gets_shellchecks_findings() {
    let (project, mut front, _broker) =
        session_with(&[("run.sh", "#!/bin/sh\necho $x | cat\n")], "shell");
    let said = diagnostics(&mut front, &project.join("run.sh"), "SC2086");
    assert!(said.contains("SC2086"), "{said}");
}

#[test]
fn a_json_and_a_yaml_file_get_their_syntax_errors() {
    let (project, mut front, _broker) = session_with(
        &[
            ("data.json", "{\"a\": }\n"),
            ("flow.yml", "a: [1, 2\nb: 3\n"),
        ],
        "jsonyaml",
    );
    let json = diagnostics(&mut front, &project.join("data.json"), "ERROR");
    assert!(json.contains("ERROR"), "{json}");
    let yaml = diagnostics(&mut front, &project.join("flow.yml"), "ERROR");
    assert!(yaml.contains("ERROR"), "{yaml}");
}

#[test]
fn a_makefile_is_linted_not_served() {
    let (project, mut front, _broker) = session_with(&[("Makefile", "all:\n\techo hi\n")], "make");
    let said = diagnostics(&mut front, &project.join("Makefile"), "checkmake");
    assert!(
        said.contains("checkmake") && said.contains("phony"),
        "{said}"
    );
    let hover = front.ask("tools/call", json!({"name": "hover", "arguments": {"filePath": project.join("Makefile"), "line": 1, "column": 1}}));
    assert_eq!(
        hover["result"]["isError"], true,
        "Make has a lint only: {hover}"
    );
    assert_eq!(
        common::family(front.child.id()),
        vec![front.child.id()],
        "no server started for a Makefile"
    );
}

#[test]
fn each_kind_touched_starts_its_own_server_and_only_that() {
    let (project, mut front, broker) = session_with(
        &[("shell.nix", "{ pkgs }: pkgs.hello\n"), ("doc.md", "# T\n")],
        "two",
    );
    diagnostics(&mut front, &project.join("shell.nix"), "ZZZ");
    diagnostics(&mut front, &project.join("doc.md"), "ZZZ");
    let servers: Vec<String> = broker
        .bridges()
        .into_iter()
        .map(|(_, server)| server)
        .collect();
    assert_eq!(
        servers,
        ["marksman", "nil"],
        "one bridge for nil and one for marksman, none for the kinds not touched"
    );
}

#[test]
fn the_plugins_lsp_json_is_rendered_from_the_table() {
    let out = Command::new(common::installed().join("bin/rust-ide-front"))
        .arg("--print-lsp-json")
        .output()
        .expect("runs");
    assert!(out.status.success());
    let rendered: Value = serde_json::from_slice(&out.stdout).expect("JSON");
    let committed: Value = serde_json::from_str(
        &std::fs::read_to_string(common::plugin().join(".lsp.json")).expect(".lsp.json"),
    )
    .expect("JSON");
    assert_eq!(committed, rendered, "plugin/.lsp.json is not what the table renders: run `rust-ide-front --print-lsp-json > plugin/.lsp.json`");
}

#[test]
fn zed_is_told_every_server_of_the_table_by_its_installed_wrapper() {
    let zed: Value = serde_json::from_str(
        &std::fs::read_to_string(common::installed().join("zed-settings.json"))
            .expect("zed-settings.json"),
    )
    .expect("JSON");
    let table: Value =
        serde_json::from_str(include_str!("../settings/languages.json")).expect("table");
    for (name, server) in table["servers"].as_object().expect("servers") {
        if server["zed"]["agents_only"] == true {
            assert!(
                zed["lsp"]
                    .get(server["zed"]["name"].as_str().expect("zed name"))
                    .is_none(),
                "{name} is for agents only: Zed has no way to attach it"
            );
            continue;
        }
        let zed_name = server["zed"]["name"].as_str().expect("zed name");
        let binary = &zed["lsp"][zed_name]["binary"];
        let path = binary["path"]
            .as_str()
            .unwrap_or_else(|| panic!("{zed_name} has no binary path in Zed's settings"));
        if name != "rust-analyzer" {
            assert!(
                path.ends_with(&format!("rust-ide-ls-{name}")),
                "{zed_name}: {path}"
            );
            assert_eq!(
                binary["arguments"],
                json!([]),
                "{zed_name}: Zed adds no arguments of its own"
            );
        }
        assert!(
            Path::new(path).exists(),
            "{zed_name}: {path} is not installed"
        );
        if let Some(extension) = server["zed"]["extension"].as_str() {
            assert_eq!(
                zed["auto_install_extensions"][extension], true,
                "{extension}"
            );
        }
    }
}

/// Zed suggests an extension for a file kind it has none for. Each kind of the table names the extension that gives it a
/// grammar (or says Zed has it), and the installed settings have Zed install every one itself: so no kind is left for
/// Zed to suggest one for (the author, 2026-12-03: it still suggested make and toml).
#[test]
fn zed_installs_the_grammar_extension_of_every_kind_so_it_suggests_none() {
    let zed: Value = serde_json::from_str(
        &std::fs::read_to_string(common::installed().join("zed-settings.json"))
            .expect("zed-settings.json"),
    )
    .expect("JSON");
    let table: Value =
        serde_json::from_str(include_str!("../settings/languages.json")).expect("table");
    let mut named = 0;
    for kind in table["kinds"].as_array().expect("kinds") {
        let id = kind["id"].as_str().expect("id");
        match kind["zed_extension"].as_str() {
            Some(extension) => {
                named += 1;
                assert_eq!(
                    zed["auto_install_extensions"][extension], true,
                    "{id}: Zed is not told to install the {extension} extension"
                );
            }
            None => assert_eq!(
                kind["zed_builtin"], true,
                "{id}: no extension and not built in"
            ),
        }
    }
    assert!(named >= 3, "toml, nix and make name an extension: {named}");
}
