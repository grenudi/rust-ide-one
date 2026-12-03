//! A client of an MCP server over stdio (one JSON message per line): the front's way to its bridges.
use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// Why a request got no result: the server answered with an error (it is healthy), or the way to it broke (it is not).
#[derive(Debug)]
pub enum Failure {
    Server(Value),
    Broken(anyhow::Error),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Server(error) => write!(f, "the bridge answered with an error: {error}"),
            Failure::Broken(e) => write!(f, "{e:#}"),
        }
    }
}

pub struct Client {
    pub child: Child,
    input: Option<ChildStdin>,
    incoming: Receiver<Value>,
    next: u64,
    stopped: bool,
}

impl Client {
    /// Starts the server in its own process group and does the MCP handshake.
    pub fn start(mut command: Command, handshake_wait: Duration) -> Result<Client> {
        let mut child = command
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("the bridge starts")?;
        let input = child.stdin.take().context("input")?;
        let output = BufReader::new(child.stdout.take().context("output")?);
        let (tell, incoming) = channel();
        std::thread::spawn(move || {
            // a line that is not UTF-8 or not JSON is skipped; the end of the output ends the reader
            for line in output.split(b'\n').map_while(Result::ok) {
                if let Ok(message) = serde_json::from_slice::<Value>(&line) {
                    if tell.send(message).is_err() {
                        break;
                    }
                }
            }
        });
        let mut client = Client {
            child,
            input: Some(input),
            incoming,
            next: 1,
            stopped: false,
        };
        client
            .request(
                "initialize",
                json!({"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "rust-ide-front", "version": "0"}}),
                handshake_wait,
            )
            .map_err(|f| anyhow!("{f}"))?;
        client
            .send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .map_err(|f| anyhow!("{f}"))?;
        Ok(client)
    }

    /// Whether the server's process still runs (a bridge that died between calls is started afresh, not retried into).
    pub fn running(&mut self) -> bool {
        !self.stopped && matches!(self.child.try_wait(), Ok(None))
    }

    fn send(&mut self, message: &Value) -> Result<(), Failure> {
        let input = self
            .input
            .as_mut()
            .ok_or_else(|| Failure::Broken(anyhow!("the bridge's input is closed")))?;
        let line = format!("{message}\n");
        input
            .write_all(line.as_bytes())
            .and_then(|()| input.flush())
            .map_err(|e| Failure::Broken(anyhow!("the bridge cannot be written to: {e}")))
    }

    /// Asks and waits for the answer with the same id: its `result`.
    pub fn request(
        &mut self,
        method: &str,
        params: Value,
        wait: Duration,
    ) -> Result<Value, Failure> {
        let id = self.next;
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let began = Instant::now();
        loop {
            let left = wait.checked_sub(began.elapsed()).unwrap_or_default();
            let answer = match self.incoming.recv_timeout(left) {
                Ok(a) => a,
                Err(RecvTimeoutError::Timeout) => {
                    return Err(Failure::Broken(anyhow!(
                        "the bridge did not answer {method} within {wait:?}"
                    )))
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(Failure::Broken(anyhow!(
                        "the bridge ended before it answered {method}"
                    )))
                }
            };
            // an answer has our id and no method (a request of the server's own with the same id is not one)
            if answer["id"] == id && answer.get("method").is_none() {
                return match answer.get("error") {
                    Some(error) => Err(Failure::Server(error.clone())),
                    None => Ok(answer["result"].clone()),
                };
            }
        }
    }

    /// The bridge's whole process group goes: it, its rust-analyzer and what they started. Once only: a pid reaped
    /// here may be another process group's leader later.
    pub fn stop(&mut self) {
        if std::mem::replace(&mut self.stopped, true) {
            return;
        }
        self.input = None;
        let _ = Command::new("kill")
            .arg("-KILL")
            .arg("--")
            .arg(format!("-{}", self.child.id()))
            .status();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.stop();
    }
}
