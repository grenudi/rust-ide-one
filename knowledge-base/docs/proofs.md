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
: passing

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


<a id="toml-schema-error"></a>
### toml-schema-error

Proves
: A TOML part of osfact with a misspelled key gets the owner's schema error through the front, in real time

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/languages.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03


<a id="nix-diagnostics"></a>
### nix-diagnostics

Proves
: A Nix file gets nil's diagnostics through the front

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/languages.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03


<a id="kinds-served-lazily"></a>
### kinds-served-lazily

Proves
: Markdown, shell, JSON, YAML and Make are served (Make linted) through the front, each kind starting its own server for its project only when touched

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/languages.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03


<a id="language-table-one-owner"></a>
### language-table-one-owner

Proves
: Zed's settings and the plugin's .lsp.json come from the one language table: every server's installed wrapper in Zed, the .lsp.json equal to its rendering

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/languages.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-lazy-per-call

Day
: 2026-12-03


<a id="broker-shares-per-project"></a>
### broker-shares-per-project

Proves
: Two sessions asking for one project share one bridge (the broker owns it), and a bridge outlives the session that asked until it is idle

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs and src/broker.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-budget

Day
: 2026-12-03


<a id="broker-budget"></a>
### broker-budget

Proves
: The machine-wide budget ends the bridge idle longest to start another, never one in use

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs and src/broker.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-budget

Day
: 2026-12-03


<a id="broker-measure"></a>
### broker-measure

Proves
: The broker records each bridge's memory by server and keeps its status (budget, used, bridges) for the patrol

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs and src/broker.rs, Rust

State
: passing

Backlog
: rust-ide-bridge-budget

Day
: 2026-12-03


<a id="window-owners"></a>
### window-owners

Proves
: Two runs open two windows (--new), each is listed with its owner, a stranger's --close-mine closes none, each run closes only its own (by hand on the lab 2026-12-03; the scripts, parsing, record and arguments by unit proofs)

Part
: zed

Stage
: session

Lives
: grenudi/rust-ide-one src/desktop.rs, src/owners.rs, src/launch.rs (unit); the live sequence by hand, backlog rust-ide-live-zed-under-cargo-test

State
: passing

Backlog
: rust-ide-windows-owned

Day
: 2026-12-03


<a id="broker-one-socket-owner"></a>
### broker-one-socket-owner

Proves
: Two brokers started together leave one owner of the socket; a stale socket file is replaced; a silent client blocks nobody and is closed; the status answers while a bridge starts; a killed broker leaves no bridge

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/front.rs

State
: passing

Day
: 2026-12-03


<a id="zed-installs-grammar-extensions"></a>
### zed-installs-grammar-extensions

Proves
: Every kind of the language table names a Zed extension or is built into Zed, and the installed settings have Zed install each extension, so it suggests none

Part
: zed

Stage
: installed

Lives
: grenudi/rust-ide-one tests/languages.rs, src/languages.rs (unit)

State
: passing

Backlog
: rust-ide-zed-extensions-declared

Day
: 2026-12-03


<a id="settings-one-owner"></a>
### settings-one-owner

Proves
: The composition writes only Zed's global layer (with a header that says whose it is); a launch leaves his settings.json byte for byte; the old whole-file copies are moved out once, his keys and comments kept; --settings shows his overrides and own keys; --promote refuses a declared key

Part
: zed

Stage
: installed

Lives
: grenudi/rust-ide-one tests/settings_owner.rs, src/author_settings.rs (unit)

State
: passing

Backlog
: rust-ide-settings-one-owner

Day
: 2026-12-03


<a id="kernel-c-references-rename"></a>
### kernel-c-references-rename

Proves
: On a walleye kernel worktree built for drivers/soc/qcom and drivers/clk/qcom: references of qcom_cc_really_probe through the front find all 100 files that use it, a rename across them lands in all, and the renamed tree builds; nothing starts in a session that touches no C

Part
: zed

Stage
: session

Lives
: grenudi/rust-ide-one tests/kernel.rs (ignored: needs RUST_IDE_KERNEL_WORKTREE and RUST_IDE_KERNEL_OBJTREE)

State
: passing

Backlog
: rust-ide-c-kernel

Day
: 2026-12-03


<a id="kernel-dts-kconfig"></a>
### kernel-dts-kconfig

Proves
: A devicetree label resolves to its node (a rename from &label changes the node's label in the included file); a Kconfig symbol resolves to its definition; each by the front, one server of the kind touched, none before

Part
: zed

Stage
: installed

Lives
: grenudi/rust-ide-one tests/kernel.rs

State
: passing

Backlog
: rust-ide-c-kernel

Day
: 2026-12-03


<a id="compdb-from-kbuild-records"></a>
### compdb-from-kbuild-records

Proves
: A compile record of kbuild (captured from a walleye build) becomes an entry with the command and the source; archives and links are not; what kbuild chains after the compile is cut

Part
: zed

Stage
: source

Lives
: grenudi/rust-ide-one src/compdb.rs (unit)

State
: passing

Backlog
: rust-ide-c-kernel

Day
: 2026-12-03


<a id="kernel-checks-table-declares"></a>
### kernel-checks-table-declares

Proves
: the table declares checkpatch with a diff scope and its library returns only the new problem, numbered in the new file

Part
: bridge

Stage
: source

Lives
: grenudi/rust-ide-one tests/kernel_checks.rs

State
: not-written

Backlog
: kernel-checks-in-the-table

Day
: 2026-12-03


<a id="kernel-front-answers-checkpatch"></a>
### kernel-front-answers-checkpatch

Proves
: the front's diagnostics for a kernel file returns clangd's and checkpatch's findings, each named by its tool

Part
: bridge

Stage
: source

Lives
: grenudi/rust-ide-one tests/kernel_checks.rs

State
: not-written

Backlog
: kernel-checkpatch-on-the-diff

Day
: 2026-12-03


<a id="arch-package-declares-its-needs"></a>
### arch-package-declares-its-needs

Proves
: Every server and lint of the language table names its Arch package, the package's .SRCINFO depends on each, and conveyor.toml builds packaging/arch/PKGBUILD

Part
: built-composition

Stage
: source

Lives
: grenudi/rust-ide-one tests/arch_package.rs

State
: failing

Backlog
: rust-ide-arch-package

Day
: 2026-12-07


<a id="references-in-fresh-worktrees"></a>
### references-in-fresh-worktrees

Proves
: The first call by name in a fresh worktree of a repository with no Cargo.toml at its root is answered from every workspace that holds the name; a call follows its caller out of a deleted worktree; one made while the workspace loads waits

Part
: bridge

Stage
: installed

Lives
: grenudi/rust-ide-one tests/by_name.rs

State
: passing

Backlog
: references-in-fresh-worktrees

Day
: 2026-12-24


<a id="servers-below-the-desk"></a>
### servers-below-the-desk

Proves
: A program started below the desk, and all it starts, has nice 19, idle I/O and two cargo jobs, and its pid is the child's; so has every process of a bridge

Part
: bridge

Stage
: installed

Lives
: grenudi/rust-ide-one src/proc.rs, tests/front.rs the_brokers_end_ends_every_bridge

State
: passing

Backlog
: servers-below-the-desk

Day
: 2026-12-24


<a id="one-server-per-repository"></a>
### one-server-per-repository

Proves
: Worktrees of one repository in one rust-analyzer: each answered from its own files, an edit just made included; a broken manifest or source changes nothing for another and keeps none out; a killed server is not ready for who waits, and the next question starts another; a worktree that is gone leaves

Part
: bridge

Stage
: running

Lives
: grenudi/rust-ide-one tests/shared_server.rs

State
: passing

Backlog
: one-server-per-repository

Day
: 2026-12-24


<a id="build-folder-begins-from-siblings"></a>
### build-folder-begins-from-siblings

Proves
: With real cargo, a broken worktree whose build folder begins from a sound one's is told its own error, with a target set, a machine-wide build-dir, a path crate only the sibling uses, a fork by path in the sibling and eight starts at once; a macro that keeps its build script's path is built anew; no third-party crate is compiled again

Part
: target-dir

Stage
: running

Lives
: grenudi/rust-ide-one tests/builds.rs

State
: passing

Backlog
: references-in-fresh-worktrees

Day
: 2026-12-24
