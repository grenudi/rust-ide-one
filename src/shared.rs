//! One rust-analyzer for all worktrees of a repository (decision 2026-12-24-the-broker-speaks-lsp-itself): a worktree's
//! Cargo workspace joins when it is first asked about and leaves when it is gone or unused, and what one agent does to its
//! own changes no answer of another's.
//!
//! The one rule everything here follows (decision 2026-12-25-questions-hold-the-server-still): which workspaces the server
//! holds changes only while nobody asks, in `settle` and `leave_unused`, and nobody asks before it is settled again. So a
//! question meets no workspace that is joining, leaving or half read, its own or another's. The states and who may change
//! them are one page, src/shared-states.md.
//!
//! Three of rust-analyzer's ways make that work here and not there:
//! - it goes on with the workspaces it has when any one of them does not load (reload.rs, switch_workspaces), so one broken
//!   Cargo.toml would keep every later worktree out: a workspace joins only when cargo reads its manifest, and is taken
//!   out while cargo does not;
//! - it reads a changed file from disk some time after it is told of it, so an edit made just before a question could be
//!   missed: each file changed since the last question is given to it as text, in the same line of messages;
//! - it sorts files into its workspaces' and the libraries' only when a file comes or goes (global_state.rs,
//!   process_changes), so a workspace that left and came back would stay unsearched: a file is made to come and go.
use crate::lsp::{Server, Status, Trouble};
use crate::proc;
use parking_lot::{MappedRwLockReadGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

/// How long an asker waits for its turn and for the server to have read the workspaces.
const READY: Duration = Duration::from_secs(150);

/// How long a workspace that could not be loaded is left alone while its files stay as they are: the cause may be outside
/// them, such as a crate that could not be downloaded.
const GIVEN_UP: Duration = Duration::from_secs(300);

/// A file no worktree has, told to the server as come and gone.
const COMES_AND_GOES: &str = ".rust-ide-one-comes-and-goes.rs";

/// The folder the server begins in, which is not there. It loads the workspace of that folder, or of one above or just below
/// it, by itself and never lets go of it; so it holds what it is told of and nothing else.
const NOWHERE: &str = "/rust-ide-one-begins-nowhere/and-is-told-its-workspaces";

/// The command that starts the server.
type Start = Box<dyn Fn() -> Command + Send + Sync>;

/// Sources by the time each was last written.
type Times = BTreeMap<PathBuf, SystemTime>;

/// The one server of a repository, started when asked and started anew after it ended.
pub struct Shared {
    start: Start,
    /// Read by who asks, for as long as it asks; written by who changes what the server holds.
    running: RwLock<Option<Running>>,
    /// Those waiting to join, with their files: whoever has its turn next brings them all, so that they wait once.
    waiting: Mutex<BTreeMap<PathBuf, Files>>,
    /// What it holds, for who only looks: a server that starts or a worktree that joins holds up no status.
    held: Mutex<Held>,
    ended: AtomicBool,
    /// The home of the build folders its cargo builds in (src/cargo_main.rs).
    builds: Option<PathBuf>,
    /// Workspaces the server could not load though cargo finds no fault, as their files were: not tried again until they
    /// change or `GIVEN_UP` is over, since each try starts the server anew for everybody.
    given_up: Mutex<HashMap<PathBuf, (Instant, Times, Trouble)>>,
    /// For how many milliseconds a workspace must not have been asked about before it makes room.
    rest: AtomicU64,
}

#[derive(Default, Clone)]
struct Held {
    pid: Option<u32>,
    roots: Vec<PathBuf>,
}

struct Running {
    server: Arc<Server>,
    child: Child,
    /// Whether it has read all of `joined` and sorted their files since that last changed.
    settled: bool,
    joined: HashMap<PathBuf, Joined>,
    /// The files of the workspaces that left, as the server had them: it keeps their text, and does not read a file it has
    /// again when the workspace comes back.
    left: HashMap<PathBuf, Files>,
}

struct Joined {
    /// Its sources as the server has them, by the time each was last written.
    seen: Mutex<Times>,
    beside: Crates,
    asked: Mutex<Instant>,
}

/// The crates a workspace builds from folders outside its own.
#[derive(Clone)]
pub struct Crates {
    /// As cargo names them; a symbolic link keeps its name.
    pub folders: Vec<PathBuf>,
    /// Whether these are all: cargo could resolve the workspace.
    pub whole: bool,
}

/// What a workspace is made of on disk.
struct Files {
    sources: Times,
    beside: Crates,
}

impl Files {
    /// The error is cargo's, when it cannot read the workspace.
    fn of(root: &Path) -> Result<Files, Trouble> {
        let beside = crates_beside(root)?;
        let sources = watched(root, &beside.folders);
        Ok(Files { sources, beside })
    }
}

/// The settled server while somebody asks it about a workspace: until this is dropped no workspace joins or leaves.
pub struct Ready<'a>(MappedRwLockReadGuard<'a, Running>);

impl Ready<'_> {
    pub fn server(&self) -> Arc<Server> {
        self.0.server.clone()
    }

    /// The workspaces whose files it knows, each with its crates outside its folder: those it holds, and those
    /// that left, of which it may still tell.
    pub fn known(&self) -> impl Iterator<Item = (&PathBuf, &Crates)> {
        let joined = self.0.joined.iter().map(|(r, j)| (r, &j.beside));
        let left = self.0.left.iter().map(|(r, f)| (r, &f.beside));
        joined.chain(left)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        proc::kill_family(self.child.id());
        let _ = self.child.wait();
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shared {
    pub fn new(start: impl Fn() -> Command + Send + Sync + 'static) -> Shared {
        Shared {
            start: Box::new(start),
            running: RwLock::new(None),
            waiting: Mutex::default(),
            held: Mutex::default(),
            ended: AtomicBool::new(false),
            builds: None,
            given_up: Mutex::default(),
            rest: AtomicU64::new(300_000),
        }
    }

    /// Says where its cargo builds, each workspace in a folder of its own.
    pub fn building_in(mut self, home: PathBuf) -> Shared {
        self.builds = Some(home);
        self
    }

    /// The build folder of a workspace, when it is known where this server's cargo builds.
    pub fn build_folder(&self, root: &Path) -> Option<PathBuf> {
        crate::builds::folder_for(self.builds.as_ref()?, root).ok()
    }

    /// Sets how long a workspace must not have been asked about before it makes room for another (five minutes).
    pub fn make_room_after(&self, rest: Duration) {
        let rest = u64::try_from(rest.as_millis()).unwrap_or(u64::MAX);
        self.rest.store(rest, Ordering::SeqCst);
    }

    /// The server, settled and with the workspace at `root` as its files are now, for as long as the answer is held. The
    /// error says why there is no answer, and only what concerns this workspace.
    pub fn ready_for(&self, root: &Path) -> Result<Ready<'_>, Trouble> {
        let until = Instant::now() + READY;
        let ready = self.ready_once(root, until);
        if ready.is_err() && self.died(until) {
            // before the question was asked: another server answers it as well
            return self.ready_once(root, until);
        }
        ready
    }

    fn died(&self, until: Instant) -> bool {
        let running = self.running.try_read_until(until);
        let over = |running: &Running| running.server.is_over();
        running.is_some_and(|running| running.as_ref().is_some_and(over))
    }

    fn ready_once(&self, root: &Path, until: Instant) -> Result<Ready<'_>, Trouble> {
        if let Some((since, files, why)) = lock(&self.given_up).get(root) {
            if since.elapsed() < GIVEN_UP && *files == watched(root, &[]) {
                return Err(why.clone());
            }
        }
        lock(&self.given_up).remove(root);
        if let Some(ready) = self.as_it_is(root, until)? {
            return Ok(ready);
        }
        match Files::of(root) {
            Ok(files) => lock(&self.waiting).insert(root.to_path_buf(), files),
            Err(broken) => {
                if self.holds().1.iter().any(|held| held == root) {
                    self.leave(|_, held| held == root, until, |_| {});
                }
                return Err(broken);
            }
        };
        let Some(mut running) = self.running.try_write_until(until) else {
            lock(&self.waiting).remove(root);
            return Err(no_turn());
        };
        let settled = self.settle(&mut running, root, until);
        self.note(&running);
        settled?;
        // from the change to the question without a moment in which another could change it
        held(RwLockWriteGuard::downgrade(running), root).ok_or_else(no_turn)
    }

    /// The server when nothing it holds must change for `root`, whose changed files are told.
    fn as_it_is(&self, root: &Path, until: Instant) -> Result<Option<Ready<'_>>, Trouble> {
        let running = self.running.try_read_until(until).ok_or_else(no_turn)?;
        let Some(ready) = held(running, root) else {
            return Ok(None);
        };
        let now = &ready.0;
        let joined = &now.joined[root];
        if !now.settled || now.server.is_over() {
            return Ok(None);
        }
        let mut seen = lock(&joined.seen);
        let sources = watched(root, &joined.beside.folders);
        if !manifests(&seen).eq(manifests(&sources)) {
            return Ok(None);
        }
        tell_changes(&now.server, &seen, &sources)?;
        *seen = sources;
        drop(seen);
        *lock(&joined.asked) = Instant::now();
        now.server.catch_up()?;
        // what was told may have it read its workspaces anew, and find another's broken
        let left = until.saturating_duration_since(Instant::now());
        let whole = now.server.wait_ready(left)?.health != "error";
        Ok(whole.then_some(ready))
    }

    /// Brings everybody who waits into the server and has it read them all. When it cannot, whoever is to blame goes.
    fn settle(
        &self,
        running: &mut Option<Running>,
        root: &Path,
        until: Instant,
    ) -> Result<(), Trouble> {
        // what a dead server held is held no more
        if running.as_ref().is_some_and(|r| r.server.is_over()) {
            *running = None;
        }
        let mut waiting = std::mem::take(&mut *lock(&self.waiting));
        waiting.retain(|root, _| root.is_dir());
        let joined = |now: &Running| now.joined.contains_key(root);
        if !waiting.contains_key(root) && !running.as_ref().is_some_and(joined) {
            // another brought it in and it has left again since
            waiting.insert(root.to_path_buf(), Files::of(root)?);
        }
        let now = self.bring(running, waiting)?;
        if now.read(root, until)? {
            return Ok(());
        }
        // one of them did not load: those cargo cannot read go
        let broken: Vec<PathBuf> = now
            .joined
            .keys()
            .filter(|root| manifest_reads(root).is_err())
            .cloned()
            .collect();
        now.change(&[], &broken)?;
        if now.joined.contains_key(root) && now.read(root, until)? {
            return Ok(());
        }
        // what it holds against its workspaces is no fault cargo finds now: a server that begins anew does not hold it, and
        // the others join again when they are asked about
        let alone = BTreeMap::from([(root.to_path_buf(), Files::of(root)?)]);
        *running = None;
        let now = self.bring(running, alone)?;
        if now.read(root, until)? {
            return Ok(());
        }
        // it is this workspace: it is not tried again as it is
        let why = not_loaded(now.server.status());
        let files = watched(root, &[]);
        lock(&self.given_up).insert(root.to_path_buf(), (Instant::now(), files, why.clone()));
        *running = None;
        Err(why)
    }

    /// Tells the server, started when there is none, of the workspaces `waiting` as their files are; those that are gone and
    /// those unasked longest make room. A server told half of it is ended: nobody would know what it holds.
    fn bring<'r>(
        &self,
        running: &'r mut Option<Running>,
        waiting: BTreeMap<PathBuf, Files>,
    ) -> Result<&'r mut Running, Trouble> {
        self.not_ended()?;
        if running.is_none() {
            let started = start(&self.start, |pid| {
                lock(&self.held).pid = Some(pid);
            })?;
            *running = Some(started);
        }
        // ended while it started, too
        let told = self
            .not_ended()
            .and_then(|()| self.tell(running.as_mut().expect("started above"), waiting));
        if let Err(why) = told {
            running.take_if(|now| !now.server.is_over());
            return Err(why);
        }
        Ok(running.as_mut().expect("told"))
    }

    fn not_ended(&self) -> Result<(), Trouble> {
        if self.ended.load(Ordering::SeqCst) {
            return Err(Trouble::NotReady("the language server was ended".into()));
        }
        Ok(())
    }

    fn tell(&self, now: &mut Running, waiting: BTreeMap<PathBuf, Files>) -> Result<(), Trouble> {
        let new: Vec<PathBuf> = waiting
            .keys()
            .filter(|root| !now.joined.contains_key(*root))
            .cloned()
            .collect();
        let rest = Duration::from_millis(self.rest.load(Ordering::SeqCst));
        let gone = now.making_room(&waiting, new.len(), rest);
        now.change(&new, &gone)?;
        for (root, files) in waiting {
            now.has(root, files)?;
        }
        Ok(())
    }

    /// Takes out the workspaces that are gone or were not asked about for `idle`, and ends the server with its last one,
    /// telling `ending` its pid while it still runs. While somebody asks it waits for the next time.
    pub fn leave_unused(&self, idle: Duration, ending: impl Fn(u32)) {
        let soon = Instant::now() + Duration::from_secs(1);
        let unused = |now: &Running, root: &Path| !root.is_dir() || now.unasked(root) > idle;
        self.leave(unused, soon, ending);
    }

    fn leave(&self, goes: impl Fn(&Running, &Path) -> bool, until: Instant, ending: impl Fn(u32)) {
        let Some(mut running) = self.running.try_write_until(until) else {
            return;
        };
        let Some(now) = running.as_mut() else { return };
        let gone: Vec<PathBuf> = now
            .joined
            .keys()
            .filter(|root| goes(now, root))
            .cloned()
            .collect();
        let told = now.change(&[], &gone);
        if now.joined.is_empty() || told.is_err() {
            ending(now.child.id());
            *running = None;
        }
        self.note(&running);
    }

    /// The workspaces the server holds now, and its pid.
    pub fn holds(&self) -> (Option<u32>, Vec<PathBuf>) {
        let held = lock(&self.held).clone();
        (held.pid, held.roots)
    }

    fn note(&self, running: &Option<Running>) {
        let mut roots: Vec<PathBuf> = running
            .iter()
            .flat_map(|r| r.joined.keys().cloned())
            .collect();
        roots.sort();
        let pid = running.as_ref().map(|r| r.child.id());
        *lock(&self.held) = Held { pid, roots };
    }

    /// Ends the server for good: whoever waits on it is told, and no later call starts another here. Its process is ended
    /// by its pid, so this waits behind no worktree that is joining.
    pub fn end(&self) {
        self.ended.store(true, Ordering::SeqCst);
        if let Some(pid) = lock(&self.held).pid.take() {
            proc::kill_family(pid);
        }
    }
}

fn no_turn() -> Trouble {
    Trouble::NotReady(format!(
        "other worktrees kept the language server busy for {READY:?}"
    ))
}

/// The server to be asked about `root`: only one that holds it.
fn held<'a>(running: RwLockReadGuard<'a, Option<Running>>, root: &Path) -> Option<Ready<'a>> {
    let holds = |running: &&Running| running.joined.contains_key(root);
    RwLockReadGuard::try_map(running, |running| running.as_ref().filter(holds))
        .ok()
        .map(Ready)
}

impl Running {
    /// Has workspaces join and leave; from then until it has read them the server is not settled.
    fn change(&mut self, new: &[PathBuf], gone: &[PathBuf]) -> Result<(), Trouble> {
        if new.is_empty() && gone.is_empty() {
            return Ok(());
        }
        self.settled = false;
        for root in gone {
            if let Some(joined) = self.joined.remove(root) {
                let seen = joined.seen.into_inner();
                let files = Files {
                    sources: seen.unwrap_or_else(|e| e.into_inner()),
                    beside: joined.beside,
                };
                self.left.insert(root.clone(), files);
            }
        }
        change_folders(&self.server, new, gone)?;
        self.server.catch_up()
    }

    /// Gives a workspace's files as they are now, of one that joins too.
    fn has(&mut self, root: PathBuf, files: Files) -> Result<(), Trouble> {
        let Files { sources, beside } = files;
        let known = self.joined.remove(&root).map(|joined| {
            let seen = joined.seen.into_inner();
            seen.unwrap_or_else(|e| e.into_inner())
        });
        let other_manifests = known
            .as_ref()
            .is_some_and(|seen| !manifests(seen).eq(manifests(&sources)));
        // a workspace new to the server is read from disk by the server itself
        let seen = known.or_else(|| self.left.remove(&root).map(|files| files.sources));
        let joined = Joined {
            seen: Mutex::new(sources.clone()),
            beside,
            asked: Mutex::new(Instant::now()),
        };
        self.joined.insert(root, joined);
        if let Some(seen) = seen {
            tell_changes(&self.server, &seen, &sources)?;
        }
        if other_manifests {
            // it would notice by itself, but some time after this question
            self.settled = false;
            let wait = Duration::from_secs(60);
            self.server
                .ask("rust-analyzer/reloadWorkspace", Value::Null, wait)?;
        }
        self.server.catch_up()
    }

    /// Waits until the server has read its workspaces and sorted their files; false when one of them did not load. It sorts
    /// them into those of its workspaces, which it searches, and those of libraries only when a file comes or goes, and the
    /// files of a workspace that was here before are not new to it.
    fn read(&mut self, root: &Path, until: Instant) -> Result<bool, Trouble> {
        let left = || until.saturating_duration_since(Instant::now());
        if self.server.wait_ready(left())?.health == "error" {
            return Ok(false);
        }
        if self.settled {
            return Ok(true);
        }
        let uri = uri(&root.join(COMES_AND_GOES));
        self.server.notify(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": uri, "languageId": "rust", "version": 1, "text": ""}}),
        )?;
        // it must have come before it goes, or neither is noticed
        self.server.catch_up()?;
        self.server.notify(
            "textDocument/didClose",
            json!({"textDocument": {"uri": uri}}),
        )?;
        self.server.catch_up()?;
        self.settled = self.server.wait_ready(left())?.health != "error";
        Ok(self.settled)
    }

    /// For how long nobody asked about a workspace.
    fn unasked(&self, root: &Path) -> Duration {
        self.joined
            .get(root)
            .map_or(Duration::MAX, |joined| lock(&joined.asked).elapsed())
    }

    /// The workspaces whose folder is gone, and those unasked longest, as many as must leave until `more` have room. Those
    /// asked about within `rest` stay, even when that is too many.
    fn making_room(
        &self,
        waiting: &BTreeMap<PathBuf, Files>,
        more: usize,
        rest: Duration,
    ) -> Vec<PathBuf> {
        let (mut gone, stay): (Vec<PathBuf>, Vec<PathBuf>) =
            self.joined.keys().cloned().partition(|r| !r.is_dir());
        let too_many = (stay.len() + more).saturating_sub(MOST_JOINED);
        let mut resting: Vec<(Duration, PathBuf)> = stay
            .into_iter()
            .filter(|root| !waiting.contains_key(root))
            .map(|root| (self.unasked(&root), root))
            .filter(|(unasked, _)| more > 0 && *unasked >= rest)
            .collect();
        resting.sort();
        gone.extend(resting.into_iter().rev().take(too_many).map(|(_, r)| r));
        gone
    }
}

fn start(command: &Start, started: impl FnOnce(u32)) -> Result<Running, Trouble> {
    use std::os::unix::process::CommandExt;
    let not_started =
        |e: std::io::Error| Trouble::NotReady(format!("the language server did not start: {e}"));
    let mut child = command()
        .current_dir("/")
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(not_started)?;
    started(child.id());
    let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(Trouble::NotReady("the language server has no pipes".into()));
    };
    let running = Running {
        server: Server::over(input, std::io::BufReader::new(output)),
        child,
        settled: false,
        joined: HashMap::new(),
        left: HashMap::new(),
    };
    running.server.ask(
        "initialize",
        json!({
            "processId": std::process::id(),
            "clientInfo": {"name": "rust-ide-one", "version": env!("CARGO_PKG_VERSION")},
            "rootUri": uri(Path::new(NOWHERE)),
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

fn change_folders(server: &Server, added: &[PathBuf], removed: &[PathBuf]) -> Result<(), Trouble> {
    let folders = |paths: &[PathBuf]| -> Vec<Value> {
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
fn tell_changes(server: &Server, seen: &Times, now: &Times) -> Result<(), Trouble> {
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
                // a build script or a macro that changed is built anew when it is saved
                server.notify(
                    "textDocument/didSave",
                    json!({"textDocument": {"uri": uri}}),
                )?;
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

/// The files beside the sources that change what a workspace is.
const SETTINGS: [&str; 5] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain",
    "rust-toolchain.toml",
    "rust-analyzer.toml",
];

fn is_cargo_config(path: &Path) -> bool {
    path.ends_with(".cargo/config.toml") || path.ends_with(".cargo/config")
}

fn is_rust(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "rs")
}

/// The Rust sources and manifests of a workspace with the time each was last written; cargo's own output left out.
fn sources(root: &Path) -> Times {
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
                let hidden = name.to_string_lossy().starts_with('.') && name != ".cargo";
                if !output && !hidden {
                    folders.push(path);
                }
            } else if SETTINGS.iter().any(|s| name == *s)
                || is_cargo_config(&path)
                || is_rust(&path)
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
fn manifests(sources: &Times) -> impl Iterator<Item = (&PathBuf, &SystemTime)> {
    sources
        .iter()
        .filter(|(path, _)| path.extension().is_none_or(|e| e != "rs"))
}

/// Most workspaces one server holds: rust-analyzer reads all of them anew at each change, and a fourth of lab-tools took
/// 36 s to join where the second took 17 (measured 2026-12-24).
pub const MOST_JOINED: usize = 4;

/// The files a workspace is made of, its own and those of the crates beside it.
fn watched(root: &Path, beside: &[PathBuf]) -> Times {
    let mut files = sources(root);
    for folder in beside {
        files.extend(sources(folder));
    }
    files
}

/// The crates a workspace builds from folders outside its own: an agent changes them too. What the manifests say, theirs in
/// turn, holds those of every platform and feature; what cargo resolves, those it comes to some other way. The error is
/// cargo's, when it cannot read the workspace.
fn crates_beside(root: &Path) -> Result<Crates, Trouble> {
    let read = manifest_reads(root)?;
    let packages = |read: &Value| read["packages"].as_array().cloned().unwrap_or_default();
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    let mut to_follow = packages(&read);
    let mut to_read = patched(root);
    loop {
        while let Some(package) = to_follow.pop() {
            seen.extend(folder_of(&package));
            let needed = package["dependencies"].as_array().into_iter().flatten();
            to_read.extend(needed.filter_map(|d| d["path"].as_str().map(PathBuf::from)));
        }
        let Some(folder) = to_read.pop() else { break };
        if seen.insert(folder.clone()) {
            // one that cannot be read is the server's to tell of, not a reason to keep the workspace out
            let read = manifest_reads(&folder).unwrap_or_default();
            let itself = |package: &Value| folder_of(package).is_some_and(|f| f == folder);
            to_follow.extend(packages(&read).into_iter().filter(itself));
        }
    }
    let resolved = resolved(root);
    let whole = resolved.is_some();
    seen.extend(resolved.unwrap_or_default());
    let folders = seen.into_iter().filter(|f| !is_inside(f, root)).collect();
    Ok(Crates { folders, whole })
}

fn folder_of(package: &Value) -> Option<PathBuf> {
    let manifest = Path::new(package["manifest_path"].as_str()?);
    manifest.parent().map(Path::to_path_buf)
}

/// The folders a workspace's manifest puts in the place of crates from elsewhere (`[patch]`), named as cargo names them.
fn patched(root: &Path) -> Vec<PathBuf> {
    let manifest = toml_at(&root.join("Cargo.toml"));
    let sources = manifest.get("patch").and_then(toml::Value::as_table);
    sources
        .into_iter()
        .flat_map(|sources| sources.values().filter_map(toml::Value::as_table))
        .flat_map(|crates| crates.values().filter_map(|c| c.get("path")?.as_str()))
        .map(|path| plain(&root.join(path)))
        .collect()
}

fn toml_at(file: &Path) -> toml::Table {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.parse().unwrap_or_default()
}

/// A path without `.` and `..`, by its words alone: a symbolic link keeps its name.
fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            _ => plain.push(part),
        }
    }
    plain
}

/// By where they are on disk; a folder that is not there is inside of nothing.
fn is_inside(path: &Path, root: &Path) -> bool {
    let real = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    real(path).starts_with(real(root))
}

/// The folders of all crates a workspace builds with that no registry holds, named as cargo names them, which is how the server
/// does. None when cargo cannot resolve the workspace. What it resolves goes into a lock file elsewhere.
fn resolved(root: &Path) -> Option<Vec<PathBuf>> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nth = NEXT.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("rust-ide-one-{}-{nth}", std::process::id()));
    std::fs::create_dir(&folder).ok()?;
    let lock = folder.join("Cargo.lock");
    // a workspace without one is resolved from nothing
    let _ = std::fs::copy(root.join("Cargo.lock"), &lock);
    let elsewhere = format!("resolver.lockfile-path={:?}", lock.display().to_string());
    // without a platform, a crate only another system needs, never downloaded here, ends it
    let mut how = vec!["--config", elsewhere.as_str()];
    let platforms = platforms(root);
    how.extend(
        platforms
            .iter()
            .flat_map(|p| ["--filter-platform", p.as_str()]),
    );
    let metadata = metadata(root, &how);
    let _ = std::fs::remove_dir_all(&folder);
    let metadata = metadata.ok()?;
    let packages = metadata["packages"].as_array()?.iter();
    let local = packages.filter(|package| package["source"].is_null());
    Some(local.filter_map(folder_of).collect())
}

/// The platforms a workspace is built for: this machine's, and those its cargo settings name.
fn platforms(root: &Path) -> Vec<String> {
    let settings = toml_at(&root.join(".cargo/config.toml"));
    let named = settings.get("build").and_then(|build| build.get("target"));
    let list = named.and_then(toml::Value::as_array).into_iter().flatten();
    let named = named
        .into_iter()
        .chain(list)
        .filter_map(toml::Value::as_str);
    let host = crate::builds::host(root);
    host.into_iter().chain(named.map(str::to_string)).collect()
}

/// Whether cargo reads a workspace's manifests; its words when not.
fn manifest_reads(root: &Path) -> Result<Value, Trouble> {
    metadata(root, &["--no-deps"])
}

fn metadata(root: &Path, how: &[&str]) -> Result<Value, Trouble> {
    let out = Command::new("timeout")
        .args(["30", "cargo", "metadata", "--offline"])
        .args(how)
        .args(["--format-version", "1", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        // inside the workspace: its own cargo settings are read, and the folder the broker began in may be gone
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Trouble::NotReady(format!("cargo could not be run: {e}")))?;
    if out.status.success() {
        return serde_json::from_slice(&out.stdout)
            .map_err(|e| Trouble::NotReady(format!("cargo's answer is not as expected: {e}")));
    }
    Err(Trouble::NotReady(format!(
        "cargo cannot read the workspace at {}: {}",
        root.display(),
        String::from_utf8_lossy(&out.stderr).trim()
    )))
}

fn not_loaded(status: Status) -> Trouble {
    Trouble::NotReady(format!(
        "the language server could not load its workspaces: {}",
        status.message.unwrap_or_default()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A crate cargo cannot find keeps it from resolving; what the manifests say is watched all the same.
    #[test]
    fn crates_beside_are_known_also_when_cargo_cannot_resolve() {
        let base = std::env::temp_dir().join(format!("shared-beside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let put = |file: &str, text: &str| {
            let path = base.join(file);
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
            std::fs::write(path, text).expect("file");
        };
        let package = |name: &str, needs: &str| {
            put(&format!("{name}/src/lib.rs"), "");
            let head = format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\n");
            put(&format!("{name}/Cargo.toml"), &format!("{head}{needs}"));
        };
        package("member", "workspace = \"../root\"\n");
        package("patch", "[dependencies]\nbelow = { path = \"../below\" }\n");
        package("below", "");
        package("wanted", "");
        package("root", "[dependencies]\npatch = \"1\"\nno-such-crate-anywhere = \"1\"\nwanted = { path = \"../wanted\", optional = true }\n\n[patch.crates-io]\npatch = { path = \"../patch\" }\n\n[workspace]\nmembers = [\"../member\"]\n");
        let found = crates_beside(&base.join("root")).expect("read");
        let _ = std::fs::remove_dir_all(&base);
        let names = ["below", "member", "patch", "wanted"].map(|name| base.join(name));
        assert_eq!(found.folders, names);
        assert!(!found.whole);
    }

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
