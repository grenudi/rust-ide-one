---
name: rust-ide
description: Rename, find references and read diagnostics in Rust (and read the compiler's or linter's view of TOML, Nix, JSON, YAML, Markdown, shell and Makefile files) through the language servers, not grep and sed; open a Zed window for what you work on and close it when done. Use before renaming a symbol, when a name is not unique as text, when you need a file's diagnostics without a cargo run, or when you open Zed.
---

# The IDE for an agent

This plugin gives your session the language servers through one MCP server (`rust`) and the LSP tool. The
server answers at once and starts nothing itself: a tool call goes to the bridge broker, which owns every bridge
on the machine under one memory budget. The file a call names decides the server (the one table,
settings/languages.json, is also what Zed's settings are composed from): Rust files rust-analyzer, `.toml` tombi,
`.nix` nil, JSON and YAML their servers, Markdown marksman, shell bash-language-server with shellcheck, a Makefile
checkmake (diagnostics only). A bridge is shared by every session working in the same project and ends after it has
been idle; one in use is never ended for another. A session that touches none costs a few MB. A call that names no
file (references, definition by symbol name) goes to the Rust project last worked in.

- **Rename a symbol with the bridge's `rename_symbol`**, not sed. It renames exactly the uses of that symbol. Read the
  diff after, then `cargo check`.
- **Find references with the bridge or the LSP tool, and read diagnostics with the bridge's `diagnostics` tool**, before a
  text search.
- cargo stays the build and the tests.
- If the broker answers that the machine's budget is used by bridges in use, wait and ask again; it says so in words.

## A Zed window for your work

Open it so that it asks nothing and takes nothing: `rust-ide-zed --trust --background PATH` (PATH is a folder or one
file; exactly that is trusted, never its parents; the window opens behind the one the author works in). It is a window
of your run: it is recorded under your session. **Close it when you are done with it, and at the end of your run:**
`rust-ide-zed --close-mine` closes every window your run opened and none other (not the author's, not another run's).
`rust-ide-zed --windows` lists what runs left open. A window the author should keep is handed to him by name in your
report, not left behind.

## Workaround, until the bridge answers readiness itself (item rust-ide-bridge-gaps)

While rust-analyzer loads the workspace, the bridge answers "No references found" or "content modified" and
nothing marks it as not ready yet. Ask again after a few seconds, up to about five minutes for a large
workspace. If it still gives no answer, or the bridge is down, fall back to `cargo check` for errors and to a
text search on a name written qualified - and say in your report that you did, and why.

## Limits

One rust-analyzer takes about 1.6-1.7 GB (measured 2026-12-02, research rust-ide-rename-measured); the broker's budget
is 8 GiB for all bridges together (limit bridge-memory), and what each held is in its log
(`~/.local/state/rust-ide-one/bridge-memory.jsonl`; `rust-ide-broker --status` shows what it holds now).
