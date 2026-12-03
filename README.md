---
what: one composed Rust IDE for people and agents - Zed (through our rhizcut), rust-analyzer and the bridges, declared once
kept by: rust-ide-one-builder (another session sends it the change)
records in: this repository's tad base (knowledge-base/, through ikb)
branches: ROLE/WHAT, one change each, deleted when it lands; main the only lasting one
---

# rust-ide-one

One Rust IDE that agents and people both use: the editor, the language server underneath and the bridges an
agent works through, composed and declared in one place, so what an agent sees and what a person sees cannot
drift. The decisions that shaped it, with what was rejected, its research, its backlog and the author's words
that led to them are this repository's tad base; ask it (`tad q about`), never read `data/`.

## Map

- `flake.nix`, `flake.lock` - the pin (flake.lock owns every version) and what is built from it: `rust-analyzer` (the wrapper reading `settings/`), `bridge`, `zed-settings`, `composition`; `nix run .#install` builds it into the gc root named by `install-root` (`~/.local/share/rust-ide-one/current`), no root needed
- `settings/` - `rust-analyzer.toml`, the one set of rust-analyzer settings; no client sends options
- `.claude-plugin/`, `.mcp.json`, `.lsp.json`, `bin/` - the Claude Code plugin (`/plugin marketplace add grenudi/rust-ide-one`): server `rust` for renames, references and diagnostics, and rust-analyzer for Claude Code's LSP tool; its launchers only exec what is installed
- `skills/` - what agents are told (rename through the bridge; the indexing fallback, marked a workaround)
- `tests/`, `Cargo.toml` - the composition's proofs, in Rust: `nix run .#install`, then `cargo test` (no-client-options, one-settings, installed-is-main, plugin-starts, bridge-ends, rename-after-edit)

- `DESIGN.md` - the design for people, rendered from the base's rows by `tad q design` (`make render`); change the rows, never the page
- `knowledge-base/` - the tad base: its tables, data, records, queries, pages, research and tools ([its README](knowledge-base/README.md)); `tad.toml` names it, `idealkb.toml` pins the idealkb release it follows
- `.github/` - CI: `make verify` and the licence check
- `LICENSE`, `REUSE.toml` - 0BSD for everything written here; what comes from Zed stays GPL/AGPL in grenudi/zed

Never at the top: worktrees, build output, logs or notes - they live in the worktree home, `$AGENT_BUILD` and
the research folders.
