//! The lazy front: the MCP server a session loads. It answers at once and starts a server (through the bridge, with its
//! memory - rust-analyzer about 1.6 GB on a big workspace) only for the project and file kind an agent works in: the
//! kind a tool call's file belongs to is looked up in the one language table (settings/languages.json, the table Zed's
//! settings are composed from too), its project found by that kind's rule (a Cargo workspace for Rust, the repository
//! for the others), and a bridge started for that pair and stopped after it has been idle; a session that touches
//! none costs a few MB. A kind with no server (Make) answers `diagnostics` with its lint program. The tools it offers
//! are the bridge's own (tests/fixtures/bridge-tools.json, held equal to the bridge's answer by a test).
use crate::languages::{git_root, Kind, Table};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The tools list, as the bridge answers it.
pub const TOOLS: &str = include_str!("../tests/fixtures/bridge-tools.json");

/// Marks every tool to load upfront in Claude Code, so an agent does not meet a ToolSearch step before the IDE
/// (`_meta` key `anthropic/alwaysLoad`, code.claude.com/docs/en/mcp "Mark a tool to load upfront or stay deferred").
fn load_upfront(tools: &mut Value) {
    for tool in tools["tools"]
        .as_array_mut()
        .expect("the tools list is an array")
    {
        tool["_meta"] = json!({"anthropic/alwaysLoad": true});
    }
}

/// What rust-ide-compose resolves for the front: the bridge's binary, each server's installed wrapper, each lint's program.
#[derive(Deserialize, Clone, Debug)]
pub struct Installed {
    pub mcp_language_server: PathBuf,
    pub servers: BTreeMap<String, PathBuf>,
    pub lints: BTreeMap<String, PathBuf>,
}

/// The Cargo project a path belongs to, as Cargo finds it: from the nearest directory with a Cargo.toml upward, the
/// first one that declares a `[workspace]` is the root (the nearest itself when it does); with none declared, the
/// nearest. The path is made canonical first (a relative one against `cwd`), starting from its nearest existing
/// parent, so two spellings of one place are one project. A manifest that cannot be read ends the search with None.
pub fn rust_root(path: &Path, cwd: &Path) -> Option<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    let mut dir = absolute.as_path();
    while !dir.exists() {
        dir = dir.parent()?;
    }
    let canonical = dir.canonicalize().ok()?;
    let start = if canonical.is_file() {
        canonical.parent()?.to_path_buf()
    } else {
        canonical
    };
    let mut nearest = None;
    for d in start.ancestors() {
        let text = match std::fs::read_to_string(d.join("Cargo.toml")) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        nearest.get_or_insert_with(|| d.to_path_buf());
        if text
            .parse::<toml::Table>()
            .is_ok_and(|t| t.contains_key("workspace"))
        {
            return Some(d.to_path_buf());
        }
    }
    nearest
}

/// The project of a file for its kind.
pub fn project_root(kind: &Kind, file: &Path, cwd: &Path) -> Option<PathBuf> {
    match kind.root.as_str() {
        "cargo" => rust_root(file, cwd),
        _ => git_root(file, cwd),
    }
}

/// A server running for one project: the project and the server's name in the table.
#[derive(Hash, PartialEq, Eq, Clone, Debug, Serialize, Deserialize)]
pub struct Key {
    pub root: PathBuf,
    pub server: String,
}

/// Where a call goes.
#[derive(PartialEq, Eq, Debug)]
pub enum Route {
    Bridge(Key),
    /// A kind with no server: its lint program, run on the file.
    Lint {
        root: PathBuf,
        lint: String,
        file: PathBuf,
    },
}

/// The file a tool call names, when it names one.
pub fn call_file(arguments: &Value) -> Option<PathBuf> {
    arguments["filePath"].as_str().map(PathBuf::from)
}

/// Where a call goes: its file's kind and project; a call that names no file (definition and references take a symbol
/// name) goes to the bridge last worked with (of any kind: a kernel tree's clangd, a Rust workspace's analyzer), else
/// to the session's own folder if that is a Cargo project. A file of no known kind, or outside any project of its kind,
/// is refused naming it, never sent to some other project's bridge.
pub fn route(
    table: &Table,
    arguments: &Value,
    last_bridge: Option<&Key>,
    cwd: &Path,
) -> Result<Route, String> {
    let Some(file) = call_file(arguments) else {
        return last_bridge
            .cloned()
            .map(Route::Bridge)
            .or_else(|| {
                let server = table.cargo_server()?;
                rust_root(cwd, cwd).map(|root| Route::Bridge(Key { root, server: server.into() }))
            })
            .ok_or_else(|| "No project known yet: ask with a file path (rename_symbol, hover and diagnostics take one), and the server for that file's kind and project starts then.".to_string());
    };
    let kind = table.kind_of(&file).ok_or_else(|| format!("{} is of no kind the composition has a server for (its table: settings/languages.json)", file.display()))?;
    let root = project_root(kind, &file, cwd)
        .ok_or_else(|| format!("{} is in no {} project", file.display(), kind.id))?;
    match (&kind.server, &kind.lint) {
        (Some(server), _) => Ok(Route::Bridge(Key {
            root,
            server: server.clone(),
        })),
        (None, Some(lint)) => {
            // the program runs on a file that exists inside the project, by its canonical path (which cannot begin with '-')
            let file = file
                .canonicalize()
                .map_err(|e| format!("{}: {e}", file.display()))?;
            if !file.is_file() || !file.starts_with(&root) {
                return Err(format!(
                    "{} is not a file inside {}",
                    file.display(),
                    root.display()
                ));
            }
            Ok(Route::Lint {
                lint: lint.clone(),
                file,
                root,
            })
        }
        (None, None) => Err(format!(
            "{} has neither a server nor a lint in the table",
            kind.id
        )),
    }
}

/// A session's front. It answers the session's messages itself and sends a tool call for a server to the bridge broker
/// (src/broker.rs), which owns every bridge on the machine; it starts none of its own.
pub struct Front {
    table: Table,
    installed: Installed,
    socket: PathBuf,
    cwd: PathBuf,
    tools: Value,
    last_bridge: Option<Key>,
}

impl Front {
    pub fn new(installed: Installed, socket: PathBuf, cwd: PathBuf) -> Front {
        let mut tools: Value = serde_json::from_str(TOOLS)
            .expect("tests/fixtures/bridge-tools.json is JSON (a test holds it)");
        load_upfront(&mut tools);
        Front {
            table: Table::declared(),
            installed,
            socket,
            cwd,
            tools,
            last_bridge: None,
        }
    }

    /// The answer to one JSON-RPC message of the session; None for a notification or a message that is no request.
    pub fn handle(&mut self, message: &Value) -> Option<Value> {
        let method = message["method"].as_str()?;
        let id = message.get("id")?.clone();
        let result = match method {
            "initialize" => {
                json!({"protocolVersion": "2024-11-05", "capabilities": {"tools": {}}, "serverInfo": {"name": "rust-ide-one", "version": env!("CARGO_PKG_VERSION")}})
            }
            "tools/list" => self.tools.clone(),
            "tools/call" => self.call(&message["params"]),
            "ping" => json!({}),
            other => {
                return Some(
                    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("{other} is not offered")}}),
                )
            }
        };
        Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
    }

    fn call(&mut self, params: &Value) -> Value {
        let name = params["name"].as_str().unwrap_or("");
        let arguments = &params["arguments"];
        match route(&self.table, arguments, self.last_bridge.as_ref(), &self.cwd) {
            Err(why) => tool_error(&why),
            Ok(Route::Lint { lint, file, root }) => self.lint(name, &lint, &file, &root),
            Ok(Route::Bridge(key)) => match self.forward(&key, name, arguments) {
                Ok(result) => {
                    // Only a server that answers by symbol name (the table says which) is followed by a call that
                    // names no file, and only after an answer, not a tool error.
                    let by_name = self
                        .table
                        .servers
                        .get(&key.server)
                        .is_some_and(|s| s.by_name);
                    if by_name && result["isError"] != true {
                        self.last_bridge = Some(key);
                    }
                    result
                }
                Err(e) => tool_error(&format!(
                    "The {} server for {} could not answer: {e:#}",
                    key.server,
                    key.root.display()
                )),
            },
        }
    }

    /// Asks the broker for the key's bridge (starting the broker if none runs).
    fn forward(&self, key: &Key, name: &str, arguments: &Value) -> anyhow::Result<Value> {
        let request = crate::broker::Request::Call {
            key: key.clone(),
            name: name.to_string(),
            arguments: arguments.clone(),
        };
        crate::broker::ask_ensured(
            &self.socket,
            &sibling_broker()?,
            &request,
            Duration::from_secs(450),
        )
    }

    /// A Makefile has no language server: its diagnostics are its lint program's output on the file.
    fn lint(&self, tool: &str, lint: &str, file: &Path, root: &Path) -> Value {
        if tool != "diagnostics" {
            return tool_error(&format!(
                "{} is linted, not served: only diagnostics are answered for it (no {tool})",
                file.display()
            ));
        }
        let (Some(program), Some(declared)) =
            (self.installed.lints.get(lint), self.table.lints.get(lint))
        else {
            return tool_error(&format!("the lint {lint} is not installed"));
        };
        // a bounded run, in the project, on the file by its canonical path
        match Command::new("timeout")
            .arg("30")
            .arg(program)
            .args(&declared.args)
            .arg(file)
            .current_dir(root)
            .output()
        {
            Ok(out) => {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                let text = if text.trim().is_empty() {
                    format!("No diagnostics found for {}", file.display())
                } else {
                    format!("{lint} on {}\n{text}", file.display())
                };
                json!({"content": [{"type": "text", "text": text}]})
            }
            Err(e) => tool_error(&format!("{lint} could not run: {e}")),
        }
    }
}

fn tool_error(text: &str) -> Value {
    json!({"isError": true, "content": [{"type": "text", "text": text}]})
}

/// A project's own cargo build folder inside `home`, named by what it is for and the project's whole path, so that no
/// two projects (and no bridge and Zed's server) share one.
pub fn target_dir(home: &Path, purpose: &str, root: &Path) -> PathBuf {
    home.join(format!(
        "rust-analyzer-{purpose}{}",
        root.to_string_lossy().replace('/', "-")
    ))
}

/// How long a server's cargo build folder may stay unused before the next server started for the LSP tool removes it.
pub const TARGET_LIFETIME: Duration = Duration::from_secs(14 * 24 * 3600);

/// Marks `target` used now (a `.last-used` file inside it, made if the folder is not yet) and removes every other
/// build folder in `home` whose mark - or, with none, whose own time - is older than `lifetime`: the end of a cache
/// no run owns (decision 2026-11-19-large-outputs-on-disk; backlog lsp-target-in-tmp). Only folders named
/// `rust-analyzer-*` are touched.
pub fn use_and_prune(
    home: &Path,
    target: &Path,
    lifetime: Duration,
) -> std::io::Result<Vec<PathBuf>> {
    std::fs::create_dir_all(target)?;
    std::fs::File::create(target.join(".last-used"))?;
    let mut removed = Vec::new();
    for entry in std::fs::read_dir(home)? {
        let path = entry?.path();
        let named = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("rust-analyzer-"));
        if !named || path == target {
            continue;
        }
        let used = std::fs::metadata(path.join(".last-used"))
            .or_else(|_| std::fs::metadata(&path))
            .and_then(|m| m.modified())?;
        if used.elapsed().is_ok_and(|age| age > lifetime) {
            std::fs::remove_dir_all(&path)?;
            removed.push(path);
        }
    }
    Ok(removed)
}

/// The broker program: installed beside the front (one package, two commands), so no path to it is written anywhere.
fn sibling_broker() -> anyhow::Result<PathBuf> {
    let me = std::env::current_exe()?;
    Ok(me
        .parent()
        .ok_or_else(|| anyhow::anyhow!("the front has no folder"))?
        .join("rust-ide-broker"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unused_build_folder_is_removed_and_a_used_one_kept() {
        let home = std::env::temp_dir().join(format!("front-prune-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let make = |name: &str, days_old: u64| {
            let dir = home.join(name);
            std::fs::create_dir_all(dir.join("debug")).expect("folder");
            let mark = std::fs::File::create(dir.join(".last-used")).expect("mark");
            mark.set_modified(
                std::time::SystemTime::now() - Duration::from_secs(days_old * 24 * 3600),
            )
            .expect("old");
            dir
        };
        let old = make("rust-analyzer-lsp-old", 30);
        let recent = make("rust-analyzer-lsp-recent", 2);
        let other = make("not-ours", 30);
        let target = home.join("rust-analyzer-lsp-now");
        let removed = use_and_prune(&home, &target, TARGET_LIFETIME).expect("pruned");
        assert_eq!(removed, vec![old.clone()]);
        assert!(!old.exists(), "the unused folder is gone");
        assert!(recent.exists(), "a folder used lately stays");
        assert!(
            other.exists(),
            "a folder not named rust-analyzer-* is never touched"
        );
        assert!(
            target.join(".last-used").exists(),
            "the folder in use is marked"
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    fn tree(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("front-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in [
            "ws/member/src",
            "ws/nested/src",
            "lone/src",
            "plain",
            "repo/.git",
            "repo/docs",
        ] {
            std::fs::create_dir_all(dir.join(d)).expect("tree");
        }
        std::fs::write(
            dir.join("ws/Cargo.toml"),
            "[workspace]\nmembers = [\"member\"]\n",
        )
        .expect("manifest");
        std::fs::write(
            dir.join("ws/member/Cargo.toml"),
            "[package]\nname = \"member\"\n",
        )
        .expect("manifest");
        std::fs::write(dir.join("ws/member/src/lib.rs"), "").expect("source");
        std::fs::write(
            dir.join("ws/nested/Cargo.toml"),
            "[package]\nname = \"nested\"\n[workspace]\n",
        )
        .expect("manifest");
        std::fs::write(dir.join("repo/Makefile"), "all:\n").expect("a makefile");
        std::fs::write(dir.join("lone/Cargo.toml"), "[package]\nname = \"lone\"\n")
            .expect("manifest");
        std::fs::write(dir.join("lone/src/lib.rs"), "").expect("source");
        dir.canonicalize().expect("canonical")
    }

    #[test]
    fn a_workspace_member_belongs_to_the_workspace_root() {
        let t = tree("ws");
        assert_eq!(
            rust_root(&t.join("ws/member/src/lib.rs"), &t),
            Some(t.join("ws"))
        );
        assert_eq!(rust_root(&t.join("ws/member"), &t), Some(t.join("ws")));
    }

    #[test]
    fn a_nested_workspace_is_its_own_root_as_cargo_has_it() {
        let t = tree("nested");
        assert_eq!(
            rust_root(&t.join("ws/nested/src"), &t),
            Some(t.join("ws/nested"))
        );
    }

    #[test]
    fn a_lone_crate_is_its_own_root_and_a_new_file_starts_from_its_folder() {
        let t = tree("lone");
        assert_eq!(
            rust_root(&t.join("lone/src/lib.rs"), &t),
            Some(t.join("lone"))
        );
        assert_eq!(
            rust_root(&t.join("lone/src/not_yet.rs"), &t),
            Some(t.join("lone"))
        );
    }

    #[test]
    fn two_spellings_of_one_place_are_one_project() {
        let t = tree("spelling");
        std::os::unix::fs::symlink(t.join("lone"), t.join("plain/link")).expect("symlink");
        assert_eq!(
            rust_root(&t.join("plain/link/src/lib.rs"), &t),
            Some(t.join("lone"))
        );
        assert_eq!(
            rust_root(Path::new("lone/src/../src/lib.rs"), &t),
            Some(t.join("lone"))
        );
        assert_eq!(
            rust_root(Path::new("src/lib.rs"), &t.join("lone")),
            Some(t.join("lone")),
            "a relative path is the session's"
        );
    }

    #[test]
    fn a_manifest_that_cannot_be_read_ends_the_search() {
        let t = tree("unreadable");
        std::fs::create_dir_all(t.join("plain/Cargo.toml"))
            .expect("a directory where a manifest should be");
        assert_eq!(rust_root(&t.join("plain"), &t), None);
    }

    #[test]
    fn a_folder_with_no_cargo_project_has_no_root() {
        let t = tree("plain");
        assert_eq!(rust_root(&t.join("plain"), &t), None);
    }

    fn key(root: &Path, server: &str) -> Key {
        Key {
            root: root.to_path_buf(),
            server: server.to_string(),
        }
    }

    #[test]
    fn a_call_goes_to_its_files_kind_and_project() {
        let t = tree("route");
        let table = Table::declared();
        let rust = json!({"filePath": t.join("lone/src/lib.rs")});
        assert_eq!(
            route(&table, &rust, None, &t.join("plain")),
            Ok(Route::Bridge(key(&t.join("lone"), "rust-analyzer")))
        );
        let toml = json!({"filePath": t.join("repo/docs/part.toml")});
        assert_eq!(
            route(&table, &toml, None, &t.join("plain")),
            Ok(Route::Bridge(key(&t.join("repo"), "tombi"))),
            "a TOML file is served from its repository, not a Cargo project"
        );
        let nix = json!({"filePath": t.join("repo/flake.nix")});
        assert_eq!(
            route(&table, &nix, None, &t),
            Ok(Route::Bridge(key(&t.join("repo"), "nil")))
        );
        let make = json!({"filePath": t.join("repo/Makefile")});
        assert_eq!(
            route(&table, &make, None, &t),
            Ok(Route::Lint {
                lint: "checkmake".into(),
                file: t.join("repo/Makefile"),
                root: t.join("repo")
            })
        );
    }

    #[test]
    fn a_lint_runs_only_on_an_existing_file_inside_the_project_by_a_path_that_is_no_option() {
        let t = tree("lint");
        let table = Table::declared();
        std::fs::write(t.join("plain/Makefile"), "all:\n")
            .expect("a makefile outside the repository");
        let outside = json!({"filePath": t.join("plain/Makefile")});
        assert!(
            route(&table, &outside, None, &t).is_ok(),
            "a Makefile of its own folder is its own project"
        );
        let missing = json!({"filePath": t.join("repo/docs/Makefile")});
        assert!(route(&table, &missing, None, &t).is_err(), "no such file");
        let option_like = json!({"filePath": "--config=x.mk"});
        let refused = route(&table, &option_like, None, &t.join("repo")).expect_err("not a file");
        assert!(refused.contains("--config=x.mk"), "{refused}");
    }

    #[test]
    fn a_call_by_name_goes_to_the_last_bridge_else_the_sessions_cargo_project() {
        let t = tree("byname");
        let table = Table::declared();
        let by_name = json!({"symbolName": "x"});
        let last = key(&t.join("repo"), "nil");
        assert_eq!(
            route(&table, &by_name, Some(&last), &t.join("plain")),
            Ok(Route::Bridge(last))
        );
        assert_eq!(
            route(&table, &by_name, None, &t.join("lone")),
            Ok(Route::Bridge(key(&t.join("lone"), "rust-analyzer")))
        );
        assert!(route(&table, &by_name, None, &t.join("plain")).is_err());
    }

    #[test]
    fn a_file_of_no_kind_or_outside_its_project_is_refused_naming_it() {
        let t = tree("refuse");
        let table = Table::declared();
        let picture = json!({"filePath": t.join("repo/photo.png")});
        assert!(route(&table, &picture, None, &t)
            .expect_err("no kind")
            .contains("photo.png"));
        let stranger = json!({"filePath": t.join("plain/notes.rs")});
        assert!(route(
            &table,
            &stranger,
            Some(&key(&t.join("ws"), "rust-analyzer")),
            &t.join("lone")
        )
        .expect_err("no project")
        .contains("notes.rs"));
    }

    fn installed() -> Installed {
        Installed {
            mcp_language_server: PathBuf::from("/nonexistent"),
            servers: BTreeMap::new(),
            lints: BTreeMap::new(),
        }
    }

    #[test]
    fn the_front_answers_without_a_bridge_and_starts_none() {
        let t = tree("answers");
        let socket = t.join("broker.sock");
        let mut front = Front::new(installed(), socket.clone(), t.join("plain"));
        let init = front
            .handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}))
            .expect("answer");
        assert_eq!(init["result"]["serverInfo"]["name"], "rust-ide-one");
        let list = front
            .handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}))
            .expect("answer");
        let names: Vec<&str> = list["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert_eq!(
            names,
            [
                "definition",
                "diagnostics",
                "edit_file",
                "hover",
                "references",
                "rename_symbol"
            ]
        );
        for tool in list["result"]["tools"].as_array().expect("tools") {
            assert_eq!(
                tool["_meta"]["anthropic/alwaysLoad"], true,
                "{} loads upfront, with no ToolSearch step",
                tool["name"]
            );
        }
        let none = front.handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "references", "arguments": {"symbolName": "x"}}})).expect("answer");
        assert_eq!(
            none["result"]["isError"], true,
            "no project: a clear refusal, no bridge"
        );
        assert!(
            !socket.exists(),
            "no call for a server, so no broker was started"
        );
        assert!(front
            .handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .is_none());
        assert!(
            front
                .handle(&json!({"jsonrpc": "2.0", "id": 9, "result": {}}))
                .is_none(),
            "a response is no request"
        );
    }
}
