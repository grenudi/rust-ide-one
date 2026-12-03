//! The lazy front: the MCP server a session loads. It answers at once and starts a bridge (with its rust-analyzer, about
//! 1.6 GB on a big workspace) only for a Rust project an agent works in - the Cargo project a tool call's file lies in,
//! worktrees included - and stops it after it has been idle; a session that never touches Rust costs a few MB. The
//! tools it offers are the bridge's own (tests/fixtures/bridge-tools.json, held equal to the bridge's answer by a test).
use crate::mcp::{Client, Failure};
use crate::proc;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// The tools list, as the bridge answers it.
pub const TOOLS: &str = include_str!("../tests/fixtures/bridge-tools.json");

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

/// The file a tool call names, when it names one.
pub fn call_file(arguments: &Value) -> Option<PathBuf> {
    arguments["filePath"].as_str().map(PathBuf::from)
}

/// Which project a call is for: its file's; a call that names no file goes to the one last worked in, else the session's
/// own folder. A file outside any Cargo project is refused, naming it, never sent to some other project's bridge.
pub fn call_root(arguments: &Value, last: Option<&Path>, cwd: &Path) -> Result<PathBuf, String> {
    match call_file(arguments) {
        Some(file) => rust_root(&file, cwd).ok_or_else(|| format!("{} is in no Cargo project: the bridge works on Rust projects", file.display())),
        None => last
            .map(Path::to_path_buf)
            .or_else(|| rust_root(cwd, cwd))
            .ok_or_else(|| "No Rust project known yet: ask with a file path inside a Cargo project (rename_symbol, hover and diagnostics take one), and the bridge for that project starts then.".to_string()),
    }
}

/// A bridge the front started, and what it knows of it.
struct Running {
    client: Client,
    started: Instant,
    last_used: Instant,
    measured: bool,
}

/// What one bridge held, a line of the memory log (the data of limit bridge-memory).
pub fn memory_line(
    root: &Path,
    peak_kb: u64,
    pss_kb: u64,
    processes: usize,
    why: &str,
    day: &str,
) -> String {
    json!({"day": day, "root": root, "why": why, "peak_resident_mib": peak_kb / 1024, "proportional_mib": pss_kb / 1024, "processes": processes}).to_string()
}

pub struct Front {
    bridge: PathBuf,
    idle: Duration,
    max_bridges: usize,
    memory_log: PathBuf,
    cwd: PathBuf,
    tools: Value,
    running: HashMap<PathBuf, Running>,
    last: Option<PathBuf>,
}

impl Front {
    pub fn new(
        bridge: PathBuf,
        idle: Duration,
        max_bridges: usize,
        memory_log: PathBuf,
        cwd: PathBuf,
    ) -> Front {
        let tools = serde_json::from_str(TOOLS)
            .expect("tests/fixtures/bridge-tools.json is JSON (a test holds it)");
        Front {
            bridge,
            idle,
            max_bridges: max_bridges.max(1),
            memory_log,
            cwd,
            tools,
            running: HashMap::new(),
            last: None,
        }
    }

    /// The bridges running now, by project.
    pub fn roots(&self) -> Vec<&Path> {
        self.running.keys().map(PathBuf::as_path).collect()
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
        let root = match call_root(arguments, self.last.as_deref(), &self.cwd) {
            Ok(root) => root,
            Err(why) => return tool_error(&why),
        };
        match self.ask(&root, name, arguments) {
            Ok(result) => {
                self.last = Some(root);
                result
            }
            Err(e) => tool_error(&format!("The bridge for {} failed: {e}", root.display())),
        }
    }

    /// Asks the project's bridge, starting one if none runs (one that died is replaced). Only a broken way drops a
    /// bridge; an error the bridge answers with leaves it, loaded, where it is.
    fn ask(&mut self, root: &Path, name: &str, arguments: &Value) -> Result<Value, Failure> {
        if self
            .running
            .get_mut(root)
            .is_some_and(|r| !r.client.running())
        {
            self.running.remove(root);
        }
        if !self.running.contains_key(root) {
            self.make_room();
            let started = self.start(root).map_err(Failure::Broken)?;
            self.running.insert(root.to_path_buf(), started);
        }
        let running = self.running.get_mut(root).expect("started above");
        running.last_used = Instant::now();
        let answer = running.client.request(
            "tools/call",
            json!({"name": name, "arguments": arguments}),
            Duration::from_secs(300),
        );
        running.last_used = Instant::now();
        if matches!(answer, Err(Failure::Broken(_))) {
            self.running.remove(root);
        }
        answer
    }

    /// At the limit, the bridge unused longest goes, so that another can start.
    fn make_room(&mut self) {
        while self.running.len() >= self.max_bridges {
            let Some(oldest) = self
                .running
                .iter()
                .min_by_key(|(_, r)| r.last_used)
                .map(|(root, _)| root.clone())
            else {
                return;
            };
            if let Some(mut r) = self.running.remove(&oldest) {
                record(
                    &self.memory_log,
                    &oldest,
                    r.client.child.id(),
                    "stopped for room",
                );
                r.client.stop();
            }
        }
    }

    fn start(&self, root: &Path) -> anyhow::Result<Running> {
        let build = std::env::var_os("AGENT_BUILD")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("TMPDIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("/tmp"))
            });
        let target = build.join(format!(
            "rust-analyzer-bridge{}",
            root.to_string_lossy().replace('/', "-")
        ));
        let mut command = Command::new(&self.bridge);
        command
            .arg("--workspace")
            .arg(root)
            .current_dir(root)
            .env("CARGO_TARGET_DIR", target);
        let client = Client::start(command, Duration::from_secs(120))?;
        Ok(Running {
            client,
            started: Instant::now(),
            last_used: Instant::now(),
            measured: false,
        })
    }

    /// What housekeeping does between messages: record a young bridge's memory once, stop the idle ones (recording
    /// what they held first).
    pub fn tick(&mut self) {
        let mut stop = Vec::new();
        for (root, r) in self.running.iter_mut() {
            if !r.measured && r.started.elapsed() > Duration::from_secs(20) {
                r.measured = true;
                record(&self.memory_log, root, r.client.child.id(), "after start");
            }
            if r.last_used.elapsed() > self.idle {
                stop.push(root.clone());
            }
        }
        for root in stop {
            if let Some(mut r) = self.running.remove(&root) {
                record(&self.memory_log, &root, r.client.child.id(), "stopped idle");
                r.client.stop();
            }
        }
    }

    /// The session ended: what each bridge held is recorded, and they go.
    pub fn finish(&mut self) {
        for (root, mut r) in self.running.drain() {
            record(
                &self.memory_log,
                &root,
                r.client.child.id(),
                "session ended",
            );
            r.client.stop();
        }
    }
}

fn tool_error(text: &str) -> Value {
    json!({"isError": true, "content": [{"type": "text", "text": text}]})
}

fn today() -> String {
    Command::new("date")
        .arg("+%F")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown-day".into())
}

/// A line of the log: written whole in one write, so lines of two fronts never merge. Three lines at most per bridge's
/// life; the log is small and nothing rotates it.
fn record(log: &Path, root: &Path, pid: u32, why: &str) {
    let (peak, pss, processes, _) = proc::family_memory(pid);
    if processes == 0 {
        return;
    }
    if let Some(parent) = log.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
    {
        use std::io::Write;
        let line = format!(
            "{}\n",
            memory_line(root, peak, pss, processes, why, &today())
        );
        let _ = file.write_all(line.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("front-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["ws/member/src", "ws/nested/src", "lone/src", "plain"] {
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

    #[test]
    fn a_call_goes_to_its_files_project_else_the_last_else_the_sessions_and_a_stranger_is_refused()
    {
        let t = tree("route");
        let with_file = json!({"filePath": t.join("lone/src/lib.rs")});
        assert_eq!(
            call_root(&with_file, Some(&t.join("ws")), &t.join("plain")),
            Ok(t.join("lone"))
        );
        let by_name = json!({"symbolName": "x"});
        assert_eq!(
            call_root(&by_name, Some(&t.join("ws")), &t.join("plain")),
            Ok(t.join("ws"))
        );
        assert_eq!(
            call_root(&by_name, None, &t.join("lone")),
            Ok(t.join("lone"))
        );
        assert!(call_root(&by_name, None, &t.join("plain")).is_err());
        let stranger = json!({"filePath": t.join("plain/notes.rs")});
        let refused = call_root(&stranger, Some(&t.join("ws")), &t.join("lone"))
            .expect_err("not sent to another project");
        assert!(refused.contains("notes.rs"), "{refused}");
    }

    fn front_in(t: &Path) -> Front {
        Front::new(
            PathBuf::from("/nonexistent"),
            Duration::from_secs(60),
            4,
            t.join("mem.jsonl"),
            t.join("plain"),
        )
    }

    #[test]
    fn the_front_answers_without_a_bridge_and_starts_none() {
        let t = tree("answers");
        let mut front = front_in(&t);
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
        let none = front.handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "references", "arguments": {"symbolName": "x"}}})).expect("answer");
        assert_eq!(
            none["result"]["isError"], true,
            "no Rust project: a clear refusal, no bridge"
        );
        assert!(front.roots().is_empty());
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

    #[test]
    fn a_memory_line_says_what_was_held_and_when() {
        let line = memory_line(
            Path::new("/w"),
            2048 * 1024,
            1024 * 1024,
            4,
            "after start",
            "2026-12-03",
        );
        let v: Value = serde_json::from_str(&line).expect("JSON");
        assert_eq!(
            (
                v["peak_resident_mib"].clone(),
                v["proportional_mib"].clone(),
                v["processes"].clone()
            ),
            (json!(2048), json!(1024), json!(4))
        );
        assert_eq!(v["day"], "2026-12-03");
    }
}
