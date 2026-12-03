<!-- Generated from data/ by tad. Do not edit by hand. -->

# Parts

<a id="rust-analyzer"></a>
### rust-analyzer, the engine

Pos
: 1

Nature
: runs

What
: The language server that knows Rust's names, types and references in a workspace; the one engine the author's window and every agent ask

About
: language-server


<a id="ra-settings"></a>
### rust-analyzer's settings

Pos
: 2

Nature
: at-rest

What
: The one set of rust-analyzer settings (check command, features, cargo options) every client's rust-analyzer runs with

About
: language-server


<a id="flake"></a>
### The flake (pins and builds)

Pos
: 3

Nature
: at-rest

What
: flake.nix and flake.lock in grenudi/rust-ide-one: which nixpkgs, hence which rust-analyzer, bridge and Zed, and how each is built; the one owner of every version in the composition

About
: composition


<a id="built-composition"></a>
### The built composition on a machine

Pos
: 4

Nature
: place

What
: The composition built by nix and held by a gc root at one declared place per user: the binaries every session and the author's window start, never built at a session's start

About
: composition


<a id="bridge"></a>
### The agent bridge

Pos
: 5

Nature
: runs

What
: mcp-language-server started with the built rust-analyzer for one worktree: rename, references, definition, hover, diagnostics as MCP tools for one agent session

About
: agent-bridge


<a id="plugin"></a>
### The Claude Code plugin

Pos
: 6

Nature
: at-rest

What
: What an agent installs once: its .mcp.json starts the bridge for the session's project through one launcher, and lspServers gives Claude Code's LSP tool the same rust-analyzer

About
: agent-bridge


<a id="claude-lsp-tool"></a>
### Claude Code's LSP tool

Pos
: 7

Nature
: runs

What
: Claude Code's own language-server client: definition, references, hover, symbols and diagnostics after each edit, read-only - no rename

About
: agent-bridge


<a id="agent-session"></a>
### An agent's session

Pos
: 8

Nature
: actor

What
: A Claude Code session working in one worktree: it starts the bridge, asks it, and its end is the bridge's end

About
: agent-bridge


<a id="target-dir"></a>
### A worktree's build folder

Pos
: 9

Nature
: place

What
: The cargo target directory rust-analyzer's checks build into for one worktree; two bridges on one failed, so one per worktree

About
: agent-bridge


<a id="toolchain"></a>
### The Rust toolchain

Pos
: 10

Nature
: at-rest

What
: cargo, rustc and rust-src that rust-analyzer runs checks and expands macros with: the project's own (rust-toolchain.toml or the host's rustup), not the composition's

About
: language-server


<a id="zed-remote-server"></a>
### Zed's remote server on the lab

Pos
: 12

Nature
: runs

What
: The headless half of Zed that runs on the lab for a remote project: it starts rust-analyzer, terminals and tasks there

About
: editor


<a id="author"></a>
### The author

Pos
: 13

Nature
: actor

What
: The person the IDE is for: he works in Zed and reviews what agents did

About
: composition


<a id="pin-move"></a>
### A pin move

Pos
: 14

Nature
: arrives

What
: A new nixpkgs (and so rust-analyzer, bridge, Zed) arriving: a branch from nix flake update that lands only when the proofs pass on it

About
: composition


<a id="zed"></a>
### Zed, the author's window

Pos
: 11

Nature
: runs

What
: The editor the author reads, edits and watches agents' work in: on the lab machine itself today (installed by the composition, rust-ide-zed), or as a window on another machine over SSH with Zed's remote server on the lab; either way it starts the composition's rust-analyzer

About
: editor
