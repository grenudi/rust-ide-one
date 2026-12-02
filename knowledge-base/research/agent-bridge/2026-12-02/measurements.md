# The rename measured, 2026-12-02

The material behind research rows how-agents-write-rust-now and rust-ide-rename-measured: what was run on the
lab machine (grig) and what it counted. Nothing here was landed in lab-tools; the worktrees were throwaway.

## How agents write Rust now

The last 400 transcripts under ~/.claude/projects, every tool call classified with jq:

| what | calls |
|---|---|
| Edit/Write on a .rs file | 287 |
| `sed -i` on a .rs file | 447 |
| cargo check/build/clippy/test/nextest | 1075 |
| grep/rg over Rust | 1505 |
| Grep tool | 2 |
| ast-grep | 1 |
| a language-server tool | 0 |

## rust-analyzer

`nix-build -E 'let pkgs = import ./nixpkgs.nix; in pkgs.rust-analyzer'` in lab-tools (its own pin, nixos-26.05):
rust-analyzer 2026-06-01, a store path, no root. `rust-analyzer analysis-stats .` on lab-tools under
`systemd-run --user --wait`: 32.7 s, 58.3 s CPU, 2.8 GB peak; 167 crates, 76,964 workspace lines, 2.84 M
dependency lines; database loaded 6.3 s, item trees 6.1 s, inference 9.8 s.

## The bridge

mcp-language-server v0.1.1 (`go install`, user GOPATH). A one-off shell glue in the scratch folder (not landed)
sent MCP initialize and `tools/call rename_symbol`, asking again while rust-analyzer answered "No references
found" or "content modified". Under `systemd-run --user --wait`: 10.7 s and 1.6 GB peak for install::read
(asked twice), 6.7 s and 1.7 GB for destination() (asked once). A first try of destination() while a second
bridge used the same CARGO_TARGET_DIR failed (rust-analyzer exited 1).

## The pair

Task, to a sonnet subagent in a fresh lab-tools worktree at origin/main 80532f58: rename osfact's
`install::read` (osfact/src/install.rs:327) to `read_plan`, tests included, other `read`s untouched, done when
`cargo check -p osfact --all-targets` passes. B was told to use the rename command instead of editing.

| | tokens | tool calls | wall | result |
|---|---|---|---|---|
| A: grep, sed, Edit | 60,960 | 4 | 12.9 s | 9 files, 36 lines; right; also two prose mentions |
| B: rust-analyzer's rename | 58,784 | 2 | 20.1 s | 9 files, 35 lines; right; the same diff as rust-analyzer's own |

The only differences between A and B: A also changed `install::read` in a doc comment (pack.rs:202) and in two
expect() messages (pack_walleye.rs:213, 309). A's text pattern was exact because every call is written
`install::read`. The ambiguous case, rust-analyzer only: the method `destination()` (install.rs:110) is 20
whole-word hits in 6 files and 4 occurrences in 2 files to rust-analyzer; renamed to ssh_destination, cargo
check passes.

## The test

tests/ide_rename.rs, run with RUST_IDE pointing at a stand-in composition whose .mcp.json declares the bridge
above as server `rust`: passes in 4.9 s; with no composition it fails naming the missing .mcp.json. Ignored in
the suite until the composition exists.
