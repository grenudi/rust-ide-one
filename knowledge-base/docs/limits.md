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
: Memory: each bridge with its rust-analyzer, on the lab's 31 GB shared with the lanes' builds

Owner
: The composition owns the per-bridge figure; the front caps one session at 4 bridges (RUST_IDE_FRONT_MAX_BRIDGES); how many sessions run at once is orchestration's, no budget set - the author: 'we'll see in practice' (2026-12-03)

Ends
: With each bridge (idle 20 minutes, or its session)

Measure
: The front records each bridge's memory itself: a line at 20 s after start, at an idle stop and at the session's end in ~/.local/state/rust-ide-one/bridge-memory.jsonl; proof bridge-memory measures on demand

Known
: lab-tools: rust-analyzer 1.85 GB peak, the family 1.9-2.0 GB steady and 2.9 GB proportional with clippy running; one-crate fixture 0.6 GB

Day
: 2026-12-03

Source
: rust-ide-bridge-memory-measured
