//! One rust-analyzer for all worktrees of a repository (decision 2026-12-24-the-broker-speaks-lsp-itself): a worktree's
//! Cargo workspace joins when it is first asked about and leaves when it is gone or unused, and what one agent does to its
//! own changes no answer of another's. Two of rust-analyzer's ways make that work here and not there:
//! - it goes on with the workspaces it has when any one of them does not load (reload.rs, switch_workspaces), so one broken
//!   Cargo.toml would keep every later worktree out: a workspace joins only when cargo reads its manifest, and is taken
//!   out while cargo does not;
//! - it reads a changed file from disk some time after it is told of it, so an edit made just before a question could be
//!   missed: each file changed since the last question is given to it as text, in the same line of messages.
use crate::lsp::{Server, Status, Trouble};
use crate::proc;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

/// How long an asker waits for the server to have read the workspaces.
const READY: Duration = Duration::from_secs(150);

/// The command that starts the server, for the workspace it is first asked about.
type Start = Box<dyn Fn(&Path) -> Command + Send + Sync>;

/// The one server of a repository, started when asked and started anew after it ended.
pub struct Shared {
    start: Start,
    running: Mutex<Option<Running>>,
}

struct Running {
    server: Arc<Server>,
    child: Child,
    joined: HashMap<PathBuf, Joined>,
}

struct Joined {
    last_asked: Instant,
    /// Its sources as the server has them, by the time each was last written.
    seen: BTreeMap<PathBuf, SystemTime>,
}

impl Drop for Running {
    fn drop(&mut self) {
        proc::kill_group(self.child.id());
        let _ = self.child.wait();
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shared {
    pub fn new(start: impl Fn(&Path) -> Command + Send + Sync + 'static) -> Shared {
        Shared {
            start: Box::new(start),
            running: Mutex::new(None),
        }
    }

    /// The server, ready to be asked about the workspace at `root` as its files are now. The error says why there is
    /// no answer, and only what concerns this workspace.
    pub fn ready_for(&self, root: &Path) -> Result<Arc<Server>, Trouble> {
        let server = self.with(root)?;
        let status = server.wait_ready(READY)?;
        if status.health != "error" {
            return Ok(server);
        }
        // one of them did not load: those cargo cannot read go, and the rest is read anew
        self.take_out_broken();
        let server = self.with(root)?;
        loaded(server.wait_ready(READY)?)?;
        Ok(server)
    }

    /// The running server with `root` joined and its changed files told.
    fn with(&self, root: &Path) -> Result<Arc<Server>, Trouble> {
        let mut running = lock(&self.running);
        if running.as_ref().is_some_and(|r| r.server.is_over()) {
            *running = None;
        }
        let sources = sources(root);
        let manifests_as_known = running
            .as_ref()
            .and_then(|r| r.joined.get(root))
            .map(|joined| manifests(&joined.seen).eq(manifests(&sources)));
        if manifests_as_known != Some(true) {
            if let Err(broken) = manifest_reads(root) {
                if let Some(now) = running.as_mut() {
                    if now.joined.remove(root).is_some() {
                        change_folders(&now.server, &[], &[root])?;
                    }
                }
                return Err(broken);
            }
        }
        if running.is_none() {
            *running = Some(start(&self.start, root)?);
        }
        let now = running.as_mut().expect("started above");
        if manifests_as_known.is_none() {
            change_folders(&now.server, &[root], &[])?;
        }
        let joined = now.joined.entry(root.to_path_buf()).or_insert(Joined {
            last_asked: Instant::now(),
            // what is on disk at the join is read by the server itself
            seen: sources.clone(),
        });
        joined.last_asked = Instant::now();
        tell_changes(&now.server, &joined.seen, &sources)?;
        joined.seen = sources;
        if manifests_as_known == Some(false) {
            // it would notice by itself, but some time after this question
            let wait = Duration::from_secs(60);
            now.server
                .ask("rust-analyzer/reloadWorkspace", Value::Null, wait)?;
        }
        now.server.catch_up()?;
        Ok(now.server.clone())
    }

    fn take_out_broken(&self) {
        self.leave(|root, _| manifest_reads(root).is_err());
    }

    /// Takes out the workspaces that are gone or were not asked about for `idle`, and ends the server with its last one.
    pub fn leave_unused(&self, idle: Duration) {
        self.leave(|root, joined| !root.is_dir() || joined.last_asked.elapsed() > idle);
    }

    fn leave(&self, goes: impl Fn(&Path, &Joined) -> bool) {
        let mut running = lock(&self.running);
        let Some(now) = running.as_mut() else { return };
        let gone: Vec<PathBuf> = now
            .joined
            .iter()
            .filter(|(root, joined)| goes(root, joined))
            .map(|(root, _)| root.clone())
            .collect();
        if gone.is_empty() && !now.joined.is_empty() {
            return;
        }
        now.joined.retain(|root, _| !gone.contains(root));
        let paths: Vec<&Path> = gone.iter().map(PathBuf::as_path).collect();
        let told = change_folders(&now.server, &[], &paths).and_then(|()| now.server.catch_up());
        if now.joined.is_empty() || told.is_err() {
            *running = None;
        }
    }

    /// The workspaces the server holds now, and its pid.
    pub fn holds(&self) -> (Option<u32>, Vec<PathBuf>) {
        let running = lock(&self.running);
        let mut roots: Vec<PathBuf> = running
            .iter()
            .flat_map(|r| r.joined.keys().cloned())
            .collect();
        roots.sort();
        (running.as_ref().map(|r| r.child.id()), roots)
    }
}

fn start(command: &Start, root: &Path) -> Result<Running, Trouble> {
    use std::os::unix::process::CommandExt;
    let not_started =
        |e: std::io::Error| Trouble::NotReady(format!("the language server did not start: {e}"));
    let mut child = command(root)
        .current_dir(root)
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(not_started)?;
    let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(Trouble::NotReady("the language server has no pipes".into()));
    };
    let running = Running {
        server: Server::over(input, std::io::BufReader::new(output)),
        child,
        joined: HashMap::new(),
    };
    running.server.ask(
        "initialize",
        json!({
            "processId": std::process::id(),
            "clientInfo": {"name": "rust-ide-one", "version": env!("CARGO_PKG_VERSION")},
            "rootUri": null,
            "workspaceFolders": [],
            "capabilities": {
                "workspace": {
                    "workspaceFolders": true,
                    "configuration": true,
                    "workspaceEdit": {"documentChanges": true, "resourceOperations": ["rename"]},
                    // with it rust-analyzer leaves the watching to its client, which tells it before each question
                    "didChangeWatchedFiles": {"dynamicRegistration": true, "relativePatternSupport": true},
                },
                "textDocument": {
                    "publishDiagnostics": {"versionSupport": true},
                    // its own findings are asked for, at the text it has then; published are the compiler's
                    "diagnostic": {"dynamicRegistration": false},
                },
                "window": {"workDoneProgress": true},
                "experimental": {"serverStatusNotification": true},
            },
        }),
        Duration::from_secs(60),
    )?;
    running.server.notify("initialized", json!({}))?;
    Ok(running)
}

/// The path a file URI names, its escapes undone.
pub fn path_of(uri: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let mut bytes = Vec::new();
    let mut rest = uri.strip_prefix("file://").unwrap_or(uri).as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        let escaped = (byte == b'%')
            .then(|| after.get(..2))
            .flatten()
            .and_then(|hex| u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok());
        bytes.push(escaped.unwrap_or(byte));
        rest = &after[if escaped.is_some() { 2 } else { 0 }..];
    }
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}

/// A path as a file URI: every byte outside the unreserved set of RFC 3986 and `/` is escaped, as rust-analyzer escapes it.
pub fn uri(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~!$&'()*+,;=:@".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

fn change_folders(server: &Server, added: &[&Path], removed: &[&Path]) -> Result<(), Trouble> {
    let folders = |paths: &[&Path]| -> Vec<Value> {
        paths
            .iter()
            .map(|p| json!({"uri": uri(p), "name": p.display().to_string()}))
            .collect()
    };
    server.notify(
        "workspace/didChangeWorkspaceFolders",
        json!({"event": {"added": folders(added), "removed": folders(removed)}}),
    )
}

/// Gives the server every file that differs from what it has: its text now, so that the next question is answered from
/// it; a file that is gone is told as deleted.
fn tell_changes(
    server: &Server,
    seen: &BTreeMap<PathBuf, SystemTime>,
    now: &BTreeMap<PathBuf, SystemTime>,
) -> Result<(), Trouble> {
    let mut events = Vec::new();
    for (path, written) in now {
        if seen.get(path) == Some(written) {
            continue;
        }
        let uri = uri(path);
        let kind = if seen.contains_key(path) { 2 } else { 1 };
        events.push(json!({"uri": uri, "type": kind}));
        if path.extension().is_some_and(|e| e == "rs") {
            if let Ok(text) = std::fs::read_to_string(path) {
                server.notify("textDocument/didOpen", json!({"textDocument": {"uri": uri, "languageId": "rust", "version": 1, "text": text}}))?;
                server.notify(
                    "textDocument/didClose",
                    json!({"textDocument": {"uri": uri}}),
                )?;
            }
        }
    }
    for path in seen.keys().filter(|p| !now.contains_key(*p)) {
        events.push(json!({"uri": uri(path), "type": 3}));
    }
    if events.is_empty() {
        return Ok(());
    }
    server.notify(
        "workspace/didChangeWatchedFiles",
        json!({"changes": events}),
    )
}

/// The Rust sources and manifests of a workspace with the time each was last written; cargo's own output left out.
fn sources(root: &Path) -> BTreeMap<PathBuf, SystemTime> {
    let mut found = BTreeMap::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let (path, name) = (entry.path(), entry.file_name());
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                let output = path.join("CACHEDIR.TAG").exists();
                if !output && !name.to_string_lossy().starts_with('.') {
                    folders.push(path);
                }
            } else if name == "Cargo.toml"
                || name == "Cargo.lock"
                || path.extension().is_some_and(|e| e == "rs")
            {
                if let Ok(written) = std::fs::metadata(&path).and_then(|m| m.modified()) {
                    found.insert(path, written);
                }
            }
        }
    }
    found
}

/// The manifests among a workspace's sources, with their times.
fn manifests(
    sources: &BTreeMap<PathBuf, SystemTime>,
) -> impl Iterator<Item = (&PathBuf, &SystemTime)> {
    sources
        .iter()
        .filter(|(path, _)| path.extension().is_none_or(|e| e != "rs"))
}

/// Whether cargo reads a workspace's manifests; its words when not.
fn manifest_reads(root: &Path) -> Result<(), Trouble> {
    let out = Command::new("timeout")
        .args(["30", "cargo", "metadata", "--no-deps", "--offline"])
        .args(["--format-version", "1", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Trouble::NotReady(format!("cargo could not be run: {e}")))?;
    if out.status.success() {
        return Ok(());
    }
    Err(Trouble::NotReady(format!(
        "cargo cannot read the workspace at {}: {}",
        root.display(),
        String::from_utf8_lossy(&out.stderr).trim()
    )))
}

fn loaded(status: Status) -> Result<(), Trouble> {
    if status.health == "error" {
        return Err(Trouble::NotReady(format!(
            "the language server could not load its workspaces: {}",
            status.message.unwrap_or_default()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_escaped_as_the_server_escapes_it() {
        assert_eq!(uri(Path::new("/w/a b/é.rs")), "file:///w/a%20b/%C3%A9.rs");
        assert_eq!(uri(Path::new("/w/x-1_2.rs")), "file:///w/x-1_2.rs");
    }

    #[test]
    fn the_sources_are_the_rust_files_and_manifests_without_cargos_output() {
        let root = std::env::temp_dir().join(format!("shared-sources-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for file in [
            "Cargo.toml",
            "src/lib.rs",
            "src/target/mod.rs",
            "target/CACHEDIR.TAG",
            "target/debug/made.rs",
            ".git/x.rs",
            "notes.md",
        ] {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
            std::fs::write(path, "").expect("file");
        }
        let found = sources(&root);
        let names: Vec<_> = found
            .keys()
            .map(|p| p.strip_prefix(&root).expect("inside").display().to_string())
            .collect();
        assert_eq!(names, ["Cargo.toml", "src/lib.rs", "src/target/mod.rs"]);
    }
}
