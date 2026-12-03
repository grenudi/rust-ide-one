<!-- Generated from data/ by tad. Do not edit by hand. -->

# Limits

<a id="bridge-lifetime"></a>
### bridge-lifetime

Part
: bridge

Finite
: A bridge process and its rust-analyzer, one per working session

Owner
: The agent session that started it

Ends
: When the session's input to it closes - the carried patch (PR #140) makes it exit then

Measure
: Bridges whose parent session is gone, counted from the process table

Known
: A bridge stayed after its input closed

Day
: 2026-12-02

Source
: rust-ide-rename-measured


<a id="target-dirs"></a>
### target-dirs

Part
: target-dir

Finite
: Disk: one cargo build folder per worktree

Owner
: The worktree's session; the place is the build home ideal-agent declares

Ends
: With its worktree - by whoever removes the worktree (question target-dir-ends)

Measure
: Size of the build home per worktree, and folders whose worktree is gone


<a id="gc-root"></a>
### gc-root

Part
: built-composition

Finite
: Nix store space held by the gc root; each pin move adds a closure

Owner
: The install app on that machine (one gc root per user)

Ends
: Replaced at each pin move; the old closure freed at the lab keeper's next garbage collection

Measure
: nix path-info -S of the gc root's closure


<a id="start-timeout"></a>
### start-timeout

Part
: plugin

Finite
: Time: Claude Code waits 30 s by default (MCP_TIMEOUT) for an MCP server to start

Owner
: Claude Code owns the limit; the composition keeps under it by never building at start

Ends
: -

Measure
: Proof plugin-starts: time from launch to the bridge's answer to initialize, from the installed build

Known
: 6.6 s for the whole rename test, warm

Day
: 2026-12-02

Source
: rust-ide-composition-looked-around


<a id="zed-servers"></a>
### zed-servers

Part
: zed-remote-server

Finite
: Disk: one Zed remote server per client version, in the lab user's ~/.zed_server

Owner
: Nobody yet: Zed adds them and removes none

Ends
: Not known yet - a limit nobody owns

Measure
: Size and count of ~/.zed_server's servers


<a id="pin-move-branch"></a>
### pin-move-branch

Part
: pin-move

Finite
: A branch from nix flake update

Owner
: rust-ide-one-builder

Ends
: Lands when the proofs pass on it; else closed within a week, its failing proof recorded

Measure
: Open pin-move branches older than a week (gh pr list)


<a id="bridge-memory"></a>
### bridge-memory

Part
: bridge

Finite
: Memory: every bridge with its server, on the lab's 31 GB (and 31 GB of zram) shared with the lanes' builds; systemd-oomd ends the whole app's cgroup past 90 percent

Owner
: The bridge broker (src/broker.rs): one machine-wide budget, RUST_IDE_BROKER_MEMORY_MIB (8192 MiB by default; the lab keeper's number to set, with the author's word)

Ends
: Each bridge: after 20 idle minutes, or when the budget needs its room (the idle longest first), or with the broker; the broker after 5 minutes of holding nothing

Measure
: bridges.json (budget, used, each bridge's memory, idle and age, every 5 s) and rust-ide-broker --status; the memory log, a line per start, stop and the 20 s mark, with the server's name

Known
: lab-tools: rust-analyzer 1.85 GB peak, the family 1.9-2.0 GB steady and 2.9 GB proportional with clippy running; one-crate fixture 0.6 GB; the declared estimates for a bridge about to start: rust-analyzer 2000 MiB, the others 150-300

Day
: 2026-12-03

Source
: rust-ide-memory-kill-and-broker


<a id="zed-windows"></a>
### zed-windows

Part
: zed

Finite
: Zed windows open on the author's screen: one per run that opened one and did not close it

Owner
: the run that opened it (recorded in ~/.local/state/rust-ide-one/windows.json)

Ends
: its run's rust-ide-zed --close-mine, at the latest at the end of the run; the patrol shows what an ended run left (rust-ide-zed --windows)

Measure
: rust-ide-zed --windows: each open window with owner, path and age


<a id="bridge-build-folders"></a>
### bridge-build-folders

Part
: bridge

Finite
: Cargo build folders of the bridges, one per project, under ~/.cache/rust-ide-one/bridges

Owner
: the broker

Ends
: not decided yet: backlog rust-ide-bridge-build-folders-end

Measure
: du on the folder; not measured yet


<a id="zed-extension-versions"></a>
### zed-extension-versions

Part
: zed

Finite
: Zed's auto_install_extensions takes extension ids only (true or false), never a version: an extension is whatever Zed's store gives at install

Owner
: rust-ide-one builder (Zed upstream decides what the setting takes)

Ends
: when Zed's setting takes a version, or the composition ships the extensions itself (a rung-2 step, not needed now)

Measure
: the extension versions in the data folder's extensions/installed/*/extension.toml, read by hand; no check watches them yet
