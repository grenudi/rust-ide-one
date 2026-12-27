//! Proofs of the lazy front and the broker behind it (items rust-ide-bridge-lazy-per-call, rust-ide-composition-limits):
//! a session that touches no project starts nothing; one that works on a project elsewhere gets its bridge, started by
//! the broker, which owns every bridge on the machine - two sessions on one project share ONE bridge, the machine-wide
//! budget ends the bridge idle longest to make room for another, an idle bridge is ended, a bridge outlives its session
//! until it is idle, and what each held is recorded. Each test has a broker of its own (its socket, log and times).

mod common;
use common::BrokerEnv;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A workspace for a session to enter, apart from the folder the session itself started in.
fn session_and_project(name: &str) -> (PathBuf, PathBuf) {
    let project = common::lint_workspace(name);
    let session = project.with_file_name(format!("session-plain-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&session).expect("a folder with no Cargo project, beside the project");
    (session, project)
}

fn names_of(listed: &serde_json::Value) -> Vec<String> {
    listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_string))
        .collect()
}

/// Hovers on the project's lib.rs until the server answers (a bridge starts and loads on the first call).
fn hover_until_answered(front: &mut common::Mcp, project: &Path) {
    let began = Instant::now();
    let asked = json!({"name": "hover", "arguments": {"filePath": project.join("src/lib.rs"), "line": 1, "column": 8}});
    loop {
        let answer = front.ask("tools/call", asked.clone());
        let text = answer["result"]["content"][0]["text"].as_str();
        if answer["result"]["isError"] != true && text.is_some_and(|t| !t.is_empty()) {
            return;
        }
        assert!(began.elapsed() < Duration::from_secs(300), "never answered");
        std::thread::sleep(Duration::from_secs(2));
    }
}

fn wait_until(seconds: u64, mut done: impl FnMut() -> bool) -> bool {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(seconds) {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    done()
}

#[test]
fn a_session_in_a_folder_with_no_rust_project_starts_nothing() {
    let (session, project) = session_and_project("front-none");
    let broker = BrokerEnv::new(&project);
    let (mut front, took) = common::Mcp::start(broker.front(), &session);
    let listed = front.ask("tools/list", json!({}));
    assert_eq!(names_of(&listed).len(), 6);
    let by_name = front.ask(
        "tools/call",
        json!({"name": "references", "arguments": {"symbolName": "anything"}}),
    );
    assert_eq!(
        by_name["result"]["isError"], true,
        "no Rust project known: refused in words"
    );
    assert_eq!(
        common::family(front.child.id()),
        vec![front.child.id()],
        "the front alone: no bridge, no rust-analyzer"
    );
    assert!(!broker.socket.exists(), "no broker was started either");
    assert!(
        took < Duration::from_secs(2),
        "answered initialize after {took:?}"
    );
}

#[test]
fn working_on_a_project_elsewhere_gets_its_bridge_from_the_broker_and_renames() {
    let (session, project) = session_and_project("front-rename");
    let file = project.join("src/lib.rs");
    let broker = BrokerEnv::new(&project);
    let (mut front, _) = common::Mcp::start(broker.front(), &session);
    let began = Instant::now();
    let said = loop {
        let answer = front.ask("tools/call", json!({"name": "rename_symbol", "arguments": {"filePath": file, "line": 1, "column": 8, "newName": "length_of"}}));
        let text = answer["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let loading = text.contains("No references found")
            || text.contains("content modified")
            || text.is_empty();
        if !loading || began.elapsed() > Duration::from_secs(300) {
            break text;
        }
        std::thread::sleep(Duration::from_secs(2));
    };
    assert!(said.starts_with("Successfully renamed"), "{said}");
    assert!(std::fs::read_to_string(&file)
        .expect("file")
        .contains("pub fn length_of("));
    assert_eq!(broker.bridges().len(), 1, "{:?}", broker.status());
    let refs = front.ask(
        "tools/call",
        json!({"name": "references", "arguments": {"symbolName": "length_of"}}),
    );
    assert_ne!(
        refs["result"]["isError"], true,
        "a call by name goes to the project last worked in: {refs}"
    );
}

#[test]
fn the_fronts_tools_are_the_bridges_own() {
    let ws = common::lint_workspace("front-tools");
    let (mut bridge, _) = common::Mcp::start(common::bridge(&ws), &ws);
    let real = bridge.ask("tools/list", json!({}));
    let ours: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/bridge-tools.json")).expect("fixture");
    assert_eq!(
        real["result"], ours,
        "the bridge's tool list changed: capture tests/fixtures/bridge-tools.json again"
    );
}

#[test]
fn two_sessions_on_one_project_share_one_bridge() {
    let (session, project) = session_and_project("front-share");
    let broker = BrokerEnv::new(&project);
    let (mut one, _) = common::Mcp::start(broker.front(), &session);
    let (mut two, _) = common::Mcp::start(broker.front(), &session);
    hover_until_answered(&mut one, &project);
    hover_until_answered(&mut two, &project);
    assert_eq!(
        broker.bridges().len(),
        1,
        "one rust-analyzer for the project, not one per session: {:?}",
        broker.status()
    );
}

#[test]
fn a_bridge_outlives_its_session_and_goes_when_idle_recording_what_it_held() {
    let (session, project) = session_and_project("front-idle");
    let broker = BrokerEnv::new(&project).with("RUST_IDE_BROKER_IDLE_SECONDS", "25");
    let (mut front, _) = common::Mcp::start(broker.front(), &session);
    hover_until_answered(&mut front, &project);
    front.close_input();
    assert!(
        wait_until(10, || !common::alive(front.child.id())),
        "the front ends with its session"
    );
    assert_eq!(
        broker.bridges().len(),
        1,
        "the bridge is the broker's: it is still there"
    );
    assert!(
        wait_until(120, || broker.bridges().is_empty()),
        "an idle bridge is ended: {:?}",
        broker.status()
    );
    // the broker takes a bridge out of its pool first, then reads what it held and writes the line
    wait_until(20, || {
        std::fs::read_to_string(&broker.log).is_ok_and(|log| log.contains("stopped idle"))
    });
    let log = std::fs::read_to_string(&broker.log).expect("a memory log");
    let lines: Vec<serde_json::Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"))
        .collect();
    let whys: Vec<&str> = lines.iter().filter_map(|l| l["why"].as_str()).collect();
    assert!(whys.contains(&"stopped idle"), "{whys:?}");
    assert!(
        lines
            .iter()
            .all(|l| l["peak_resident_mib"].as_u64().unwrap_or(0) > 50
                && l["processes"].as_u64().unwrap_or(0) >= 2
                && l["server"] == "rust-analyzer"),
        "{lines:?}"
    );
}

#[test]
fn the_budget_ends_the_idle_bridge_to_start_another() {
    let (session, one) = session_and_project("front-budget-a");
    let two = common::lint_workspace("front-budget-b");
    // room for one rust-analyzer of the fixture's size and not for two (the estimate for a new one is 2000 MiB)
    let broker = BrokerEnv::new(&one).with("RUST_IDE_BROKER_MEMORY_MIB", "2500");
    let (mut front, _) = common::Mcp::start(broker.front(), &session);
    hover_until_answered(&mut front, &one);
    assert_eq!(broker.bridges().len(), 1);
    hover_until_answered(&mut front, &two);
    let held = broker.bridges();
    assert_eq!(
        held.len(),
        1,
        "the first, idle, was ended for the second: {:?}",
        broker.status()
    );
    assert!(held[0].0.contains("front-budget-b"), "{held:?}");
    let log = std::fs::read_to_string(&broker.log).expect("a memory log");
    assert!(log.contains("ended for the budget"), "{log}");
}

#[test]
fn the_brokers_end_ends_every_bridge() {
    let (session, project) = session_and_project("front-end");
    let broker = BrokerEnv::new(&project);
    let (mut front, _) = common::Mcp::start(broker.front(), &session);
    hover_until_answered(&mut front, &project);
    let pid = broker.status()["bridges"][0]["pid"]
        .as_u64()
        .expect("a bridge pid") as u32;
    let family = common::family(pid);
    assert!(family.len() > 1);
    let nices: Vec<Option<i32>> = family
        .iter()
        .filter(|p| common::alive(**p))
        .map(|p| rust_ide_one::proc::nice_of(*p))
        .collect();
    assert!(
        nices.iter().all(|n| n.is_none_or(|n| n == 19)),
        "a bridge and its servers run below everything of the machine's person: {nices:?}"
    );
    drop(broker);
    assert!(
        wait_until(30, || family.iter().all(|p| !common::alive(*p))),
        "bridges outlived the broker's end"
    );
}

/// The scenario of the brief, on a real workspace: a session that starts in /home/mll (no Cargo project there) starts
/// nothing; entering a worktree of another repository by a file path gets hover from a bridge the broker starts for that
/// project. FRONT_REAL_FILE is a Rust file in it, LINE and COLUMN a symbol (a detached read worktree is fine: nothing is
/// renamed).
#[test]
#[ignore = "names a real workspace: FRONT_REAL_FILE, FRONT_REAL_LINE, FRONT_REAL_COLUMN"]
fn a_session_in_home_enters_a_real_worktree() {
    let file = PathBuf::from(std::env::var("FRONT_REAL_FILE").expect("FRONT_REAL_FILE"));
    let at = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .expect(name)
    };
    let home = PathBuf::from(std::env::var("HOME").expect("HOME"));
    let scratch = common::lint_workspace("front-real");
    let broker = BrokerEnv::new(&scratch);
    let (mut front, _) = common::Mcp::start(broker.front(), &home);
    assert!(!broker.socket.exists(), "in /home/mll: nothing started");
    let began = Instant::now();
    let hover = loop {
        let answer = front.ask("tools/call", json!({"name": "hover", "arguments": {"filePath": file, "line": at("FRONT_REAL_LINE"), "column": at("FRONT_REAL_COLUMN")}}));
        let text = answer["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if (!text.is_empty() && !text.contains("No hover") && !text.contains("content modified"))
            || began.elapsed() > Duration::from_secs(600)
        {
            break text;
        }
        std::thread::sleep(Duration::from_secs(3));
    };
    assert!(!hover.is_empty() && !hover.contains("No hover"), "{hover}");
    eprintln!(
        "front-real: hover answered after {:?}: {}",
        began.elapsed(),
        hover.chars().take(120).collect::<String>()
    );
    assert_eq!(broker.bridges().len(), 1, "{:?}", broker.status());
}

/// The installed broker, started by hand as a front would start it.
fn start_broker(broker: &BrokerEnv) -> std::process::Child {
    let mut command = std::process::Command::new(common::installed().join("bin/rust-ide-broker"));
    broker.apply_to(&mut command);
    command.spawn().expect("the broker starts")
}

#[test]
fn two_brokers_started_together_leave_one_owner_of_the_socket() {
    let (_, project) = session_and_project("front-two-brokers");
    let broker = BrokerEnv::new(&project);
    let mut first = start_broker(&broker);
    let mut second = start_broker(&broker);
    assert!(
        wait_until(15, || first.try_wait().expect("wait").is_some()
            || second.try_wait().expect("wait").is_some()),
        "the one that is not the owner ends at once"
    );
    let (ended, kept) = if first.try_wait().expect("wait").is_some() {
        (&mut first, &mut second)
    } else {
        (&mut second, &mut first)
    };
    assert!(
        ended.wait().expect("wait").success(),
        "it ends without an error"
    );
    assert!(kept.try_wait().expect("wait").is_none(), "the owner stays");
    assert_eq!(
        broker.status()["broker_pid"].as_u64(),
        Some(u64::from(kept.id())),
        "the socket answers from the owner"
    );
    drop(broker);
    assert!(wait_until(15, || kept.try_wait().expect("wait").is_some()));
}

#[test]
fn a_stale_socket_file_is_replaced_by_the_new_owner() {
    let (session, project) = session_and_project("front-stale");
    let broker = BrokerEnv::new(&project);
    drop(std::os::unix::net::UnixListener::bind(&broker.socket).expect("a socket file is left"));
    assert!(broker.socket.exists());
    let (mut front, _) = common::Mcp::start(broker.front(), &session);
    hover_until_answered(&mut front, &project);
    assert_eq!(broker.bridges().len(), 1);
}

#[test]
fn a_client_that_sends_nothing_neither_blocks_the_others_nor_stays() {
    let (_, project) = session_and_project("front-silent");
    let broker = BrokerEnv::new(&project);
    let mut owner = start_broker(&broker);
    assert!(wait_until(15, || broker.socket.exists()));
    let mut silent = std::os::unix::net::UnixStream::connect(&broker.socket).expect("connects");
    assert_eq!(
        broker.status()["bridges"].as_array().map(Vec::len),
        Some(0),
        "others are answered while it is silent"
    );
    silent
        .set_read_timeout(Some(Duration::from_secs(20)))
        .expect("timeout");
    let mut buffer = [0u8; 1];
    let read = std::io::Read::read(&mut silent, &mut buffer);
    assert!(
        matches!(read, Ok(0)),
        "the broker closes a connection that sends no request: {read:?}"
    );
    drop(broker);
    assert!(wait_until(15, || owner.try_wait().expect("wait").is_some()));
}

#[test]
fn a_bridge_that_is_starting_does_not_hold_up_the_status() {
    let (session, project) = session_and_project("front-status-while-starting");
    let broker = BrokerEnv::new(&project);
    let (mut front, _) = common::Mcp::start(broker.front(), &session);
    let asked = Instant::now();
    std::thread::scope(|scope| {
        let hover = scope.spawn(|| hover_until_answered(&mut front, &project));
        // while the first call is starting and loading the bridge, the broker answers what it holds
        let mut answered_within = Vec::new();
        while !hover.is_finished() && asked.elapsed() < Duration::from_secs(60) {
            let began = Instant::now();
            let _ = broker.status();
            answered_within.push(began.elapsed());
            std::thread::sleep(Duration::from_millis(300));
        }
        assert!(
            answered_within.iter().all(|t| *t < Duration::from_secs(3)),
            "the status waited on a start: {answered_within:?}"
        );
        hover.join().expect("the hover");
    });
}

#[test]
fn bridges_do_not_outlive_a_broker_that_was_killed() {
    let (session, project) = session_and_project("front-kill");
    let broker = BrokerEnv::new(&project);
    let (mut front, _) = common::Mcp::start(broker.front(), &session);
    hover_until_answered(&mut front, &project);
    let status = broker.status();
    let pid = status["bridges"][0]["pid"].as_u64().expect("a bridge") as u32;
    let family = common::family(pid);
    assert!(family.len() > 1);
    let broker_pid = status["broker_pid"].as_u64().expect("the broker's pid");
    assert!(std::process::Command::new("kill")
        .args(["-KILL", &broker_pid.to_string()])
        .status()
        .expect("kill")
        .success());
    assert!(
        wait_until(60, || family.iter().all(|p| !common::alive(*p))),
        "a bridge outlived its killed broker: {:?}",
        family
            .iter()
            .filter(|p| common::alive(**p))
            .collect::<Vec<_>>()
    );
}

#[test]
fn one_command_goes_back_to_a_bridge_per_workspace_and_forth() {
    let (session, project) = session_and_project("front-back-and-forth");
    let broker = BrokerEnv::new(&project);
    let say = |word: &str| {
        let mut command =
            std::process::Command::new(common::installed().join("bin/rust-ide-broker"));
        broker.apply_to(&mut command);
        // the mark decides, not a setting this run of the proofs was given
        command.env_remove("RUST_IDE_BROKER_SHARED");
        command.args(["--share", word]).status().expect("said")
    };
    let mut started = broker.front();
    started.env_remove("RUST_IDE_BROKER_SHARED");
    let (mut front, _) = common::Mcp::start(started, &session);
    for (word, shared) in [("off", false), ("on", true)] {
        assert!(say(word).success());
        hover_until_answered(&mut front, &project);
        let status = broker.status();
        assert_eq!(status["shared"], shared, "after --share {word}: {status}");
        assert_eq!(status["bridges"][0]["worktrees"].is_array(), shared);
    }
    assert!(
        !say("maybe").success(),
        "a word it does not know is refused"
    );
}
