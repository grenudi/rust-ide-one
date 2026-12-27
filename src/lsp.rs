//! One language server and many askers: requests of several agents go to it at once and each gets the answer to its own.
//! The framing is lsp-server's and the types are gen-lsp-types', rust-analyzer's own crates (decision
//! 2026-12-24-lsp-from-rust-analyzers-own-crates); here is what an asker must be able to rely on. An answer is the server's,
//! or a `Trouble` that says why there is none: a server that still reads its workspaces, one that crashed and one that hangs
//! are all "not ready", told to every asker that waits, and never look like an answer that found nothing.
use gen_lsp_types::{Diagnostic, PublishDiagnosticsParams};
use lsp_server::{Message, Notification, Request, RequestId, Response, ResponseError};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

/// Why there is no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// The server is still reading, crashed or hangs: ask again. Never "none".
    NotReady(String),
    /// The server answered that it cannot: its words.
    Refused(String),
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trouble::NotReady(why) => {
                write!(f, "not ready yet: {why} - this is no answer, ask again")
            }
            Trouble::Refused(why) => write!(f, "{why}"),
        }
    }
}

/// What the server last said of itself (`experimental/serverStatus`, rust-analyzer's extension).
#[derive(Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Status {
    pub quiescent: bool,
    pub health: String,
    pub message: Option<String>,
}

/// LSP 3.17: the document changed while the server computed; the same request is right a moment later.
const CONTENT_MODIFIED: i32 = -32801;
/// LSP 3.17: the server gave the request up by itself; asking again is right too.
const SERVER_CANCELLED: i32 = -32802;
const ASKED_AGAIN: u32 = 5;

/// How long a question waits for the server to be settled.
const SETTLES: Duration = Duration::from_secs(150);

/// How rust-analyzer begins the progress token of a run of its check command (main_loop.rs, `rust-analyzer/flycheck/{id}`).
const CHECK_TOKEN: &str = "rust-analyzer/flycheck/";

#[derive(Default)]
struct State {
    /// The requests under way; the answer once it came.
    asked: HashMap<RequestId, Option<Result<Value, ResponseError>>>,
    status: Status,
    /// How often the server began to read its workspaces anew.
    unsettled: u64,
    /// Why nobody will be answered any more.
    over: Option<String>,
    checks_begun: u64,
    checks_running: HashSet<String>,
    diagnostics: HashMap<String, Vec<Diagnostic>>,
}

/// A running language server, shared by whoever holds it.
pub struct Server {
    /// What goes to the server, written by a thread of its own: a server that stops reading holds up its writer alone, and
    /// whoever asked is told in time.
    input: Sender<Message>,
    state: Mutex<State>,
    changed: Condvar,
    /// Held while a check runs: the server's word that one began or ended does not say whose.
    /// Held by the one whose check runs; true when a check asked for before did not begin in time and may still come.
    checking: Mutex<bool>,
    next: AtomicI32,
}

/// A lock that a panic elsewhere has not made useless: what it guards is replaced whole, never left half done.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Server {
    /// Speaks to a server over its input and output, reading it on a thread of its own until it ends.
    pub fn over(
        mut input: impl Write + Send + 'static,
        mut output: impl BufRead + Send + 'static,
    ) -> Arc<Server> {
        let (to_write, written) = channel::<Message>();
        let server = Arc::new(Server {
            input: to_write,
            state: Mutex::default(),
            changed: Condvar::new(),
            next: AtomicI32::new(1),
            checking: Mutex::new(false),
        });
        let writing = Arc::downgrade(&server);
        std::thread::spawn(move || {
            for message in written {
                if let Err(e) = message.write(&mut input) {
                    if let Some(server) = writing.upgrade() {
                        server.give_up(format!("the language server cannot be written to: {e}"));
                    }
                    return;
                }
            }
        });
        let reading = server.clone();
        std::thread::spawn(move || {
            let why = loop {
                match Message::read(&mut output) {
                    Ok(Some(message)) => reading.take(message),
                    Ok(None) => break "the language server ended".to_string(),
                    Err(e) => break format!("the language server could not be read: {e}"),
                }
            };
            reading.give_up(why);
        });
        server
    }

    /// Nobody is answered from now on: every waiting asker is told why, and so is every later one.
    pub fn give_up(&self, why: String) {
        lock(&self.state).over.get_or_insert(why);
        self.changed.notify_all();
    }

    /// Whether this server will never answer again.
    pub fn is_over(&self) -> bool {
        lock(&self.state).over.is_some()
    }

    /// How often it began to read its workspaces anew: when that moved between a question and its answer, the answer may be
    /// from in between.
    pub fn unsettled(&self) -> u64 {
        lock(&self.state).unsettled
    }

    pub fn status(&self) -> Status {
        lock(&self.state).status.clone()
    }

    /// One message of the server, in the order it sent them: a status or a file's diagnostics taken out of order would
    /// leave the older one standing.
    fn take(&self, message: Message) {
        match message {
            Message::Response(Response {
                id,
                response_result,
            }) => {
                // an asker that gave up has taken its place away
                if let Some(place) = lock(&self.state).asked.get_mut(&id) {
                    *place = Some(response_result);
                }
            }
            Message::Request(request) => {
                let answer = answer_to_server(&request);
                let _ = self.send(Response::new_ok(request.id, answer).into());
            }
            Message::Notification(told) => self.note(told),
        }
        self.changed.notify_all();
    }

    fn note(&self, told: Notification) {
        let mut state = lock(&self.state);
        match told.method.as_str() {
            "experimental/serverStatus" => {
                if let Ok(status) = serde_json::from_value::<Status>(told.params) {
                    if state.status.quiescent && !status.quiescent {
                        state.unsettled += 1;
                    }
                    state.status = status;
                }
            }
            "textDocument/publishDiagnostics" => {
                if let Ok(p) = serde_json::from_value::<PublishDiagnosticsParams>(told.params) {
                    let uri = json!(p.uri).as_str().unwrap_or_default().to_string();
                    state.diagnostics.insert(uri, p.diagnostics);
                }
            }
            "$/progress" => {
                let token = told.params["token"].as_str().unwrap_or_default();
                if token.starts_with(CHECK_TOKEN) {
                    match told.params["value"]["kind"].as_str() {
                        Some("begin") => {
                            state.checks_begun += 1;
                            state.checks_running.insert(token.to_string());
                        }
                        Some("end") => {
                            state.checks_running.remove(token);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn send(&self, message: Message) -> Result<(), Trouble> {
        if let Some(why) = &lock(&self.state).over {
            return Err(Trouble::NotReady(why.clone()));
        }
        let gone = "the language server cannot be written to".to_string();
        self.input
            .send(message)
            .map_err(|_| Trouble::NotReady(gone))
    }

    pub fn notify(&self, method: &str, params: Value) -> Result<(), Trouble> {
        self.send(Notification::new(method.to_string(), params).into())
    }

    /// Asks and waits for the answer to this very request, whoever else asks meanwhile. One that is not answered in time
    /// is taken as a hang: this server is over, for everybody, and the next call starts another.
    pub fn ask(&self, method: &str, params: Value, wait: Duration) -> Result<Value, Trouble> {
        let mut again = 0;
        loop {
            match self.ask_once(method, params.clone(), wait)? {
                Ok(answer) => return Ok(answer),
                Err(e) if is_stale(&e) && again < ASKED_AGAIN => {
                    again += 1;
                    std::thread::sleep(Duration::from_millis(100) * again);
                }
                Err(e) if is_stale(&e) => {
                    return Err(Trouble::NotReady("its files keep changing".into()))
                }
                Err(e) => return Err(Trouble::Refused(e.message)),
            }
        }
    }

    /// Asks about code: an answer counts only when the server was settled from the question to the answer. While it reads its
    /// workspaces anew, another agent's worktree joining, it answers with nothing where there is something; that answer is
    /// dropped and the question asked again once it is ready.
    pub fn ask_settled(
        &self,
        method: &str,
        params: Value,
        wait: Duration,
    ) -> Result<Value, Trouble> {
        let began = Instant::now();
        loop {
            self.wait_ready(SETTLES)?;
            let before = lock(&self.state).unsettled;
            let answer = self.ask(method, params.clone(), wait)?;
            let state = lock(&self.state);
            if state.status.quiescent && state.unsettled == before {
                return Ok(answer);
            }
            if began.elapsed() > SETTLES {
                return Err(Trouble::NotReady(
                    "its workspaces keep being read anew".into(),
                ));
            }
        }
    }

    fn ask_once(
        &self,
        method: &str,
        params: Value,
        wait: Duration,
    ) -> Result<Result<Value, ResponseError>, Trouble> {
        let id = RequestId::from(self.next.fetch_add(1, Ordering::SeqCst));
        lock(&self.state).asked.insert(id.clone(), None);
        let sent = self.send(Request::new(id.clone(), method.to_string(), params).into());
        let answered = sent.and_then(|()| {
            self.wait_until(wait, |state| {
                state.asked.get_mut(&id).and_then(Option::take)
            })
        });
        lock(&self.state).asked.remove(&id);
        match answered {
            Ok(Some(answer)) => Ok(answer),
            Ok(None) => {
                let why = format!("the language server did not answer {method} within {wait:?}");
                self.give_up(why.clone());
                Err(Trouble::NotReady(why))
            }
            Err(trouble) => Err(trouble),
        }
    }

    /// Waits until `look` finds something in the state: that, or None when the time is over; Trouble when the server is.
    fn wait_until<T>(
        &self,
        wait: Duration,
        mut look: impl FnMut(&mut State) -> Option<T>,
    ) -> Result<Option<T>, Trouble> {
        let began = Instant::now();
        let mut state = lock(&self.state);
        loop {
            if let Some(found) = look(&mut state) {
                return Ok(Some(found));
            }
            if let Some(why) = &state.over {
                return Err(Trouble::NotReady(why.clone()));
            }
            let Some(left) = wait.checked_sub(began.elapsed()) else {
                return Ok(None);
            };
            state = self
                .changed
                .wait_timeout(state, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }

    /// Waits until the server has read all its workspaces. A slow one is not a hang: it goes on, and this asker is told.
    pub fn wait_ready(&self, wait: Duration) -> Result<Status, Trouble> {
        self.wait_until(wait, |state| {
            state.status.quiescent.then(|| state.status.clone())
        })?
        .ok_or_else(|| {
            Trouble::NotReady(format!(
                "the language server is still reading the workspace after {wait:?}"
            ))
        })
    }

    /// Returns once the server has taken every message sent before: it answers a request it does not know at once, in its
    /// turn, so what those messages set off (a workspace read anew) is under way and its status says so.
    pub fn catch_up(&self) -> Result<(), Trouble> {
        match self.ask_once("rust-ide-one/catchUp", Value::Null, Duration::from_secs(60)) {
            Ok(_) => Ok(()),
            Err(trouble) => Err(trouble),
        }
    }

    /// Has the check command (cargo clippy) run for a file's crate and waits for its end: Ok(None), or what the reader must
    /// know because the check is not whole.
    pub fn check(
        &self,
        uri: &str,
        begin: Duration,
        wait: Duration,
    ) -> Result<Option<String>, Trouble> {
        let asked = Instant::now();
        let mut one_may_come = loop {
            match self.checking.try_lock() {
                Ok(held) => break held,
                Err(TryLockError::Poisoned(e)) => break e.into_inner(),
                Err(TryLockError::WouldBlock) if asked.elapsed() > wait => {
                    return Ok(Some(format!("other agents' checks kept the compiler's check waiting for {wait:?}, so errors only the compiler finds are not here - ask again")));
                }
                Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(50)),
            }
        };
        let first = self.check_now(uri, begin, wait, &mut one_may_come)?;
        if first.is_none() && std::mem::take(&mut *one_may_come) {
            // what ended may have been the check of who asked before and gave up
            return self.check_now(uri, begin, wait, &mut one_may_come);
        }
        Ok(first)
    }

    fn check_now(
        &self,
        uri: &str,
        begin: Duration,
        wait: Duration,
        may_come: &mut bool,
    ) -> Result<Option<String>, Trouble> {
        let before = lock(&self.state).checks_begun;
        self.notify(
            "rust-analyzer/runFlycheck",
            json!({"textDocument": {"uri": uri}}),
        )?;
        if self
            .wait_until(begin, |s| (s.checks_begun > before).then_some(()))?
            .is_none()
        {
            *may_come = true;
            return Ok(Some("the compiler's check did not run for this file (is it in a crate of the workspace?), so errors only the compiler finds are not here".into()));
        }
        let ended = self.wait_until(wait, |s| s.checks_running.is_empty().then_some(()))?;
        Ok(ended.is_none().then(|| format!("the compiler's check has not ended after {wait:?}, so errors only the compiler finds may be missing - ask again")))
    }

    /// What the server last published for a file.
    pub fn diagnostics(&self, uri: &str) -> Vec<Diagnostic> {
        lock(&self.state)
            .diagnostics
            .get(uri)
            .cloned()
            .unwrap_or_default()
    }
}

fn is_stale(error: &ResponseError) -> bool {
    [CONTENT_MODIFIED, SERVER_CANCELLED].contains(&error.code)
}

/// The answer to the server's own request: each of its settings as it has it (they are in its file, no client sends
/// options), and yes to the rest (a progress token, a registration).
fn answer_to_server(request: &Request) -> Value {
    if request.method == "workspace/configuration" {
        let asked = request.params["items"].as_array().map_or(0, Vec::len);
        return json!(vec![Value::Null; asked]);
    }
    Value::Null
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, PipeReader, PipeWriter};

    const SOON: Duration = Duration::from_secs(5);

    /// A server whose words a test writes: (ours, what it hears, what it says).
    fn scripted() -> (Arc<Server>, BufReader<PipeReader>, PipeWriter) {
        let (hears, input) = std::io::pipe().expect("pipe");
        let (output, says) = std::io::pipe().expect("pipe");
        let server = Server::over(input, BufReader::new(output));
        (server, BufReader::new(hears), says)
    }

    fn heard(from: &mut BufReader<PipeReader>) -> Request {
        loop {
            match Message::read(from).expect("read").expect("a message") {
                Message::Request(r) => return r,
                _ => continue,
            }
        }
    }

    fn say(to: &mut PipeWriter, method: &str, params: Value) {
        Message::from(Notification::new(method.into(), params))
            .write(to)
            .expect("said");
    }

    fn asker(server: &Arc<Server>, what: &str) -> std::thread::JoinHandle<Result<Value, Trouble>> {
        let (server, what) = (server.clone(), what.to_string());
        std::thread::spawn(move || server.ask(&what, json!({}), SOON))
    }

    #[test]
    fn a_slow_question_holds_up_nobody_and_each_gets_its_own_answer() {
        let (server, mut hears, mut says) = scripted();
        let slow = asker(&server, "slow");
        let first = heard(&mut hears);
        let quick = asker(&server, "quick");
        let second = heard(&mut hears);
        let answer = |r: &Request| Message::from(Response::new_ok(r.id.clone(), r.method.clone()));
        answer(&second).write(&mut says).expect("answered");
        assert_eq!(quick.join().expect("asked"), Ok(json!("quick")));
        assert!(!slow.is_finished(), "the slow one still waits");
        answer(&first).write(&mut says).expect("answered");
        assert_eq!(slow.join().expect("asked"), Ok(json!("slow")));
    }

    #[test]
    fn a_crash_is_not_ready_for_every_asker_and_every_later_one() {
        let (server, mut hears, says) = scripted();
        let askers: Vec<_> = (0..3).map(|_| asker(&server, "references")).collect();
        for _ in &askers {
            heard(&mut hears);
        }
        drop(says);
        for a in askers {
            let told = a.join().expect("asked").expect_err("no answer");
            assert!(matches!(told, Trouble::NotReady(_)), "{told:?}");
            assert!(told.to_string().starts_with("not ready yet"), "{told}");
        }
        assert!(server.is_over());
        assert!(matches!(
            server.ask("later", json!({}), SOON),
            Err(Trouble::NotReady(_))
        ));
        assert!(server.wait_ready(SOON).is_err());
    }

    #[test]
    fn a_hang_is_not_ready_for_the_one_that_waited_and_for_the_others() {
        let (server, mut hears, _says) = scripted();
        let other = asker(&server, "other");
        heard(&mut hears);
        let short = Duration::from_millis(100);
        let told = server.ask("references", json!({}), short);
        assert!(matches!(told, Err(Trouble::NotReady(_))), "{told:?}");
        assert!(matches!(
            other.join().expect("asked"),
            Err(Trouble::NotReady(_))
        ));
        assert!(server.is_over(), "the next call starts another server");
    }

    #[test]
    fn a_stale_answer_is_asked_again_and_a_refusal_is_not() {
        let (server, mut hears, mut says) = scripted();
        let a = asker(&server, "rename");
        for code in [CONTENT_MODIFIED, CONTENT_MODIFIED, -32602] {
            let r = heard(&mut hears);
            Message::from(Response::new_err(r.id, code, "words".into()))
                .write(&mut says)
                .expect("answered");
        }
        assert_eq!(
            a.join().expect("asked"),
            Err(Trouble::Refused("words".into()))
        );
    }

    #[test]
    fn it_is_ready_when_it_says_so_and_a_slow_one_goes_on() {
        let (server, _hears, mut says) = scripted();
        let short = Duration::from_millis(50);
        assert!(server.wait_ready(short).is_err(), "it has said nothing yet");
        assert!(!server.is_over(), "slow is not hung");
        let status = |quiescent| json!({"quiescent": quiescent, "health": "ok"});
        say(&mut says, "experimental/serverStatus", status(true));
        assert!(server.wait_ready(SOON).is_ok());
        say(&mut says, "experimental/serverStatus", status(false));
        say(&mut says, "seen", Value::Null);
        std::thread::sleep(short);
        assert!(server.wait_ready(short).is_err(), "it reads anew");
    }

    #[test]
    fn a_server_that_stops_reading_holds_up_nobody_past_their_time() {
        let (server, _hears_nothing, _says) = scripted();
        let much = "x".repeat(1 << 20);
        let began = Instant::now();
        let short = Duration::from_millis(300);
        let first = asker(&server, "first");
        let told = server.ask("second", json!({"much": much}), short);
        assert!(matches!(told, Err(Trouble::NotReady(_))), "{told:?}");
        assert!(matches!(
            first.join().expect("asked"),
            Err(Trouble::NotReady(_))
        ));
        assert!(began.elapsed() < SOON, "{:?}", began.elapsed());
    }

    #[test]
    fn an_answer_from_while_it_read_anew_is_dropped_and_asked_for_again() {
        let (server, mut hears, mut says) = scripted();
        let status = |quiescent| json!({"quiescent": quiescent, "health": "ok"});
        say(&mut says, "experimental/serverStatus", status(true));
        let asked = {
            let server = server.clone();
            std::thread::spawn(move || server.ask_settled("references", json!({}), SOON))
        };
        let answer = |r: Request, with: Value, says: &mut PipeWriter| {
            Message::from(Response::new_ok(r.id, with))
                .write(says)
                .expect("answered")
        };
        // another worktree joins between the question and its answer: nothing is found, and that is no answer
        let first = heard(&mut hears);
        say(&mut says, "experimental/serverStatus", status(false));
        say(&mut says, "experimental/serverStatus", status(true));
        answer(first, json!([]), &mut says);
        // still reading when it answers
        let second = heard(&mut hears);
        say(&mut says, "experimental/serverStatus", status(false));
        answer(second, json!([]), &mut says);
        std::thread::sleep(Duration::from_millis(100));
        assert!(
            !asked.is_finished(),
            "an empty answer of an unsettled server is no answer"
        );
        say(&mut says, "experimental/serverStatus", status(true));
        // given up by the server itself: asked again too
        let third = heard(&mut hears);
        Message::from(Response::new_err(
            third.id,
            SERVER_CANCELLED,
            "cancelled".into(),
        ))
        .write(&mut says)
        .expect("answered");
        let fourth = heard(&mut hears);
        answer(fourth, json!(["found"]), &mut says);
        assert_eq!(asked.join().expect("asked"), Ok(json!(["found"])));
    }

    #[test]
    fn a_check_is_waited_for_and_one_that_is_not_whole_is_said() {
        let (server, mut hears, mut says) = scripted();
        let told = std::thread::spawn(move || {
            let mut kinds = vec![vec!["begin", "report", "end"], vec!["begin"], vec![]].into_iter();
            while let Ok(Some(message)) = Message::read(&mut hears) {
                assert!(
                    matches!(&message, Message::Notification(n) if n.method == "rust-analyzer/runFlycheck")
                );
                for kind in kinds.next().unwrap_or_default() {
                    say(
                        &mut says,
                        "$/progress",
                        json!({"token": "rust-analyzer/flycheck/0", "value": {"kind": kind}}),
                    );
                }
            }
        });
        let short = Duration::from_millis(200);
        assert_eq!(server.check("file:///w/l.rs", SOON, SOON), Ok(None));
        let late = server.check("file:///w/l.rs", SOON, short).expect("alive");
        assert!(late.is_some_and(|w| w.contains("has not ended")));
        let none = server.check("file:///w/l.rs", short, short).expect("alive");
        assert!(none.is_some_and(|w| w.contains("did not run")));
        drop(server);
        drop(told);
    }

    #[test]
    fn a_check_that_begins_after_its_asker_gave_up_is_not_the_next_ones() {
        let (server, mut hears, mut says) = scripted();
        let step = |says: &mut PipeWriter, file: &str, kind: &str| {
            say(
                says,
                "$/progress",
                json!({"token": format!("rust-analyzer/flycheck/{file}"), "value": {"kind": kind}}),
            );
        };
        let asked = |hears: &mut BufReader<PipeReader>| match Message::read(hears) {
            Ok(Some(Message::Notification(n))) => n.params["textDocument"]["uri"].clone(),
            other => panic!("{other:?}"),
        };
        let short = Duration::from_millis(100);
        let none = server.check("file:///w/a.rs", short, SOON).expect("alive");
        assert!(none.is_some_and(|w| w.contains("did not run")));
        assert_eq!(asked(&mut hears), "file:///w/a.rs");
        let next = {
            let server = server.clone();
            std::thread::spawn(move || server.check("file:///w/b.rs", SOON, SOON))
        };
        assert_eq!(asked(&mut hears), "file:///w/b.rs");
        step(&mut says, "0", "begin");
        step(&mut says, "0", "end");
        std::thread::sleep(Duration::from_millis(300));
        assert!(!next.is_finished(), "that was the first one's check");
        assert_eq!(asked(&mut hears), "file:///w/b.rs");
        step(&mut says, "0", "begin");
        step(&mut says, "0", "end");
        assert_eq!(next.join().expect("asked"), Ok(None));
    }
}
