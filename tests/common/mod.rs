//! What the proofs share: the installed composition (asked of its one declarer, install-root), a fixture
//! workspace with one clippy lint, and two small wire clients - LSP framing and MCP's line-per-message.
#![allow(dead_code)]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

pub fn checkout() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The plugin: what Claude Code copies when an agent installs it (its launchers read install-root from here).
pub fn plugin() -> PathBuf {
    checkout().join("plugin")
}

/// Where the Arch package installs the composition (packaging/arch/PKGBUILD, `_root`).
pub const PACKAGE_ROOT: &str = "/usr/lib/rust-ide-one";

/// The installed composition the proofs run against: RUST_IDE_ONE_INSTALLED when set, else the Arch package's place
/// when it is installed, else the nix gc root (until the flake retires: backlog rust-ide-retire-nix-install).
pub fn installed() -> PathBuf {
    if let Some(place) = std::env::var_os("RUST_IDE_ONE_INSTALLED").filter(|p| !p.is_empty()) {
        return PathBuf::from(place);
    }
    if Path::new(PACKAGE_ROOT).join("bin/rust-ide-front").exists() {
        return PathBuf::from(PACKAGE_ROOT);
    }
    nix_root()
}

/// True when the proofs run against the Arch package, not the nix install.
pub fn is_package() -> bool {
    installed() != nix_root()
}

/// The gc root: the place install-root declares, under the user's data home.
pub fn nix_root() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".local/share")
        });
    let declared = std::fs::read_to_string(plugin().join("install-root")).expect("install-root");
    data.join(declared.trim())
}

/// A workspace whose one function breaks a clippy lint (ptr_arg) that plain `cargo check` does not report.
pub fn lint_workspace(name: &str) -> PathBuf {
    let base = std::env::var_os("AGENT_BUILD")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join(format!("rust-ide-one-proof-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("workspace");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .expect("manifest");
    std::fs::write(
        dir.join("src/lib.rs"),
        "pub fn len_of(v: &Vec<i32>) -> usize {\n    v.len()\n}\n\npub fn idle() {\n    let unused = 1;\n}\n",
    )
    .expect("source");
    dir
}

/// One LSP message from a server's output, framed by Content-Length; None when the output ends.
fn read_frame(output: &mut BufReader<ChildStdout>) -> Option<Value> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if output.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some(n) = line.strip_prefix("Content-Length: ") {
            length = n.parse().ok()?;
        }
    }
    let mut body = vec![0; length];
    output.read_exact(&mut body).ok()?;
    let message: Value = serde_json::from_slice(&body).ok()?;
    if std::env::var_os("PROOF_TRACE").is_some() {
        eprintln!(
            "<- {}",
            message.to_string().chars().take(300).collect::<String>()
        );
    }
    Some(message)
}

/// A language server over stdio, framed as LSP.
pub struct Lsp {
    child: Child,
    input: ChildStdin,
    incoming: std::sync::mpsc::Receiver<Value>,
    next: u64,
    /// What the server said by window/showMessage (a warning about a setting is read here).
    pub messages: Vec<String>,
}

impl Lsp {
    pub fn start(mut command: Command, workspace: &Path) -> Lsp {
        let mut child = command
            .current_dir(workspace)
            .env("CARGO_TARGET_DIR", workspace.join("target"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the language server starts");
        let input = child.stdin.take().expect("input");
        let mut output = BufReader::new(child.stdout.take().expect("output"));
        let (tell, incoming) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            while let Some(message) = read_frame(&mut output) {
                if tell.send(message).is_err() {
                    break;
                }
            }
        });
        let mut lsp = Lsp {
            child,
            input,
            incoming,
            next: 1,
            messages: Vec::new(),
        };
        let uri = format!("file://{}", workspace.display());
        lsp.request(
            "initialize",
            json!({"processId": null, "rootUri": uri, "capabilities": {"textDocument": {"publishDiagnostics": {}}},
                   "workspaceFolders": [{"uri": uri, "name": "fixture"}]}),
        );
        lsp.notify("initialized", json!({}));
        lsp
    }

    fn send(&mut self, message: Value) {
        let body = message.to_string();
        write!(self.input, "Content-Length: {}\r\n\r\n{}", body.len(), body).expect("send");
        self.input.flush().expect("flush");
    }

    /// The next message, or None when none comes within `wait`.
    fn next_within(&mut self, wait: Duration) -> Option<Value> {
        let message = self.incoming.recv_timeout(wait).ok()?;
        if message["method"] == "window/showMessage" {
            self.messages.push(
                message["params"]["message"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
            );
        }
        Some(message)
    }

    pub fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }

    pub fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let message = self
                .next_within(Duration::from_secs(60))
                .expect("the server answers");
            if message["id"] == id && message.get("method").is_none() {
                return message;
            }
            self.answer_server(&message);
        }
    }

    /// A server's own request (configuration, progress) gets an empty answer so it goes on.
    fn answer_server(&mut self, message: &Value) {
        if message.get("method").is_some() && message.get("id").is_some() {
            let result = if message["method"] == "workspace/configuration" {
                json!(message["params"]["items"]
                    .as_array()
                    .map(|a| vec![Value::Null; a.len()])
                    .unwrap_or_default())
            } else {
                Value::Null
            };
            self.send(json!({"jsonrpc": "2.0", "id": message["id"], "result": result}));
        }
    }

    /// Opens a file and collects the diagnostic codes rust-analyzer publishes for it until one containing `until`
    /// has come, or `wait` is over.
    pub fn diagnostic_codes(&mut self, file: &Path, wait: Duration, until: &str) -> Vec<String> {
        let text = std::fs::read_to_string(file).expect("file");
        self.notify(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": format!("file://{}", file.display()), "languageId": "rust", "version": 1, "text": text}}),
        );
        let began = Instant::now();
        let mut codes: Vec<String> = Vec::new();
        while let Some(left) = wait.checked_sub(began.elapsed()) {
            let Some(message) = self.next_within(left) else {
                break;
            };
            if message["method"] == "textDocument/publishDiagnostics" {
                for d in message["params"]["diagnostics"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    if let Some(code) = d["code"].as_str() {
                        codes.push(code.to_string());
                    }
                }
                if codes.iter().any(|c| c.contains(until)) {
                    break;
                }
            } else {
                self.answer_server(&message);
            }
        }
        codes
    }
}

impl Drop for Lsp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// An MCP server over stdio: one JSON message per line.
pub struct Mcp {
    pub child: Child,
    input: Option<ChildStdin>,
    incoming: std::sync::mpsc::Receiver<Value>,
    next: u64,
}

impl Mcp {
    pub fn start(mut command: Command, workspace: &Path) -> (Mcp, Duration) {
        let began = Instant::now();
        let mut child = command
            .current_dir(workspace)
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the bridge starts");
        let input = child.stdin.take().expect("input");
        let output = BufReader::new(child.stdout.take().expect("output"));
        let (tell, incoming) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if let Ok(message) = serde_json::from_str::<Value>(&line) {
                    if tell.send(message).is_err() {
                        break;
                    }
                }
            }
        });
        let mut mcp = Mcp {
            child,
            input: Some(input),
            incoming,
            next: 1,
        };
        mcp.ask(
            "initialize",
            json!({"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "proof", "version": "0"}}),
        );
        let took = began.elapsed();
        let told = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        writeln!(mcp.input.as_mut().expect("open"), "{told}").expect("told");
        (mcp, took)
    }

    /// Asks and waits up to a minute for the answer.
    pub fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let asked = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.input.as_mut().expect("open"), "{asked}").expect("the bridge reads");
        let began = Instant::now();
        loop {
            let left = Duration::from_secs(60).saturating_sub(began.elapsed());
            let answer = self
                .incoming
                .recv_timeout(left)
                .expect("the bridge answers within a minute");
            if answer["id"] == id {
                return answer;
            }
        }
    }

    /// Closes the bridge's input - the end of an agent's session.
    pub fn close_input(&mut self) {
        self.input = None;
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        // The bridge leads its own process group: everything it started goes with it.
        let _ = Command::new("kill")
            .arg("-KILL")
            .arg("--")
            .arg(format!("-{}", self.child.id()))
            .status();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The path of a flake package built (or already built), asked of nix.
pub fn built(attr: &str) -> PathBuf {
    let out = Command::new("nix")
        .args([
            "--extra-experimental-features",
            "nix-command flakes",
            "build",
            "--no-link",
            "--print-out-paths",
        ])
        .arg(format!(".#{attr}"))
        .current_dir(checkout())
        .output()
        .expect("nix");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    PathBuf::from(String::from_utf8(out.stdout).expect("text").trim())
}

/// The bridge without our patches, started the way the installed one is: the pinned rust-analyzer wrapper.
pub fn bare_bridge(workspace: &Path) -> Command {
    let mut command = Command::new(bare_bridge_program());
    command
        .arg("--lsp")
        .arg(installed().join("bin/rust-ide-analyzer"))
        .arg("--workspace")
        .arg(workspace);
    command
}

/// Running: its /proc entry exists and is not a zombie (an exited child waits for its parent to collect it).
pub fn alive(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    stat.rsplit(") ")
        .next()
        .is_some_and(|rest| !rest.starts_with('Z'))
}

/// Every process whose parent is a thread of `pid`, asked of /proc.
fn children(pid: u32) -> Vec<u32> {
    let mut found = Vec::new();
    for task in std::fs::read_dir(format!("/proc/{pid}/task"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let text = std::fs::read_to_string(task.path().join("children")).unwrap_or_default();
        found.extend(
            text.split_whitespace()
                .filter_map(|p| p.parse::<u32>().ok()),
        );
    }
    found
}

/// `pid` and everything it started, as /proc shows it now.
pub fn family(pid: u32) -> Vec<u32> {
    let mut family = vec![pid];
    let mut i = 0;
    while i < family.len() {
        let more = children(family[i]);
        family.extend(more);
        i += 1;
    }
    family
}

/// The installed bridge itself (not the front), started for a workspace: what the bridge proofs ask.
pub fn bridge(workspace: &Path) -> Command {
    let mut command = Command::new(installed().join("bin/rust-ide-bridge"));
    command.arg("--workspace").arg(workspace);
    command
}

/// A process's name (comm), as /proc has it.
pub fn name_of(pid: u32) -> Option<String> {
    Some(
        std::fs::read_to_string(format!("/proc/{pid}/comm"))
            .ok()?
            .trim()
            .to_string(),
    )
}

/// A bridge broker of its own for one test (its own socket, log and short times), ended with the test: the front a test
/// starts finds it through the same environment and starts it if none runs.
pub struct BrokerEnv {
    pub socket: PathBuf,
    pub log: PathBuf,
    pub extra: Vec<(String, String)>,
}

impl BrokerEnv {
    pub fn new(project: &Path) -> BrokerEnv {
        BrokerEnv {
            socket: project.join("broker.sock"),
            log: project.join("mem.jsonl"),
            extra: Vec::new(),
        }
    }

    pub fn with(mut self, name: &str, value: &str) -> BrokerEnv {
        self.extra.push((name.to_string(), value.to_string()));
        self
    }

    pub fn apply_to(&self, command: &mut Command) {
        self.apply(command);
    }

    fn apply(&self, command: &mut Command) {
        command
            .env("RUST_IDE_BROKER_SOCKET", &self.socket)
            .env("RUST_IDE_BROKER_MEMORY_LOG", &self.log)
            .env(
                "RUST_IDE_BROKER_STATUS_FILE",
                self.socket.with_file_name("bridges.json"),
            )
            .env(
                "RUST_IDE_BROKER_BUILD",
                self.socket.with_file_name("bridge-build"),
            )
            .env("RUST_IDE_BROKER_LINGER_SECONDS", "20")
            .env("XDG_STATE_HOME", self.socket.parent().expect("a folder"));
        for (name, value) in &self.extra {
            command.env(name, value);
        }
    }

    /// The installed front, set to this broker.
    pub fn front(&self) -> Command {
        let mut command = Command::new(installed().join("bin/rust-ide-front"));
        self.apply(&mut command);
        command
    }

    /// What the broker holds: its `--status`.
    pub fn status(&self) -> Value {
        let mut command = Command::new(installed().join("bin/rust-ide-broker"));
        self.apply(&mut command);
        let out = command
            .arg("--status")
            .output()
            .expect("the broker answers its status");
        serde_json::from_slice(&out.stdout).expect("status is JSON")
    }

    /// The bridges the broker holds: (project, server).
    pub fn bridges(&self) -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = self.status()["bridges"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|b| {
                (
                    b["root"].as_str().unwrap_or_default().to_string(),
                    b["server"].as_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        found.sort();
        found
    }
}

impl Drop for BrokerEnv {
    fn drop(&mut self) {
        let mut command = Command::new(installed().join("bin/rust-ide-broker"));
        self.apply(&mut command);
        let _ = command.arg("--shutdown").status();
    }
}

/// rust-analyzer without the composition's settings: the control. For the package, Arch's own (the depends the wrapper
/// runs); for the nix install, the pinned one the flake builds bare.
pub fn bare_rust_analyzer() -> PathBuf {
    if is_package() {
        return PathBuf::from("/usr/bin/rust-analyzer");
    }
    built("rust-analyzer-bare").join("bin/rust-analyzer")
}

/// mcp-language-server as upstream releases it, without our patches: the control the patched bridge is compared with.
/// For the package, upstream's tag of the version packaging/arch/mcp-language-server/PKGBUILD carries, built by `go
/// install` into this checkout's target/ (go is the proofs' need, as nix is the flake's); for the nix install, the
/// flake's bare build.
pub fn bare_bridge_program() -> PathBuf {
    if !is_package() {
        return built("mcp-language-server-bare").join("bin/mcp-language-server");
    }
    let pkgbuild =
        std::fs::read_to_string(checkout().join("packaging/arch/mcp-language-server/PKGBUILD"))
            .expect("the bridge's PKGBUILD");
    let version = pkgbuild
        .lines()
        .find_map(|l| l.strip_prefix("pkgver="))
        .expect("pkgver in the bridge's PKGBUILD");
    let bin = checkout().join(format!("target/bare-bridge-{version}"));
    let program = bin.join("mcp-language-server");
    if !program.exists() {
        let out = Command::new("go")
            .arg("install")
            .arg(format!(
                "github.com/isaacphi/mcp-language-server@v{version}"
            ))
            .env("GOBIN", &bin)
            .output()
            .expect("go runs");
        assert!(
            out.status.success(),
            "go install of the bare bridge: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    program
}
