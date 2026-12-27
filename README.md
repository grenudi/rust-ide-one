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

## Moving off the nix install

Before the package, rust-ide-one was a nix flake (`nix run .#install` into a gc root); the flake is retired. A
machine that has that install keeps it until you take it away: stop its weekly pin move, remove its links and the gc
root, let nix collect it, then install the package as above. Each `rm` takes only links the install made (`-L`: a
file of your own at the same place stays).

```sh
systemctl --user disable --now rust-ide-pin-move.timer
rm -f ~/.config/systemd/user/rust-ide-pin-move.service ~/.config/systemd/user/rust-ide-pin-move.timer ~/.config/systemd/user/timers.target.wants/rust-ide-pin-move.timer
systemctl --user daemon-reload
for link in ~/.local/bin/rust-ide-zed ~/.local/share/fonts/rust-ide-one ~/.local/share/rust-ide-one/current; do [ -L "$link" ] && rm "$link"; done
rm -rf ~/.local/share/rust-ide-one/zed/gpu
nix-collect-garbage
```

`zed/gpu` held only links to the host's GPU libraries, which the nix install needed. `nix-collect-garbage` collects
every store path nothing refers to, not only rust-ide-one's. Zed's data folder, `~/.local/share/rust-ide-one/zed`,
stays: the package's `rust-ide-zed` uses the same one, so your settings and Zed's state carry over. The plugin finds
the package's front by itself.

## Map

- `packaging/arch/` - the PKGBUILD of rust-ide-one (it depends on Arch's zed, rust-analyzer and servers and owns the version) and one folder per piece Arch lacks (nil, dts-lsp, kconfig-lsp, checkmake, mcp-language-server with our patches), each released under its own tag and served by [grenudi]; `packaging/test/` the install lines and the proof that runs them; `.github/workflows/arch-*.yml` build, prove (weekly too) and release them
- `settings/` - `rust-analyzer.toml`, the one set of rust-analyzer settings, and `rust-analyzer-agents.toml`, what differs for agents' servers (no check unasked); no client sends options; `zed.json` (Zed's own settings); `rust-ide-compose` (src/compose.rs) composes them into /usr/lib/rust-ide-one at the package's build
- Zed: `rust-ide-zed PROJECT` (/usr/bin) runs Arch's zed with the composition's settings in a data folder of its own; remote development stays supported - the composed `zed-settings.json` (/usr/lib/rust-ide-one) are the lab-side host settings for a remote server, not written to the lab user's Zed config
- `src/` - three Rust programs: `rust-ide-zed` (the launcher), `rust-ide-front` (the lazy MCP server each session's plugin starts: it answers at once and starts nothing itself) and `rust-ide-broker` (the one owner of every bridge on the machine: one rust-analyzer per repository, shared by its worktrees and driven by the broker itself (src/shared.rs, lsp.rs, tools.rs; its states and who may change them: src/shared-states.md; `--share off` goes back to a bridge per workspace), and a bridge per project for the other servers, under one memory budget, the one idle longest ended first; it records each bridge's memory to `~/.local/state/rust-ide-one/bridge-memory.jsonl` and what it holds to `bridges.json`)
- `settings/languages.json` - the one table of file kinds (Rust, TOML, Nix, JSON, YAML, Markdown, shell, Makefile): which server answers, its estimate of memory; Zed's settings, the front and the plugin's `.lsp.json` are all made from it
- Agents show the author a folder with `rust-ide-zed --trust --background FOLDER`: that one folder is trusted (no popup), and the window does not take his keyboard focus (a desktop adapter, `src/desktop.rs`, `settings/desktop.json`; KDE today); a run's window is its own and `rust-ide-zed --close-mine` closes the caller's windows and no others (`--windows` lists what runs left; `src/owners.rs`)
- `.claude-plugin/marketplace.json` and `plugin/` (`.claude-plugin/plugin.json`, `.mcp.json`, `.lsp.json`, `bin/`, `skills/`) - the Claude Code plugin (`/plugin marketplace add grenudi/rust-ide-one`): server `rust` for renames, references and diagnostics, and rust-analyzer for Claude Code's LSP tool; its launchers only exec what is installed
- `tests/`, `Cargo.toml` - the composition's proofs, in Rust, run against the installed package: `cargo test` (no-client-options, one-settings, installed-is-main, plugin-starts, bridge-ends, rename-after-edit, by-name)

- `DESIGN.md` - the design for people, rendered from the base's rows by `tad q design` (`make render`); change the rows, never the page
- `FEATURES.md` - what makes it a proper IDE against Visual Studio for C#: the features table, the languages, schemas, scale, fonts and agents, rendered by `tad q features-doc` (`make render`); change the rows, never the page
- `THREADS.md` - the design of agents as threads in one warm Zed per project, for the author's review, rendered by `tad q threads-doc` (`make render`); change the rows, never the page
- `ARCH.md` - rust-ide-one as an Arch package and the one shared repository [grenudi]: the decisions and the work, rendered by `tad q arch-doc` (`make render`); change the rows, never the page
- `KERNEL.md` - the kernel toolset for agents and the IDE: where each kernel tool goes, for the author's review, rendered by `tad q kernel-doc` (`make render`); change the rows, never the page
- `knowledge-base/` - the tad base: its tables, data, records, queries, pages, research and tools ([its README](knowledge-base/README.md)); `tad.toml` names it, `idealkb.toml` pins the idealkb release it follows
- `.github/` - CI: `make verify`
- `LICENSE` - [0BSD](LICENSE) for everything written here; what comes from Zed stays GPL/AGPL in grenudi/zed

Never at the top: worktrees, build output, logs or notes - they live in the worktree home, `$AGENT_BUILD` and
the research folders.
