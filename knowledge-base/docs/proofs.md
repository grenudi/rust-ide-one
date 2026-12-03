<!-- Generated from data/ by tad. Do not edit by hand. -->

# Proofs

<a id="ide-rename"></a>
### ide-rename

Proves
: Renaming one of two functions named read through the composition changes exactly its uses, and cargo check passes

Part
: rust-analyzer

Stage
: build

Lives
: grenudi/ideal-agent tests/ide_rename.rs (ignored; passes with RUST_IDE at the stand-in)

State
: ignored

Backlog
: rust-ide-agent-bridge

Day
: 2026-12-02


<a id="rename-after-edit"></a>
### rename-after-edit

Proves
: A file edited on disk after the bridge opened it is renamed from its new text, never corrupted (mcp-language-server PR #141)

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/, Rust

State
: passing

Backlog
: rust-ide-agent-bridge

Day
: 2026-12-03


<a id="bridge-ends"></a>
### bridge-ends

Proves
: When its input closes the bridge and its rust-analyzer exit within seconds, leaving no process

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/, Rust

State
: passing

Backlog
: rust-ide-agent-bridge

Day
: 2026-12-03


<a id="one-settings"></a>
### one-settings

Proves
: A setting with a visible effect (check.command = clippy) shows a clippy lint through each client that starts the wrapper: the bridge, Claude Code's lspServers, Zed's binary.path

Part
: ra-settings

Stage
: running

Lives
: grenudi/rust-ide-one tests/, Rust

State
: passing

Backlog
: rust-ide-repository

Day
: 2026-12-03


<a id="no-client-options"></a>
### no-client-options

Proves
: No client carries rust-analyzer options: Zed's settings and the plugin's lspServers name only the wrapper

Part
: ra-settings

Stage
: source

Lives
: grenudi/rust-ide-one tests/, Rust, reading the files the flake builds

State
: passing

Backlog
: rust-ide-repository

Day
: 2026-12-03


<a id="plugin-starts"></a>
### plugin-starts

Proves
: The plugin's launcher starts the bridge from the installed build and it answers initialize well within the start timeout, building nothing

Part
: plugin

Stage
: installed

Lives
: grenudi/rust-ide-one tests/, Rust

State
: passing

Backlog
: rust-ide-repository

Day
: 2026-12-03


<a id="installed-is-main"></a>
### installed-is-main

Proves
: The gc root holds the build of main's flake.lock: its derivation equals what nix evaluates from main

Part
: built-composition

Stage
: installed

Lives
: grenudi/rust-ide-one tests/, Rust

State
: passing

Backlog
: rust-ide-repository

Day
: 2026-12-03


<a id="author-sees-edit"></a>
### author-sees-edit

Proves
: An agent's rename on the lab appears in the author's open Zed buffer as it is made

Part
: zed

Stage
: running

Lives
: the author's eyes: he runs rust-ide-zed on a project here (or remote development later) and an agent renames in it; a witnessed step, recorded as a turn

State
: not-written

Backlog
: rust-ide-on-the-lab

Day
: 2026-12-03


<a id="bridge-memory"></a>
### bridge-memory

Proves
: A running bridge's memory is read from the process table (peak resident and proportional, per process and in all) so the limit row has data with its day

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/bridge_memory.rs, Rust (fixture; BRIDGE_MEMORY_WORKSPACE for a real workspace)

State
: passing

Backlog
: rust-ide-composition-limits

Day
: 2026-12-03


<a id="pin-timer"></a>
### pin-timer

Proves
: The composition keeps a weekly user timer for the pin move: valid units, a service that runs the installed job, linked by the install app

Part
: flake

Stage
: installed

Lives
: grenudi/rust-ide-one tests/pin_timer.rs, Rust

State
: passing

Backlog
: rust-ide-pin-timer

Day
: 2026-12-03


<a id="agent-trust"></a>
### agent-trust

Proves
: An agent trusts only its folder: one row for it in Zed's trusted_worktrees, once, his rows kept, no parent

Part
: zed

Stage
: installed

Lives
: grenudi/rust-ide-one tests/agent_trust.rs, Rust

State
: passing

Backlog
: rust-ide-agent-trust

Day
: 2026-12-03


<a id="zed-topics-name-their-reason"></a>
### zed-topics-name-their-reason

Proves
: Every topic grenudi/zed carries for us names why settings and an extension were not enough, and the upstream item it travels with

Part
: flake

Stage
: source

Lives
: grenudi/rust-ide-one tests/zed_topics.rs and src/topics.rs, Rust

State
: passing

Day
: 2026-12-03


<a id="front-starts-nothing"></a>
### front-starts-nothing

Proves
: A session in a folder with no Rust project starts no bridge and no rust-analyzer; the front answers at once

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03


<a id="front-serves-a-project"></a>
### front-serves-a-project

Proves
: A tool call that works in a project elsewhere starts a bridge for it and renames; a call by name goes to the project last worked in

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03


<a id="front-tools-are-the-bridges"></a>
### front-tools-are-the-bridges

Proves
: The front's tool list is the bridge's own answer

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03


<a id="front-ends-with-the-session"></a>
### front-ends-with-the-session

Proves
: The session's end ends every bridge and records what each held; an idle bridge is stopped

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03
