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

## Install on Arch

On Arch, CachyOS, Manjaro and the like, rust-ide-one is a pacman package from the shared signed repository
[grenudi] (grenudi/arch-repository): Arch's own zed, rust-analyzer and language servers are its depends, and the five
Arch lacks (nil, dts-lsp, kconfig-lsp, checkmake and the patched mcp-language-server) come from [grenudi] too. Trust
the key once, add the section and install (these lines are `packaging/test/install.sh`, which the package's proof
runs as they are):

<!-- snippet:install -->
```sh
curl -fsSL https://grenudi.github.io/arch-repository/key.asc -o /tmp/grenudi-repo.asc
sudo pacman-key --add /tmp/grenudi-repo.asc
sudo pacman-key --lsign-key 9D20247C632A47A6AEEA6753C388B6405FCCD5BE
printf '\n[grenudi]\nServer = https://grenudi.github.io/arch-repository/$arch\nSigLevel = Required\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu rust-ide-one
```

Then `rust-ide-zed PROJECT`. `pacman -Syu` keeps it current with the rest of the system and `sudo pacman -R
rust-ide-one` takes away everything it placed (all under /usr); Zed's data folder it made for you,
`~/.local/share/rust-ide-one`, stays yours.

## Map

- `flake.nix`, `flake.lock` - the pin (flake.lock owns every version) and what is built from it: `rust-analyzer` (the wrapper reading `settings/`), `bridge`, `zed-settings`, `composition`; `nix run .#install` builds it into the gc root named by `plugin/install-root` (`~/.local/share/rust-ide-one/current`), no root needed
- `settings/` - `rust-analyzer.toml`, the one set of rust-analyzer settings; no client sends options; `zed.json` (Zed's own settings) and `host-gpu.json` (the host's Vulkan driver, which Zed draws with)
- Zed: `rust-ide-zed PROJECT` (linked into `~/.local/bin` by `nix run .#install`) runs Zed from the composition on this machine, with the composition's settings in a data folder of its own; remote development stays supported - the flake's `zed-settings` are the lab-side host settings for a remote server (in the gc root, but not written to the lab user's Zed config)
- `src/` - three Rust programs: `rust-ide-zed` (the launcher), `rust-ide-front` (the lazy MCP server each session's plugin starts: it answers at once and starts nothing itself) and `rust-ide-broker` (the one owner of every bridge on the machine: a bridge per project and server, shared by the sessions, under one memory budget, the one idle longest ended first; it records each bridge's memory to `~/.local/state/rust-ide-one/bridge-memory.jsonl` and what it holds to `bridges.json`)
- `settings/languages.json` - the one table of file kinds (Rust, TOML, Nix, JSON, YAML, Markdown, shell, Makefile): which server answers, its estimate of memory; Zed's settings, the front and the plugin's `.lsp.json` are all made from it
- Agents show the author a folder with `rust-ide-zed --trust --background FOLDER`: that one folder is trusted (no popup), and the window does not take his keyboard focus (a desktop adapter, `src/desktop.rs`, `settings/desktop.json`; KDE today); a run's window is its own and `rust-ide-zed --close-mine` closes the caller's windows and no others (`--windows` lists what runs left; `src/owners.rs`)
- `.claude-plugin/marketplace.json` and `plugin/` (`.claude-plugin/plugin.json`, `.mcp.json`, `.lsp.json`, `bin/`, `skills/`, `install-root`) - the Claude Code plugin (`/plugin marketplace add grenudi/rust-ide-one`): server `rust` for renames, references and diagnostics, and rust-analyzer for Claude Code's LSP tool; its launchers only exec what is installed
- `tests/`, `Cargo.toml` - the composition's proofs, in Rust: `nix run .#install`, then `cargo test` (no-client-options, one-settings, installed-is-main, plugin-starts, bridge-ends, rename-after-edit)

- `DESIGN.md` - the design for people, rendered from the base's rows by `tad q design` (`make render`); change the rows, never the page
- `FEATURES.md` - what makes it a proper IDE against Visual Studio for C#: the features table, the languages, schemas, scale, fonts and agents, rendered by `tad q features-doc` (`make render`); change the rows, never the page
- `THREADS.md` - the design of agents as threads in one warm Zed per project, for the author's review, rendered by `tad q threads-doc` (`make render`); change the rows, never the page
- `ARCH.md` - rust-ide-one as an Arch package and the one shared repository [grenudi]: the decisions and the work, rendered by `tad q arch-doc` (`make render`); change the rows, never the page
- `KERNEL.md` - the kernel toolset for agents and the IDE: where each kernel tool goes, for the author's review, rendered by `tad q kernel-doc` (`make render`); change the rows, never the page
- `knowledge-base/` - the tad base: its tables, data, records, queries, pages, research and tools ([its README](knowledge-base/README.md)); `tad.toml` names it, `idealkb.toml` pins the idealkb release it follows
- `.github/` - CI: `make verify` and the licence check
- `LICENSE`, `REUSE.toml` - 0BSD for everything written here; what comes from Zed stays GPL/AGPL in grenudi/zed

Never at the top: worktrees, build output, logs or notes - they live in the worktree home, `$AGENT_BUILD` and
the research folders.
