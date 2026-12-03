---
name: rust-ide
description: Rename, find references and read diagnostics in Rust through rust-analyzer, not grep and sed. Use before renaming a Rust symbol, when a name is not unique as text, or when you need the compiler's view of a file without a cargo run.
---

# Rust through the IDE

This plugin gives your session a bridge to rust-analyzer (MCP server `rust`) and rust-analyzer for Claude Code's LSP tool. The server answers at once and starts a bridge only for the Rust project a call's file path lies in (rename_symbol, hover, diagnostics and edit_file take one), the worktree you work in included, and stops it after 20 idle minutes; a call that gives only a symbol name (references, definition) goes to the project last worked in. A session that never touches Rust starts no rust-analyzer. Both start the same installed rust-analyzer, which reads one settings
file; the tools the bridge offers are what its `tools/list` answers.

- **Rename a Rust symbol with the bridge's `rename_symbol`**, not sed. It renames exactly the uses of that
  symbol (where a name is written the same for two things, text finds more hits than there are uses). Read the
  diff after, then `cargo check`.
- **Find references with the bridge or the LSP tool, and read diagnostics with the bridge's `diagnostics` tool**, before a text search.
- cargo stays the build and the tests.

## Workaround, until the bridge answers readiness itself (item rust-ide-bridge-gaps)

While rust-analyzer loads the workspace, the bridge answers "No references found" or "content modified" and
nothing marks it as not ready yet. Ask again after a few seconds, up to about five minutes for a large
workspace. If it still gives no answer, or the bridge is down, fall back to `cargo check` for errors and to a
text search on a name written qualified - and say in your report that you did, and why.

## Limits

One bridge and its rust-analyzer take about 1.6-1.7 GB (measured 2026-12-02, research
rust-ide-rename-measured); how many may run at once is orchestration's number, not yours. With the carried exit patch (PR #140) the bridge ends when
your session ends; without it, it would linger.
