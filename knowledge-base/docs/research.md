<!-- Generated from data/ by tad. Do not edit by hand. -->

# Research

<a id="rust-ide-landscape"></a>
### rust-ide-landscape

Date
: 2026-12-02

Brief
: Zed gives agents no language-server access yet (ACP PR #2154 open); Claude Code's LSP tool reads but can't rename; mcp-language-server renames; Zed collab isn't self-hostable

Question
: Which IDE base lets agents and the author work through one rust-analyzer, see each other live, and be declared in a repository?

Found
: Zed (GPL-3.0-or-later): rust-analyzer built in; remote development runs source, language servers, tasks and terminal on the lab host with the window on the author's machine; external agents (claude-agent-acp, Apache-2.0) run through ACP, whose client side offers only permission, file read/write, terminals and elicitation - no language-server access; Zed's own agent has a diagnostics tool only. The step that would let agents work through Zed's rust-analyzer is ACP PR #2154 (lsp/servers, lsp/request; open, with a Zed patch); #1292 closed. Zed's collaboration needs Postgres, LiveKit and zed.dev sign-in; its self-hosting docs were removed - not self-hostable in practice. Settings and extensions are declarative (settings.json, .zed/settings.json, auto_install_extensions, lsp.rust-analyzer). Claude Code has a read-only LSP tool (2.0.74+, plugin lspServers, rust-analyzer-lsp plugin): definition, references, hover, symbols, call hierarchy, diagnostics after each edit - no rename. Rename over MCP: mcp-language-server (Go, BSD-3) or Serena (Python, now GPL-3; Python is outside our stack, practice 21). VS Code path: VSCodium + Open VSX (rust-analyzer there, MIT/Apache), code-server/openvscode-server (MIT; `code serve-web` licence forbids hosting for others), Claude Code's extension gives getDiagnostics, MCP extensions inside VS Code expose its rename (licences vary), Open Collaboration Tools (MIT, one self-hosted container) for live shared editing - VS Code meets 'agents through the IDE' today, Zed after #2154. Presence and claims: OCT and Zed show cursors; mcp_agent_mail has advisory file leases and threads; Claude Code agent teams a shared task list with claims; none states intent (what, why, plan, expected change, needs) as the author asks.

Sources
: zed-acp-overview,acp-pr-2154-lsp-proxy,claude-agent-acp,zed-external-agents,zed-remote-development,zed-collab-readme,zed-configuring,claude-code-code-intelligence,claude-code-vs-code,mcp-language-server,serena,open-collaboration-tools,vscode-server-license,mcp-agent-mail,claude-code-agent-teams

About
: composition


<a id="rust-ide-rename-measured"></a>
### rust-ide-rename-measured

Date
: 2026-12-02

Brief
: One osfact rename, same model: by grep/sed 60,960 tokens 12.9 s, through rust-analyzer 58,784 tokens 20.1 s, both right; on an ambiguous name 20 text hits vs 4 real

Question
: What does a rename through rust-analyzer cost and gain against the grep-and-cargo loop, on a real osfact rename?

Found
: On the lab machine (12 cores, 31 GB), workspace lab-tools (77k lines, 167 crates with dependencies), no lane build running (an osfact job ran at the start; load 0.6-2.9). rust-analyzer analysis-stats of the whole workspace: 32.7 s, 58 s CPU, 2.8 GB peak. The bridge (mcp-language-server + rust-analyzer) for one rename: 6.7-10.7 s and 1.6-1.7 GB peak from a cold start. Rename osfact install::read -> read_plan (5 functions named read in the crate; 35 occurrences in 9 files), the same model (sonnet) given the same task in two fresh worktrees: A, by its own tools (grep, sed, Edit): 60,960 tokens, 4 tool calls, 12.9 s, correct, and it also changed two prose mentions; B, through rust-analyzer's rename (one command over the bridge): 58,784 tokens, 2 tool calls, 20.1 s, correct, the same diff as rust-analyzer's own rename, prose left. Both pass cargo check. Here the codebase's qualified calls (install::read everywhere) made the text pattern exact, so the IDE saved no tokens - the session's fixed start dominates both. Where a name is not unique as text the IDE is what makes it safe: the method install::...destination() is 20 text hits in 6 files (a field, strings, comments) and 4 semantic occurrences in 2 files; rust-analyzer renamed exactly those 4 (6.7 s) and cargo check passes. Bridge gaps seen: no sign of readiness (the first call answers 'No references found' or 'content modified' while rust-analyzer indexes), it does not exit when its input closes, two bridges sharing one target dir failed, and it opens every file of the workspace (LICENSE, shell) in rust-analyzer. Whether the author can watch the edits live was not measured: Zed is not installed (it needs root or a user install the Top approves) - not known yet.

Sources
: mcp-language-server

About
: agent-bridge

Material
: research/agent-bridge/2026-12-02/


<a id="rust-ide-composition-looked-around"></a>
### rust-ide-composition-looked-around

Date
: 2026-12-03

Brief
: Before building: what the composition's design rests on - measured parts solid; settings in one file, the author's Zed, memory, fallback thin

Question
: Is the research under the composition's design solid enough to build, and where is it thin?

Found
: Looked around 2026-12-03, before any build, for the design note (decision 2026-12-03-the-composition-design). What the research stands on, and where it is thin.

SOLID (measured or read from source):
- rust-analyzer's rename is right where text is not: on the ambiguous method 4 occurrences against 20 text hits, cargo check clean (rust-ide-rename-measured). The cost is 7-11 s and 1.6-1.7 GB per cold bridge, 2.8 GB peak for whole-workspace analysis of lab-tools (77k lines, 167 crates), on a 31 GB, 12-core lab.
- A stand-in composition (~/.cache/research-rust-ide: .mcp.json, rust-analyzer from a nix store path, mcp-language-server v0.1.1 built with go) passes ideal-agent's tests/ide_rename.rs.
- Nixpkgs has both rust-analyzer (2026-11-23) and mcp-language-server (0.1.1) at one revision; nix 2.35.6 is on the lab and builds as a user (the daemon is the machine's, we need no root); flakes are not on in the machine's nix.conf, so every call passes --extra-experimental-features or a user-level nix.conf turns them on.
- Zed's settings are declarative (settings.json, lsp.rust-analyzer.binary.path and initialization_options); Zed's remote development runs language servers on the host (docs, rust-ide-landscape). Claude Code plugins start an MCP server from a plugin's .mcp.json, with ${CLAUDE_PLUGIN_ROOT} and ${CLAUDE_PROJECT_DIR} placed (the test places them the same way).
- Zed gives agents no language-server access until ACP PR #2154 lands (open).

THIN (not known yet, each is a first thing the build measures or the author decides):
1. One set of rust-analyzer settings read by both. Zed hands rust-analyzer its options as initializationOptions; mcp-language-server's own source was not read for whether it sends any, and the stand-in sends none, so today the two can differ. rust-analyzer also reads a rust-analyzer.toml file (user config dir or workspace root) whatever the client; if that holds on the pinned version, one file read by the server itself is the one mechanism and no client carries options. Not tested: the design leans on it, the first test proves or drops it.
2. The author's Zed. Not installed anywhere yet; remote development needs the client on his machine and a matching remote server on the lab; whether that server can be our build (the rhizcut) and who installs it is unresearched. Whether he can watch an agent's edits land live is not measured.
3. Memory with several agents. One bridge is 1.6-1.7 GB; the bridge does not exit when its input closes (seen), so an agent session that ends can leave one behind; two bridges on one target dir failed; N worktrees means N bridges. No measure of eight at once.
4. Fallback. Measured: while rust-analyzer indexes, the first answers are "No references found" or "content modified" - not a sign of readiness. A fallback to cargo (check, or grep on a name written qualified) is designed here from that, not yet seen in an agent's own run.
5. Tokens. The text loop was as right and as cheap on a name written qualified everywhere; the IDE's gain is certainty on any name and diagnostics without a cargo run, not tokens. One rename measured on one crate; the gain over many renames is not measured.
6. Claude Code's own LSP tool (references, hover, diagnostics after each edit) was read in docs, not run against this composition.
7. (programmer review of the set-aside code) Whether ${CLAUDE_PROJECT_DIR} is expanded in a plugin .mcp.json's args is documented for hooks, not clearly for MCP servers; the proof test placed it itself. Unproven until a plugin is loaded once.
8. The first launch through `nix run` fetches nixpkgs and rust-analyzer before the server answers - it may exceed an MCP server's start timeout; the 6.6 s test figure was warm. A one-time `nix build` into the gc root is the likely cure.
9. rust-analyzer is pinned, the Rust toolchain (cargo, rustc, rust-src) is the host's: reproducible only that far.

Sources
: mcp-language-server,zed-configuring,zed-remote-development,claude-code-code-intelligence,acp-pr-2154-lsp-proxy

About
: composition


<a id="rust-ide-design-after-ways"></a>
### rust-ide-design-after-ways

Date
: 2026-12-03

Brief
: The draft redone with one-research's ways: the bridge takes no rust-analyzer settings, so one user rust-analyzer.toml is their owner; mcp-language-server unmaintained, rename unsafe

Question
: What does the composition rest on once every fact has one owner asked in a declared shape, every answer names its stage, and every limit has an owner - and where is it still thin?

Found
: Redone 2026-12-03 from the first draft (decision 2026-12-03-the-composition-design, research rust-ide-composition-looked-around, which this supersedes) with one-research's ways (ideal-agent 0.3.86: one owner per fact; ask the owner in a declared shape; an answer from the thing with its stage named; state a record, text its rendering; every limit and lifetime owned; what is known has an age and a source) and the two findings handed to the design (F4: where a thing lives is declared and asked; F10: every thing answers the same eleven questions). The draft's thin points were read from their sources (material: sources-read.md).

SETTLED BY READING (2026-12-03, high confidence unless said):
- rust-analyzer (tag 2026-11-23) reads settings from the client (initializationOptions; on didChangeConfiguration it asks workspace/configuration), from a user rust-analyzer.toml under $XDG_CONFIG_HOME/rust-analyzer/, and from workspace rust-analyzer.toml files. For global options the client beats the user file; for local options the nearest workspace file beats the client. Its effective configuration cannot be asked - only read from its log as text.
- The draft's bridge, mcp-language-server, cannot carry settings at all: it sends a fixed gopls map and answers {} (issue #41). So the only way one set of settings reaches every rust-analyzer the composition starts is a file rust-analyzer reads itself: the user rust-analyzer.toml, in a directory the composition owns and points XDG_CONFIG_HOME at - and no client may send options of its own, since a client's global options would win.
- mcp-language-server is unmaintained in practice (last commit 2025-06-03; 34 open PRs). Its lingering after its session is a known bug with an open fix (#140: exit on stdin EOF). Worse, rename can silently corrupt a file edited on disk after it was opened (#141, open) - which is how agents work.
- zeenix/rust-analyzer-mcp (Rust, MIT, maintained) refuses while rust-analyzer loads - a readiness answer from the thing - but returns rename edits without applying them (README only, medium confidence). Serena is maintained but Python and GPL (practice 21 rules it out). Claude Code's LSP tool reads (no rename) and takes initializationOptions and settings in lspServers.
- Claude Code expands ${CLAUDE_PROJECT_DIR} in a plugin MCP server's command, args and env (the draft's thin point 7 closes); MCP_TIMEOUT is 30 s by default, so a server that builds at start can miss it (thin point 8: build at install, never at start).
- Zed's remote server must match the client's exact version; the host's ~/.config/zed/settings.json wins over the client's, and lsp.rust-analyzer.binary.path resolves on the host. Until our rhizcut builds both halves from one tag, Zed fetches its own matching server and the composition owns only the host's settings.
- ACP #2154 is an open draft RFD with no reviews (2026-11-18); claude-agent-acp has no lsp calls: agents cannot use Zed's rust-analyzer for some time.

STILL THIN (each a question row with how to settle it): which rust-analyzer options the TOML file supports; whether Zed itself sends rust-analyzer options a user file would lose to; how rust-analyzer treats the bridge's gopls keys; memory with several bridges at once; whether rust-analyzer-mcp is the better bridge; whether the author can watch agents' edits live; who removes a worktree's build folder and Zed's old remote servers; the pinned rust-analyzer against each project's own toolchain; the author's machine. The measured figures (1.6-1.7 GB per bridge, 6.6-10.7 s, 20 text hits against 4) are one rename on one crate on 2026-12-02 (rust-ide-rename-measured).

Sources
: rust-analyzer-config-rs,rust-analyzer-book-configuration,mcp-language-server,mcp-language-server-issue-41,mcp-language-server-pr-140,mcp-language-server-pr-141,serena,rust-analyzer-mcp,claude-code-plugins-reference,claude-code-mcp,claude-code-code-intelligence,zed-remote-development,acp-pr-2154-lsp-proxy,claude-agent-acp

About
: composition

Material
: research/composition/2026-12-03/

Supersedes
: rust-ide-composition-looked-around


<a id="rust-ide-repository-built"></a>
### rust-ide-repository-built

Date
: 2026-12-03

Brief
: The composition built and installed as a user: patched bridge, settings file reaching every client (clippy through three), plugin start in 1 s; rust-analyzer warns on the file

Question
: Does the designed composition build, install without root, and show one settings file through every client?

Found
: Built 2026-12-03 from DESIGN.md (rust-ide-repository). Measured on the lab, nixpkgs-unstable pinned by flake.lock:
- The flake builds the wrapper, the bridge with PR #140 and #141 applied (both patches applied cleanly to 0.1.1), zed-settings and the composition; `nix run .#install` put it in the gc root at ~/.local/share/rust-ide-one/current as a user, no root.
- one-settings: with settings/rust-analyzer.toml (check.command = clippy) a clippy lint (ptr_arg) appears through Zed's binary.path, the plugin's .lsp.json launcher and the bridge's diagnostics tool (251 s for the four tests, one rust-analyzer each); the same rust-analyzer without the file reports none in 90 s (the control), so the lint is the file's doing. Answers question ra-toml-options for check.command: supported.
- rust-analyzer shows window/showMessage "invalid config value: check/command: unexpected field" at start although the option takes effect: it validates the user file against its global level too. Zed would show that message to the author at each start - not known yet how visibly; recorded, not hidden.
- Clippy's diagnostic code is "ptr_arg" with a clippy codeDescription, not "clippy::ptr_arg", over plain LSP; the bridge's text carries "clippy::ptr_arg".
- plugin-starts: the launcher answered MCP initialize in 1.04 s from the installed build, with a `nix` trap on PATH never called.
- installed-is-main: the gc root's derivation equals nix eval of .#composition.drvPath.
- Not done here and not known yet: ${CLAUDE_PROJECT_DIR} in a plugin's MCP environment (the launcher falls back to the server's working directory); the plugin loaded by a real Claude Code session; questions lsp-tool-run, gopls-keys, zed-sends-options, toolchain-skew.

Sources
: mcp-language-server

About
: composition


<a id="rust-ide-agent-bridge-built"></a>
### rust-ide-agent-bridge-built

Date
: 2026-12-03

Brief
: The patched bridge ends with its session and renames from fresh text (each against an unpatched control); references by name fails where position works

Question
: Do the carried patches do what the design says, and do agents' tools work through the composition?

Found
: Built 2026-12-03 (rust-ide-agent-bridge), on the lab, against the installed composition:
- bridge-ends: with the carried PR #140 the bridge and its rust-analyzer are gone within 15 s of its input closing; the control (the same bridge without the patch, nixpkgs' build) is still running - the lingering seen 2026-12-02 is reproduced, so the proof can fail. The control fails the day upstream merges #140, which says to drop the patch.
- rename-after-edit: a file edited on disk after the bridge opened it (hover) is renamed from its new text with the patch; the control without PR #141 refuses ("No references found at position", the file left as edited) - the stale buffer, pinned exactly so the control fails only when the bug is gone.
- ideal-agent's tests/ide_rename.rs with RUST_IDE at this checkout: passes (5.1 s). Its ignore is ideal-agent's to take away - not done from here.
- The bridge's `references` tool answered "No references found for symbol: alpha" for minutes on a tiny crate where hover and rename_symbol at a position worked: it asks by symbol name through workspace symbols. Agents should ask by position (hover, definition, rename_symbol); not known yet whether it is rust-analyzer's workspace-symbol indexing or the bridge.
- The launchers give each worktree its own cargo build folder in the build home (AGENT_BUILD), keyed by its whole path, one for the bridge and one for Claude Code's LSP tool; the proofs pass with that. Whether Claude Code passes AGENT_BUILD to an MCP server's environment is not known yet (falls back to TMPDIR, then /tmp); no proof checks the launchers' build folder yet, and folders of finished runs are removed by nobody (limit target-dir-ends).
- The plugin has a skill (skills/rust-ide) telling agents to rename and ask through the bridge, the indexing fallback marked a workaround with its item (rust-ide-bridge-gaps), and the memory figure with its day.
- Not done: lsp-tool-run (Claude Code's LSP tool against this composition in a real session), CLAUDE_PROJECT_DIR in a plugin's MCP environment, CI running the proofs (they need the install; no workflow runs cargo test yet).

Sources
: mcp-language-server

About
: agent-bridge


<a id="rust-ide-plugin-env-checked"></a>
### rust-ide-plugin-env-checked

Date
: 2026-12-03

Brief
: A plugin's MCP server gets CLAUDE_PROJECT_DIR, CLAUDE_PLUGIN_ROOT and AGENT_BUILD from Claude Code 2.1.321; a model-driven run is not done (CLI not logged in)

Question
: Do the variables the launchers rely on reach a plugin's MCP server, and does the plugin work in a real Claude Code session?

Found
: Checked 2026-12-03 with Claude Code 2.1.321 (the lab's own build under ~/.config/Claude/claude-code), a throwaway plugin loaded with --plugin-dir whose MCP server only dumped its environment:
- CLAUDE_PROJECT_DIR (the session's directory), CLAUDE_PLUGIN_ROOT (the plugin's folder) and AGENT_BUILD (the build home, from the session's own environment) all reach a plugin's MCP server; its working directory is the project's. So the bridge launcher's per-worktree build folder and project path are met as designed; the $PWD fallback is not needed but harmless. Answers the open point CLAUDE_PROJECT_DIR in a plugin's MCP environment.
- `claude plugin validate` on the repository: passes; warnings only - no version in plugin.json and marketplace.json (kept: flake.lock owns every version), no marketplace description, CLAUDE.md at the root not loaded as plugin context (it is this repository's own).
- NOT done: Claude Code's LSP tool and the bridge driven by a model in a real session. The lab's Claude Code CLI is not logged in (claude auth status: loggedIn false; a headless `claude -p` answers "Not logged in"), and signing in is the author's step, not ours. The plugin's start by Claude Code itself is shown (the environment dump ran); a tool call through it by a model is not. What is needed: a session already logged in (a desktop session) with the plugin installed - /plugin marketplace add grenudi/rust-ide-one - which changes that user's Claude settings, so it is the author's or the Top's go.

About
: agent-bridge


<a id="rust-ide-bridge-trial-measured"></a>
### rust-ide-bridge-trial-measured

Date
: 2026-12-03

Brief
: rust-analyzer-mcp passes rename, fresh-text and ends-with-input with no patches and waits for readiness itself; it returns edits the agent must apply (cost not measured)

Question
: Does zeenix/rust-analyzer-mcp pass the proofs the patched mcp-language-server passes, and what does applying its returned edits cost an agent?

Found
: Trial of zeenix/rust-analyzer-mcp 0.4.0 (commit 6b0e839, 2026-10-30; Rust, MIT; not in nixpkgs - packaged by the flake as .#rust-analyzer-mcp, builds as a user, 33 s with cargo) against the proofs the patched mcp-language-server passes, on the lab, 2026-12-03, started with the installed rust-analyzer wrapper (found on PATH, as its README says) and the same fixture (two functions named read). tests/bridge_trial.rs (ignored; run with --ignored):
- Tools: hover, definition, references, completion, symbols, workspace_symbols, format, code_actions, rename, set_workspace, diagnostics, workspace_diagnostics (mcp-language-server: rename_symbol, references, definition, hover, diagnostics, edit_file).
- Readiness: its rename waited for rust-analyzer itself and answered once, after 3.0 s - no retry loop, no 'No references found' while loading (the patched mcp-language-server needs the agent's retry; the fallback workaround would go).
- Rename: returns the edits (3 edits in 2 files, 2649 bytes of JSON with byte ranges, lines and the untouched LSP WorkspaceEdit), applied:false - it changes no file. Applying them by byte range (later first) left plan::read_plan, the use in lib.rs renamed, part::read untouched, and cargo check passing. An agent must apply the edits itself, with the Edit tool or a script; what that costs an agent (tokens, mistakes, tool calls) is NOT measured - it needs a model session and the lab CLI is not logged in. mcp-language-server applies the edit itself.
- Fresh text: a file edited on disk after the bridge opened it (hover first) was renamed from the new text (first edit on line 2, as in the edited file) - with no patch carried.
- Ends: with its input closed the bridge and its rust-analyzer (a family of 4 processes) were gone within 15 s - no patch carried.
- Settings: it also takes --config KEY=VALUE rust-analyzer settings; unused here, so the one settings file holds (a client option would beat it).
- A non-ASCII character before the renamed name on the same line (the programmer review asked for it): its byte_range edits applied correctly, so the byte ranges are what an agent should apply, not the LSP columns (UTF-16). Its tool errors come as JSON-RPC error replies, not text. The ends proof snapshots the family 3 s after a first request, so a cargo child started later is not seen (same limit as bridge-ends).
- Not measured: memory per bridge, behaviour of several at once, diagnostics output against the clippy proof, a workspace with many crates.
Reading: on the design's tests it does better than the patched mcp-language-server (readiness, no carried patches, maintained, Rust) and costs one thing, the agent applying the edits. The design's decision (keep or replace) waits on that apply cost.

About
: agent-bridge


<a id="rust-ide-zed-on-the-lab-measured"></a>
### rust-ide-zed-on-the-lab-measured

Date
: 2026-12-03

Brief
: nixpkgs' Zed 1.30.2 installs as a user build, starts the composition's rust-analyzer and draws on the GTX 1080 through the host's NVIDIA userspace

Question
: Does Zed install from the composition on the lab as a user build, open a window on the real GPU, and start the composition's rust-analyzer?

Found
: Measured on the lab, 2026-12-03 (Wayland session, GTX 1080 with the proprietary driver 580.196.07, glibc 2.44 on host and in nix):
- nixpkgs' zed-editor 1.30.2 at the locked revision is substituted from cache.nixos.org (245 MiB, 197 paths) - no source build; it starts (`zeditor --version`) and takes --user-data-dir DIR, under which config/settings.json is read.
- With no Vulkan driver named it opens no window: "Failed to create surface for any enabled backend". With nix's Vulkan loader and the host's NVIDIA ICD (/usr/share/vulkan/icd.d/nvidia_icd.json) plus symlinked libnvidia-* and libX11/libXext/libxcb/libXau/libXdmcp in LD_LIBRARY_PATH, vulkaninfo still found no usable driver ("Could not get vkCreateInstance via vk_icdGetInstanceProcAddr"): the hardware path would need NVIDIA's userspace built for exactly the kernel module's version (nixGL's way) - not done, open as question zed-gpu.
- With mesa's lavapipe (software Vulkan) VK_DRIVER_FILES, Zed opened its window and, with the folder trusted (Zed waits for trust before starting a language server), started the composition's rust-analyzer wrapper: Zed.log "starting language server process. binary path: /nix/store/...-rust-ide-analyzer/bin/rust-ide-analyzer, args: []" - no options of ours, none sent.
- rust-analyzer's status update reached Zed's log twice: "invalid config value: check/command: unexpected field" (WARN) - the same message the bridge showed; whether Zed shows it to the author visibly is not known yet (it is a language-server status, in Zed's status bar).
- How fast software rendering feels to the author is not measured; the author's own look decides, and the GPU question remains.
- The install app now links ~/.local/bin/rust-ide-zed to the gc root's command: `rust-ide-zed PROJECT_FOLDER`.
Graphics (Top's note: the author saw "Zed uses Vulkan for rendering and requires a compatible GPU. Currently you are using a software emulated GPU (llvmpipe ...)"): the GPU is a GTX 1080 with the proprietary driver 580.196.07. Reading the dynamic loader's log (LD_DEBUG=libs) for vulkaninfo through nix's loader with the host's ICD (/usr/share/vulkan/icd.d/nvidia_icd.json) showed why the first try failed: libGLX_nvidia dlopens libEGL.so.1 and libxcb-glx.so.0, which neither the host's folder (not on the path) nor nix's closure offered. With a folder of symlinks to the host's libnvidia-*, libGLX_nvidia and libEGL_nvidia plus nix's libglvnd, libxcb, libX11, libXext, libXau and libXdmcp on LD_LIBRARY_PATH, vulkaninfo lists "NVIDIA GeForce GTX 1080, DISCRETE_GPU, driver NVIDIA", and Zed's own log says: Found 2 GPU adapters (GTX 1080 Vulkan, llvmpipe); Selected GPU (passed configuration test): NVIDIA GeForce GTX 1080 (Vulkan) - with mesa's lavapipe also listed in VK_DRIVER_FILES as the fallback. The host's userspace is used because it must match the kernel module's exact version; nixGL's other way (NVIDIA's installer for that version, about 300 MB, hash-pinned) was not needed. Known cost: LD_LIBRARY_PATH reaches everything Zed starts (terminals, cargo); not measured whether any host program in Zed's terminal misbehaves. The wrapper's glob fails on a host without NVIDIA files: the host's GPU is declared in settings/host-gpu.json. The ZED_ALLOW_EMULATED_GPU override was not used (it hides the gap).

About
: editor


<a id="rust-ide-zed-gpu-measured"></a>
### rust-ide-zed-gpu-measured

Date
: 2026-12-03

Brief
: Zed finds the NVIDIA GPU when nix's loader gets the host's ICD, its libnvidia-* folder and libglvnd/xcb/X11 from nix

Question
: How does a nix-built Zed find the host's NVIDIA GPU on a non-NixOS host?

Found
: libGLX_nvidia dlopens libEGL.so.1 and libxcb-glx.so.0 (seen in LD_DEBUG=libs); with a symlink folder of the host's libnvidia-*/libGLX_nvidia/libEGL_nvidia plus nix's libglvnd, libxcb, libX11, libXext, libXau, libXdmcp on LD_LIBRARY_PATH and the host's nvidia_icd.json in VK_DRIVER_FILES, vulkaninfo lists the GTX 1080 and Zed selects it (2026-12-03). Full account in research rust-ide-zed-on-the-lab-measured.

About
: editor


<a id="rust-ide-bridge-memory-measured"></a>
### rust-ide-bridge-memory-measured

Date
: 2026-12-03

Brief
: A bridge on lab-tools holds about 1.9 GB steady (rust-analyzer 1.85 GB), 2.9 GB with clippy running beside it; the fixture 0.6 GB

Question
: What does a running bridge hold, on the fixture and on the biggest Rust workspace?

Found
: Measured 2026-12-03 by the proof bridge-memory (tests/bridge_memory.rs; /proc: VmHWM peak resident and Pss per process of the bridge's family), the bridge started through the plugin's launcher, one hover asked, 5 s after rust-analyzer answered:
- The test fixture (one crate): rust-analyzer 545 MB peak; with the bridge (13 MB) and two proc-macro servers (43 MB each) the family's peaks sum to 644 MB, proportional 593 MB; loaded in 5.0 s.
- lab-tools (167 crates; origin/main f03e5fea): rust-analyzer 1847 MB peak (proportional the same), the bridge 19 MB, two proc-macro servers 73 and 69 MB; at that moment its flycheck (cargo clippy) was also running with 7 rustc processes of 147-361 MB, which are transient and not the bridge's steady figure. The family's peaks sum to 3726 MB, proportional 2856 MB; loaded in 8.9 s. So a bridge's steady cost on the biggest Rust workspace here is about 1.9-2.0 GB (rust-analyzer plus the bridge and proc-macro servers), up to about 2.9 GB while clippy runs beside it.
- The earlier figure (1.6-1.7 GB, cold, one rename on osfact) agrees with the steady cost.
- No budget is set ("we'll see in practice", the author, 2026-12-03); several bridges at once (question memory-at-n) and a lane build beside them are not measured; the proof is the way to measure each when it runs.

About
: agent-bridge


<a id="rust-ide-toml-schemas-measured"></a>
### rust-ide-toml-schemas-measured

Date
: 2026-12-03

Brief
: Zed's TOML has colours only; Tombi adds schema completion and marks from #:schema; osfact files have schemas (27 of 119 pin one), tad and idealkb files none

Question
: What does Zed do for TOML, how does a TOML file get a schema, and which of our formats have one?

Found
: ZED TODAY. Zed's TOML is the TOML extension: a tree-sitter grammar, so colours and folding, no language server (docs). The only server is the Tombi extension. The composition's Zed settings (settings/zed.json in the flake) name neither, so nothing is checked in any .toml file. That is what the author saw.

HOW A FILE GETS A SCHEMA. Both Taplo and Tombi read `#:schema URL-OR-PATH` as the first comment of the file. Tombi's order: that directive, then tombi.toml's [[schemas]], then SchemaStore (Cargo.toml, pyproject.toml and tombi.toml schemas are built into the binary as tombi://www.schemastore.org/...). It fetches raw GitHub URLs (public here; GH_TOKEN or `gh auth token` only for private ones), caches them 24 hours, and works offline from the cache. Tombi is the maintained one: nixpkgs has tombi 1.11.3 (MIT) and taplo 0.10.0 (MIT); Zed's docs point at Tombi.

WHAT WE HAVE (measured 2026-12-03 in ~/Projects/linux-phone-oco, 119 .toml files). osfact (lab-tools) publishes a JSON Schema for every file kind it reads - declaration, distro, install, part - generated from its Rust types (`osfact schema --kind K`, held byte-equal by a test), and the files pin it: 27 files carry a #:schema line (13 part, 9 distro, 2 declaration, 1 install, 2 device.toml with a versioned URL such as lpoco-lab-v0.55.10, which matches the tool that reads it). So osfact is done at the owner's end: the composition only has to run Tombi. Gaps: surya-lab's device.toml has no #:schema line; lab-tools' oco.toml none; tad's tables.toml and tad.toml (tad-engine) and idealkb.toml (ideal-knowledge-base) have no published schema at all.

WHO OWNS WHAT. The owner of a format publishes its schema, generated from the types that read the file, and pins it in the file (practice 46, one-research's 'ask the owner in a declared shape'). The composition wires: it pins Tombi and enables the extension. Nothing is written here for others. Items: rust-ide-schema-tad, rust-ide-schema-idealkb, rust-ide-schema-pins-missing, all waiting on a message from the Top to the owners.

NOT TRIED. Nothing was installed; Tombi was not run on a part file. The first backlog item's proof is exactly that run.

Sources
: zed-toml-docs,tombi-json-schema,taplo-directives,osfact-readme

About
: ide-schemas

Material
: research/ide-schemas/2026-12-03/


<a id="rust-ide-scale-measured"></a>
### rust-ide-scale-measured

Date
: 2026-12-03

Brief
: KDE Wayland at scale 1.0 and 92.5 dpi is a correct size on paper; the display cannot say how far the author sits, so the rule needs one declared distance and his try

Question
: How does Zed pick its scale on Linux, what does this machine report, and where does the fact belong?

Found
: HOW ZED DECIDES (docs, source zed-linux-docs and default settings). On X11 the scale is GPUI_X11_SCALE_FACTOR, else Xft.dpi, else RandR from the monitor's pixels and millimetres. The docs say nothing of Wayland; as far as we know GPUI takes the compositor's own scale there (the fractional-scale protocol; not checked in its source), so Zed is as big as the desktop's scale says. Whatever the scale, the size of text is two settings in px: ui_font_size 16 and buffer_font_size 15 by default, buffer_line_height 'comfortable' (default.json). A px is multiplied by the scale.

THIS MACHINE (measured 2026-12-03). KDE Plasma on Wayland (XDG_SESSION_TYPE=wayland, Xwayland :0 for X clients, Xft.dpi 96). One output, HDMI-A-2, 1920x1080 at 144 Hz, 527 x 296 mm (kscreen-doctor -j sizeMM), scale 1.0. That is 1920 / 527 * 25.4 = 92.5 dpi, a 23.8-inch panel. So the display's own data says 1.0 and Zed's 15 px buffer is about 11.7 pt and 16 px UI about 12.5 pt at that density. That is a normal size on paper; it feels small to the author. The difference is viewing distance, which no display reports. (Visual Studio's default Consolas 10 pt is 13.3 px at 96 dpi - smaller than Zed's 15 px, so the comparison with the reference is not the cause either.)

THE CONSOLE RULE (source kmscon-scale-design). The kernel knows the panel's millimetres; each consumer decides what is readable: phoc scales by ceil(dpi/180), mutter targets 135 dpi, KWin targets a density by device class (phone, tablet, laptop, desktop) because the distance differs, and rejects sizes under 3 mm or aspect ratios. The same lesson holds here: the physical size is the input, a target by distance is the policy, and the policy is not in the display.

WHERE THE FACT BELONGS. Three owners, one rule each. (1) The desktop (KDE) owns the scale of everything on the screen: if the author wants every program bigger, it is KDE's scale (125 percent would be 1.25 for Zed through the fractional-scale protocol); that is his desktop's setting, not ours. (2) Zed owns how a scale and a px become pixels. (3) The composition owns only the two font sizes it declares in settings/zed.json for its own Zed. A rule that computes them from the output's mm and a declared viewing distance would run in the rust-ide-zed launcher (kscreen-doctor -j on KDE, or wlr-randr, or Xft/RandR on X11) and write the sizes into the settings the launcher already links at each start. It stays a rule with one declared constant (target angular size) so a 4K 27-inch gives a sensible answer where a fixed 17 would not.

NOT KNOWN. What size is right for the author: only he can say, by trying buffer 16/17/18 and UI 17/18 once (item rust-ide-scale-rule, witness). Whether the author's Zed in his own session sees the same display data as an agent's shell (it did here: kscreen-doctor answered).

Sources
: zed-linux-docs,zed-default-settings,kmscon-scale-design

About
: ide-scale

Material
: research/ide-scale/2026-12-03/


<a id="rust-ide-fonts-compared"></a>
### rust-ide-fonts-compared

Date
: 2026-12-03

Brief
: Zed already ships Lilex; the densest free font kept alive is Iosevka (0.5 em cell); JetBrains Mono the safe taller one; all OFL, most in the locked nixpkgs

Question
: Which free monospace fonts suit compact, information-dense code, and what should be the default and the narrower alternative?

Found
: QUESTION. A free monospace font for compact, information-dense code. Free means an open licence (OFL or similar) and nothing to pay. Every font below is SIL OFL 1.1 unless said.

WHAT ZED SHIPS. Lilex (OFL, ligatures, 0.6 em cell) for code and IBM Plex Sans for the UI; .ZedMono and .ZedSans resolve to them (source zed-fonts-readme). Zed's earlier default was a custom Iosevka build. So the baseline already is a good free font, and a change has to beat Lilex.

THE TABLE (cell width in em, x-height in em, from source fonts-comparison-favtutor, release days as it gives them; nix = in the locked nixpkgs 2026-12-01, checked here):
- Iosevka: 0.50 cell (about 20 percent more columns than 0.6 fonts), x-height 0.52, ligatures, extremely active (34.9.1; nix has iosevka, built from source, and iosevka-bin, prebuilt; which variants each offers was not checked - Term and Fixed exist upstream), narrow and customisable (Term, Fixed, Slab variants; widths Normal, Extended). Best for density.
- JetBrains Mono: 0.60, x-height 0.55 (the tallest, easy at small px), ligatures, 2.304, stagnant, nix yes. The safe default.
- Fira Code 6.2 (nix yes), Cascadia Code 2407.24 (nix yes), IBM Plex Mono 2.5.0 (nix ibm-plex), Source Code Pro 2.042, Hack 3.003 (nix yes, licence 'free'): all 0.6, none dense.
- Monaspace 1.400 (GitHub; five families, texture healing, 0.62 cell): wider, a style for readers, not density.
- Commit Mono 1.143 (0.6, dormant since 2023, nix yes). Maple Mono 7.9 (0.6, very active, the CJK 2:1 build; nix has it, as a set of outputs). Recursive 1.085 (unmaintained). Victor Mono (cursive italics, x-height 0.618). Intel One Mono 1.4.0 (accessibility, x-height 0.465, wider). Geist Mono, Martian Mono (0.70, widest, width axis 75-112), JuliaMono (many symbols), Departure Mono (pixel). Sarasa Gothic 1.0.44 (nix yes): Iosevka-based, CJK 2:1, for mixed CJK.
- Others found: Google Sans Code, Azeret Mono (narrow default), Red Hat Mono, Atkinson Hyperlegible Mono, Adwaita Mono (GNOME), Spleen and Terminus (bitmap, for small console sizes; Terminus is the one the walleye console uses).

WHAT MATTERS FOR OUR FILES. Rows, tables and long lines in sql, toml and markdown reward columns: the narrow cell wins there. At a given px, a font with a high x-height reads bigger, which the author said he wants (the whole thing a bit small): Iosevka's tall-and-narrow letters help columns but the glyph looks small at the same px, so a narrower font may need one size more. That trade is the author's to see; hence a witness item.

RECOMMENDATION. Default: keep Lilex, Zed's bundled font, until the author has seen two alternatives: it is free, shipped, ligature-capable and needs nothing installed. Narrower alternative: Iosevka (iosevka-bin, a Term variant when ligatures should not span cells), 0.5 em, the densest free font that is actively kept. If he wants something taller and wider than Lilex at the same px: JetBrains Mono. Rejected as default: Monaspace (wide), Martian Mono (widest), Maple (CJK strength not needed), Commit Mono and Recursive (not maintained), Source Code Pro and Hack (nothing over Lilex). Nix: an installed family needs fontconfig to see it; rust-ide-zed's data folder can carry it.

NOT TRIED. Nothing installed; no side-by-side shown. The web comparisons are other people's lists and one measured table; the licences were read from nixpkgs metadata (spdx OFL-1.1 for all but Hack, 'free'; Ubuntu Sans Mono has the Ubuntu font licence).

Sources
: zed-fonts-readme,zed-default-settings,fonts-comparison-favtutor,fonts-list-dracula,lilex

About
: ide-fonts

Material
: research/ide-fonts/2026-12-03/


<a id="rust-ide-languages-measured"></a>
### rust-ide-languages-measured

Date
: 2026-12-03

Brief
: File kinds here: SQL, Markdown, JSON, Rust, TOML, shell, YAML, Nix, Makefile; each has a free server in the locked nixpkgs except Makefile (lint only) and DuckDB SQL (not known)

Question
: Which file kinds does the composition use, and what is the best free server or extension for each and how is it pinned?

Found
: QUESTION. Which file kinds does rust-ide-one use and serve, and for each the best free server or extension, what it gives, how the composition pins it, the gap.

THE FILE KINDS (git ls-files, 2026-12-03). rust-ide-one: sql 37 (records/ and queries/ of the base), md 34, json 23 (the base's data/), rs 9, toml 6, sh 3, yml 1 (the CI workflow), nix 1 (flake.nix), lock 2, plus Makefile, LICENSE, and the settings file kinds. lab-tools: rs 282, toml 51, sh 30, md 30, json 13, yml 6, plus Makefile and two nix files. ideal-agent: md 68, sql 37, json 16, rs 13. ideal-knowledge-base: md 29, sql 27, sh 24, json 13. One .kdl in all of ~/Projects. So the kinds are Rust, SQL, Markdown, JSON, TOML, shell, YAML, Nix, Makefile.

WHAT ZED DOES TODAY (its docs, read 2026-12-03): Markdown native, tree-sitter, no server, Prettier formats; YAML native with Red Hat's yaml-language-server, schemas from SchemaStore by file name or a settings map or a modeline, Prettier formats; TOML only highlighting (extension), Tombi adds the server; Makefile a community extension, tree-sitter only. From memory and not verified in this run: Nix is the nix extension (nil on PATH), JSON native with vscode-json-language-server, Bash native with bash-language-server, both fetched with npm by Zed, so they are not pinned by flake.lock today. The composition's settings/zed.json sets none of these.

THE BEST FREE SERVER PER KIND, in the locked nixpkgs (478c831, 2026-12-01; versions and licences read by `nix eval` here, nothing built):
- Nix: nil 2026-07-23 (MIT/Apache-2.0), nixd 2.9.4 (LGPL-3.0), nixfmt 1.5.0 (MPL-2.0), alejandra, statix, deadnix. Recommendation nil with nixfmt: no evaluation needed, quick; nixd as the later add for option completion.
- Makefile: no real language server exists. checkmake 0.3.2 (MIT) lints, mbake 1.4.6 (MIT) formats and lints. Colours from the Make extension. The row says so plainly: 'full support' for Make means lint and format run, not completion.
- TOML: tombi 1.11.3 (MIT) with schemas (see rust-ide-toml-schemas-measured); taplo 0.10.0 (MIT) as the older.
- JSON: vscode-langservers-extracted 1.143 (MIT); schemas by SchemaStore or $schema.
- YAML: yaml-language-server 2.0.0 (MIT) with the SchemaStore GitHub workflow schema picked by the file's name; actionlint 1.7.12 (MIT) checks the workflow's logic and its shell.
- Markdown: marksman (2026-02-08, MIT); markdown-oxide 0.25.12 (Apache-2.0) is for linked notes.
- Shell: bash-language-server 5.8.1 (MIT), shellcheck 0.11.0 (GPL-3.0, run as a program, not linked), shfmt 3.14.1 (BSD-3).
- SQL: sqruff 0.40.0, postgres-language-server 0.28.2 (Postgres only), sqls 0.2.48. Our SQL is DuckDB's; whether any server understands it is not known: a try.
- Spelling: typos-lsp 0.1.56 (MIT) over any file.
- KDL: kdlfmt exists; no file here, so not wanted.

HOW THE COMPOSITION PINS THEM. The flake already pins rust-analyzer and Zed through flake.lock and points Zed at the binary with lsp.rust-analyzer.binary.path in settings/zed.json. The same for each server: add the nixpkgs package to the composition's paths, set lsp.NAME.binary.path (and, for formatters, languages.NAME.formatter.external or language_server). Zed's own download of a server is then not used. The extensions (toml, tombi, make, nix) come through auto_install_extensions in the settings; their ids must be read from Zed's registry before use (not verified here). The proof per language is a test in Rust that starts the pinned server on a broken fixture and expects a diagnostic - the same shape as the rust-analyzer proofs already in tests/.

GAPS. Nix, Makefile, TOML named by the author: item rust-ide-nix-make-toml-support. JSON, YAML, Markdown, shell, typos: rust-ide-json-yaml-markdown-shell-support. SQL: not-known. Agents reach only rust-analyzer through the bridge; a second server would need the bridge's per-call routing (rust-ide-bridge-lazy-per-call), not asked for.

NOT TRIED. Nothing was installed or started; every server's behaviour on our files is from its docs.

Sources
: zed-toml-docs,zed-yaml-docs,zed-markdown-docs,zed-makefile-docs

About
: ide-languages

Material
: research/ide-languages/2026-12-03/


<a id="rust-ide-agents-use-the-ide"></a>
### rust-ide-agents-use-the-ide

Date
: 2026-12-03

Brief
: Today no: the plugin loads only in sessions started in three repositories, launchers start in /home/mll; ACP reaches only agents run in Zed; a lazy bridge then user-level enabling reaches all

Question
: Will every agent use the IDE for code, can they open a window the author watches, and what do ACP and the two later rows change?

Found
: THE AUTHOR'S QUESTION (2026-12-03): will every agent of ours use the IDE from now on when they need to work on code, and spawn the window so he can see if needed. The honest answer today: no. Here is what is really configured.

WHICH SESSIONS LOAD THE PLUGIN. The plugin rust-ide-one@rust-ide-one is enabled only by a project's own .claude/settings.json. Three repositories have it (found by search 2026-12-03): grenudi/ideal-agent, grenudi/rust-ide-one, linux-phone-oco/lab-tools. The user's ~/.claude/settings.json enables only ideal-agent, and ~/.claude/plugins/cache holds only ideal-agent. Claude Code reads project settings from the folder the session starts in. Our launchers start in /home/mll (not a repository): the transcripts of sessions filed under ~/.claude/projects/-home-mll (those started there) record 71,567 messages made in /home/mll itself, against 7,407 in a walleye worktree and 7,179 in linux-phone-oco, the next ones: most sessions start at /home/mll and some then move into repositories. The other project folders under ~/.claude/projects (rhizoid, docs, lab-tools, surya-lab) are few. A session started in /home/mll that then works in a repository, or in a worktree made by `branch` under ~/.local/share/agent-worktrees, never reads that repository's settings, so it has no bridge and no LSP lines, even in the three repositories. This session itself started in /home/mll and has neither. Decision 2026-12-03-plugin-enabled-per-rust-repository chose per-repository enabling because the bridge costs about 1.6 GB per session and is fixed to one workspace; it did not consider where sessions start.

THE IDE AND THE WINDOW. Agents never use Zed: the bridge talks to its own rust-analyzer; Zed runs a second one. They are not connected, and an agent's edits are only seen by Zed because it reloads files changed on disk. rust-ide-zed (installed as ~/.local/bin/rust-ide-zed, Zed 1.30.2 from the composition) takes the Zed CLI's flags: -n new workspace, -a add to the open workspace, -e open in an existing window, -w wait, and path:line:column. So an agent can open a file at a line in the author's window with `rust-ide-zed -e PATH:LINE`; an agent's shell here had WAYLAND_DISPLAY set, so a window would reach the author's screen. Not tried (the author is not here), and whether the CLI finds the running instance through its own --user-data-dir is the one thing to settle by a witnessed try. Should every agent do it? No by default: nine sessions opening windows would steal the author's focus. The right shape is on request: the author asks to see something, the agent opens it in his one window; a skill in the plugin says so (item rust-ide-show-in-the-ide).

WHAT ACP CHANGES. ACP (Agent Client Protocol) is how Zed hosts an agent in its own agent panel; Claude is one in its registry (claude-agent-acp). An agent started there works in the author's project, its reads and edits go through Zed, he can follow it with the agent panel's follow (crosshair icon, ctrl on submit), and Zed-configured MCP servers may be forwarded to it (docs, read today) - so the bridge could be handed to it through Zed's settings. That is the watching the author wants, but only for agents he starts in Zed. Our fleet starts as Claude desktop sessions, not in Zed, so ACP does not reach it. The row rust-ide-acp-lsp-upstream (ACP PR #2154: lsp/servers and lsp/request, so an agent asks Zed's own rust-analyzer; still open, one comment, last touched 2026-11-18) would let a Zed-hosted agent use Zed's rust-analyzer and drop the beside-bridge for it: valuable for the author's own threads, no help for the fleet. The row rust-ide-presence-later (seeing and not colliding with each other's work) is half answered by 'follow' for ACP agents; for the fleet it is still open. Neither row changes which sessions load the plugin.

HOW EVERY AGENT THAT WORKS ON CODE GETS THE IDE (proposal). Three parts, in order. (1) Make the bridge cheap when unused: a front that starts rust-analyzer only on the first call that names a Rust path, per workspace, and ends it when idle (item rust-ide-bridge-lazy-per-call). (2) Then enable the plugin in the user's settings, so every session, wherever it starts, has the tools (rust-ide-enable-for-every-session; the author's file). (3) Let agents show their work on request through the Zed CLI (rust-ide-show-in-the-ide). Rejected: enabling it for every session now (1.6 GB each, measured); moving the launchers into repositories (a session works across repositories and worktrees); Zed-only agents (the fleet is outside Zed); asking each owner to commit the three-line settings (does not reach a session started in /home/mll). The Top can say today to every code-writing agent in its brief: ask rust-analyzer through the LSP or the bridge where it is loaded, say when it is not, and fall back to cargo check.

NOT TRIED. No window was opened, no plugin enabled, nothing started.

Sources
: zed-external-agents,zed-agent-panel-docs,zed-cli-help,acp-pr-2154-lsp-proxy,claude-agent-acp,zed-acp-overview

About
: ide-agents-use

Material
: research/ide-agents-use/2026-12-03/


<a id="rust-ide-visual-studio-reference"></a>
### rust-ide-visual-studio-reference

Date
: 2026-12-03

Brief
: 42 rows against Visual Studio: navigation, editing, diagnostics are strong; gaps are test explorer, debugger, profiler, schema-aware config, languages beyond Rust, scale, font, agents

Question
: What makes an IDE more than an editor (Visual Studio for C# as the reference), and where does rust-ide-one stand?

Found
: QUESTION. What makes an IDE more than an editor, with Visual Studio for C# as the reference, and where does rust-ide-one stand against it.

THE METHOD. The features table (tad q features-doc, FEATURES.md) has one row per feature and per language: what Visual Studio does, what the language's server gives (rust-analyzer), what Zed exposes in the version the composition locks (1.30.2), what agents reach through the bridge and Claude Code's LSP tool, a status (have, partial, gap, later, not-wanted, not-known), the gap and its owner. Owners: the composition (settings, pins, launcher), Zed, rust-analyzer, the bridge, a language server, or the owner of a file format. The Visual Studio column is from the author's reference and the common knowledge of the product; no Microsoft page was fetched for this run, so the list is open to the author's correction.

WHAT THE ROWS SAY (2026-12-03). 42 rows: navigation, editing, refactoring and diagnostics are the strength - go to definition, references, symbols, completion, inlay hints, live diagnostics with clippy, format, rename all work for the author in Zed because rust-analyzer does the work. For agents the same through the bridge, with three gaps that are the bridge's and not Zed's: no readiness signal, no code actions (refactorings and quick fixes are text edits for an agent), unmaintained upstream. The big gaps against Visual Studio are in running and finding out: no test explorer panel, no debugger adapter pinned (lldb is in nixpkgs, codelldb not), no profiler or coverage view. In config and languages the gaps are the author's own finds: TOML has colours only, Nix, Makefile and the rest are not set up, nothing is checked against a schema. In display: the scale and the font are defaults. In agents: the fleet does not use the IDE.

NOT WANTED. Edit-and-continue (Rust has none), a solution wizard (cargo new), KDL (no file).

WHAT IS NOT KNOWN. Whether Zed 1.30.2 draws code lens (not-known row); how well any SQL server understands DuckDB's dialect; the exact registry ids of Zed's extensions; every Visual Studio feature outside the rows (live unit testing, IntelliTrace, designers) is left out as not meant for Rust, not as checked.

WHO HAS THE ROWS. The row set is a living list: a builder who lands a feature changes its row in the same change (item rust-ide-features-list-kept).

Sources
: zed-external-agents,zed-default-settings,zed-cli-help

About
: ide-features


<a id="rust-ide-proper-ide-how-it-stands"></a>
### rust-ide-proper-ide-how-it-stands

Date
: 2026-12-03

Brief
: How the proper-IDE research stands: what was measured, what is proposed for the author's review, what was not tried, where the evidence lives

Question
: Where does the research on what makes rust-ide-one a proper IDE stand, for the next session?

Found
: STATE 2026-12-03. Research and design only; nothing built or installed. Rows: features (42), research rust-ide-visual-studio-reference, -toml-schemas-measured, -scale-measured, -fonts-compared, -languages-measured, -agents-use-the-ide; six decisions marked PROPOSED (ids 2026-12-03-the-features-are-rows-..., toml-through-tombi-..., scale-is-three-owners-one-rule, font-lilex-now-iosevka-narrow, each-kind-gets-its-pinned-server, every-code-agent-gets-the-ide-by-a-lazy-front); 13 backlog items about ide-*; seven questions; FEATURES.md rendered by tad q features-doc (make render). The author's three turns are recorded with the subjects they led to.
DEAD ENDS / CARE. Zed's docs say nothing of Wayland scale; the 'GPUI takes the compositor's scale' claim is from memory, not source-checked. Zed extension ids and the npm-fetched JSON/YAML/Bash servers are from memory. The Visual Studio column is common knowledge, no Microsoft page read. sqruff's licence and DuckDB support not read.
EXPERIMENTS. None. Evidence is in research/ide-*/2026-12-03/ (display, nixpkgs versions, schema pins, settings found).
NEVER. Do not write schemas for tad, idealkb or osfact here (their owners publish); do not set GPUI_X11_SCALE_FACTOR to fake a scale; do not enable the plugin for every session before the bridge is lazy (1.6 GB each).
NEXT. The author reviews FEATURES.md. Then by his word: rust-ide-toml-schemas-in-zed and rust-ide-nix-make-toml-support (the languages he named), the witness items for scale and font, the lazy front. The Top sends the owner messages for the three schema items.

Sources
: zed-linux-docs,tombi-json-schema

About
: ide-features


<a id="rust-ide-zed-lsp-topic-plan"></a>
### rust-ide-zed-lsp-topic-plan

Date
: 2026-12-03

Brief
: Zed's ACP LSP side is a 578-line patch to rebase as our first topic; the adapter needs a second; the cutting needs rhizoid rank 3, not 4-7; it gives the author's Zed threads, not the fleet

Question
: What do the two topics need, how soon can the Zed rhizcut be built, and what should be ranked first so agents use Zed's rust-analyzer and the author sees edits live?

Found
: THE AUTHOR'S CORRECTION (2026-12-03): "why do we need to wait on anything? isnt that what we have a rhizcut, topics and tags for?" He is right, and I wrote the earlier rows too tamely (agent-lsp-in-zed 'later, upstream'). Decision 2026-12-02-zed-through-our-rhizcut already makes the Zed side of ACP PR #2154 our first topic on grenudi/zed. This row plans it as our work.

WHAT EXISTS (read 2026-12-03).
- The ACP side is an RFD only: PR #2154 'docs(rfd): propose LSP proxy methods' (open, one bot comment, no review, 2026-11-18). It proposes two client methods, lsp/servers and lsp/request, behind an 'lsp' client capability; the client stays the only LSP client and owns the servers and document sync; the agent sends a method name and params and gets the raw result; notifications, lifecycle, document sync and server-to-client requests are refused; push diagnostics are out of scope (pull diagnostics work).
- The Zed side exists as a patch: ojkelly/zed commit 2dc1c62 (2026-09-14, 'agent_servers: Add the _zed.dev/lsp ACP extension'): 578 lines in 6 files - a new crates/agent_servers/src/lsp_proxy.rs (487 lines), 63 lines in acp.rs, 25 in project/src/lsp_store.rs, a line each in two manifests. Wire shape: _zed.dev/lsp/servers and _zed.dev/lsp/request, restart-stable opaque server ids, an explicit Starting state, lspResult; a tested allow-list (hover, definition, references, rename, diagnostic, executeCommand ... forwarded; didOpen/didChange/didClose/didSave, watched files and applyEdit withheld). The patch is on the _meta/extension namespace, so it does not wait for ACP to accept the RFD. The author of the RFD says he would raise it as a Zed PR; Zed is GPL-3.0-or-later, so carrying it in our fork is allowed, with his name kept on the commit.
- The agent side does not exist. Zed offers the methods to an ACP agent; the agent's model needs a tool that calls them. claude-agent-acp (agentclientprotocol/claude-agent-acp, Apache-2.0, TypeScript, version 0.114.0, pushed today) has no LSP mention; its recent merged pull request list holds no lsp change. So a tool (say lsp_request and lsp_servers) that forwards to the client's _zed.dev/lsp methods is a second topic, on a fork of that adapter.

WHAT EACH TOPIC NEEDS.
Topic 1, Zed side: rebase the patch onto the stable tag the cutting builds (v1.30.2 is what nixpkgs has; the patch is from September, so expect conflicts in acp.rs and lsp_store.rs, moderate), keep it as one topic commit series on grenudi/zed, add a test that an ACP client lists the servers and gets a definition from rust-analyzer. The patch's own unit tests (allow-list) come with it. Work: about one builder day plus the first Zed build (the repository is about 564 MB; the build is nix on the lab, hours, once).
Topic 2, agent side: a fork of claude-agent-acp carrying one topic: register the two tools in the adapter's in-process tool set (src/mcp-servers.ts, 30 KB, is where its own servers are built; not read in detail), gated on the client advertising the capability, mapping to the client's two methods. Work: about one builder day. Open until read: whether the adapter lets a tool call a custom client method (its ACP library has an extension-request call; not confirmed) and how a Node package is held as a cutting (rhizoid's cuttings are git dependencies; a TypeScript fork is a first for it).
Third piece, our configuration: Zed's agent_servers setting points the Claude agent at our adapter build, and nix pins it (the adapter is node; the composition already finds node for Zed).

WHAT THIS GIVES, AND WHAT IT DOES NOT. Gives: an agent the author starts in Zed's agent panel uses Zed's own rust-analyzer, one process, no second 1.6 GB; rename, references, diagnostics, hover from the editor's live buffers; and he can follow it (crosshair) with its edits in his window. Does not give the fleet anything: our sessions are Claude desktop sessions outside Zed, so they cannot call a Zed client method; for them the lazy bridge front stays (rust-ide-bridge-lazy-per-call). Both routes are needed; the Zed route is the one where 'the author sees their edits live' and the cheapest in memory. If the Top wants fleet agents in Zed's view too, the way is to start them as ACP threads there - a different decision, not made here.
Edits being live: the Zed patch opens the referenced buffer itself and the servers track files under the project root whatever process changed them, so an agent's edit to disk is seen by rust-analyzer; whether the adapter writes through the client (fs write) or straight to disk was not read, and the RFD's own note says LSP wants editor-routed edits for sync, which Zed handles by reloading.

HOW SOON THE RHIZCUT CAN BE BUILT (rhizoid's rows, read 2026-12-03 from git-rhizoid.github.io's backlog). Ranks: 1 follow-lays-base-in-folder, 2 bump-moves-layer-pins (both the device-layer follower, nothing to do with Zed), 3 zed-integration-cutting, 4 integration-follows-releases, 5 bump-follows-assembled-tags, 6 carried-topic-names-its-rejection, 7 send-back-as-pull-request. The fork grenudi/zed exists (public, pushed 2026-12-02) and the author already said yes; the first row's own proof is 'an assembled tag on a stable release that builds'. The verbs it needs - add, an [[integration]] edge, assemble on a stable tag - are in rhizoid 0.3.13 as far as I could tell (the land skill describes rhizoid assemble; I did not run it, and the Zed row's own proof is what settles it). So the first Zed topic does NOT need ranks 4-7: those are conveniences (weekly releases carried by themselves, the pin bumped by rhizoid, rejections named, PRs sent back). Rank 3 waits only on the lane getting to it behind ranks 1 and 2, which are other followers' work; that is the Top's and the lane's order to change, not a technical block. Without 4 and 5 each weekly Zed release is carried by hand (about hours) and the pin moved by hand, tolerable for a first topic.

WHAT TO RANK FIRST (proposal). (1) rhizoid zed-integration-cutting, before ranks 1 and 2 (or alongside), the lane's decision. (2) Topic 1 (Zed side) the day the cutting exists. (3) Topic 2 (adapter) at once beside it; it does not need the cutting built, only a fork and a pin. (4) integration-follows-releases and bump-follows-assembled-tags next, because the topic's cost is rebasing every Wednesday. (5) The configuration piece and the author's try in Zed. The lazy bridge front stays on its own track for the fleet.

NOT TRIED. Nothing was built or rebased. Whether the September patch applies to v1.30.2 is the first thing the topic work learns; conflicts could be large (three months of Zed). Whether claude-agent-acp can host the tools is read from file names, not source.

Sources
: acp-pr-2154-lsp-proxy,zed-lsp-patch-ojkelly,rhizoid-backlog-zed,claude-agent-acp-repo,zed-external-agents,zed-agent-panel-docs

About
: ide-agents-use

Material
: research/ide-agents-use/2026-12-03/


<a id="rust-ide-size-rule-built"></a>
### rust-ide-size-rule-built

Date
: 2026-12-03

Brief
: The automatic text size: the CSS reference pixel's visual angle, the display's EDID and KDE's scale, a class distance, one declared constant; this monitor gives 16 px

Question
: How can a default text size follow from the panel's physical size, density and viewing position?

Found
: Looked at 2026-12-03 for the try-out and the automatic size (the author asked for a default derived from the panel's physical size, pixel density and comfortable sitting position).
- The anchor is the CSS reference pixel: 1 px at 96 dpi seen from about 71 cm (0.2646 mm there, about 0.0213 degrees). A display's pixel pitch and a viewing distance give the logical pixels that keep text at a given angle; the desktop's scale divides in (a logical px is pitch times scale).
- The inputs are all asked of their owners: the kernel's EDID for the panel's millimetres (detailed timing descriptor, else the base block's centimetres), the connector's mode for the pixels, KDE's kscreen-doctor for the scale (JSON). This machine: HDMI-A-2, 527x296 mm (23.8 inches), 1920x1080, pitch 0.2744 mm = 92.6 dpi, scale 1.
- The distance is the one thing no display reports; the class by diagonal gives a default (phone 30 cm, laptop 50, desktop monitor 65, television 250: ordinary viewing distances), and the author's comfortable text size at the reference is the one declared constant (settings/scale.json, 18 reference px to start). On his monitor that gives 15.9 px: buffer 16, interface 17. His try of 16/17/18 px fixes the constant (--explain --size N prints the constant that makes N the automatic size: 20.39 for 18).
- Not read: how KWin or GNOME choose a default scale from a display's size (they scale to integer or fractional steps from dpi, with a built-in-panel test); the kmscon design in docs was not opened. The rule here does not replace the desktop's scale, it sits under it.
- Fonts: Iosevka 34.9.1, JetBrains Mono 2.304 and Lilex 2.700 are in the binary cache (155 MiB); linked for the user at ~/.local/share/fonts/rust-ide-one, Zed finds Iosevka by family name (no 'failed to load font' in its log), and settings.json is rewritten at each start with the font and sizes.

About
: editor


<a id="rust-ide-zed-trust-measured"></a>
### rust-ide-zed-trust-measured

Date
: 2026-12-03

Brief
: Zed records trust as a row in its db's trusted_worktrees; inserting one folder's row before the start stops the popup for that folder

Question
: How does Zed record a trusted folder, and can an agent trust only its own?

Found
: How Zed records a trusted folder, read from its database on the lab (Zed 1.30.2, 2026-12-03): <data folder>/db/<channel>/db.sqlite (here 0-stable) has a table trusted_worktrees (trust_id, absolute_path, connection_kind, host, user, port) and a restricted_worktrees table. A local folder is a row with only absolute_path; the author's own trust shows there as a row for /home (his click on Trust all in /home), which covers his own folders, not an agent's under a different data folder. A row is read when Zed opens a project.
Measured with a fresh data folder: the first start of a folder with no row logs 'Worktree ... is not trusted' (the popup); after `rust-ide-zed --trust FOLDER` inserted that one row, the next start logs no such line and no 'Waiting for worktree ... to be trusted'. It cannot help an instance already running (Zed reads the table at project open); Zed's first start in a data folder has no database yet, so the very first folder asks.
Test processes: a started Zed is a server (libexec/zed-editor) that outlives the CLI, so a test must kill it by its data folder.

About
: editor


<a id="rust-ide-font-scope-measured"></a>
### rust-ide-font-scope-measured

Date
: 2026-12-03

Brief
: --font set the code text only; now it sets code, terminal and interface; --ui-font sets the interface alone; Iosevka at 18 is his choice

Question
: Which of Zed's fonts does --font set, and should the whole editor follow one choice?

Found
: Which of Zed's fonts the launcher sets (2026-12-03, Zed 1.30.2 settings): before this change --font set buffer_font_family only - the code text (and, because Zed's terminal falls back to the buffer font when terminal.font_family is unset, the terminal too, but nothing said so); the interface (menus, panels, tabs, the file tree) kept ui_font_family, Zed's own sans. Now one choice sets the whole editor: --font sets buffer_font_family, terminal.font_family AND ui_font_family; --ui-font sets the interface alone. The family names a run writes are visible in <data>/config/settings.json, rewritten at each start.
Interface: Iosevka Aile is Iosevka's proportional sibling (nix: iosevka-bin, variant Aile, 34.9.0), made to sit beside Iosevka; it is installed beside the others. Which reads better is a matter of his eyes: a proportional face is easier to read in menus and prose-like panel text and wastes less width on short labels, the same Iosevka keeps one monospaced look and one narrow cell everywhere. Both are one command: `rust-ide-zed --font iosevka --size 18 FOLDER` (the same Iosevka everywhere) and `rust-ide-zed --font iosevka --ui-font iosevka-aile --size 18 FOLDER` (Aile for the interface). The fonts load: no 'failed to load font' in Zed's log for either.
His choice (witnessed, 2026-12-03): Iosevka at 18 px for the buffer. 18 is the automatic size now: settings/scale.json comfortable_css_px 20.39 gives 18.00 px on his monitor (527x296 mm, 1920x1080) and scales on other screens. Not tried: whether he prefers Aile for the interface.

About
: editor


<a id="rust-ide-lazy-front-built"></a>
### rust-ide-lazy-front-built

Date
: 2026-12-03

Brief
: The lazy front starts no rust-analyzer in a session with no Rust project and a bridge for a project only when a call works in it; its tools are the bridge's own

Question
: Can the bridge be enabled in every session at a cost near zero outside Rust?

Found
: Built and measured 2026-12-03 (item rust-ide-bridge-lazy-per-call; FEATURES.md's front):
- rust-ide-front (src/front.rs, src/front_main.rs, src/mcp.rs): an MCP server in Rust that answers initialize and tools/list at once and starts a bridge (mcp-language-server with its rust-analyzer, patched) only for a Rust project a tool call works in: the project is the outermost Cargo workspace above the call's file path, else the nearest Cargo.toml (worktrees included); a call with only a symbol name goes to the project last worked in, else the session's own folder if that is a Cargo project, else a clear refusal. It records each bridge's memory (a line to ~/.local/state/rust-ide-one/bridge-memory.jsonl at 20 s after start, at an idle stop and at the session's end), stops a bridge idle 20 minutes (RUST_IDE_FRONT_IDLE_MINUTES), and ends every bridge with the session (its process group is killed). Its tool list is tests/fixtures/bridge-tools.json, captured from the bridge and held equal to the bridge's own answer by a test (so a pin move that changes the tools fails it).
- A session in a folder with no Cargo project: the front alone, no bridge, no rust-analyzer (its process family is only itself); initialize answered in under 2 s (in practice milliseconds). A session whose folder is /home/mll (no Cargo.toml there) that works on a lab-tools worktree by a file path: hover answered after 10.6 s by a bridge started for it (the first start loads the workspace); the same front renames on a fixture project elsewhere than the session's folder.
- The first version of the front called `date` at each housekeeping tick, which showed up as a child process of the front in the proof that it starts nothing: the day is read only when a line is written. Its housekeeping ticks every 5 s (one blocked read with a timeout, near zero cost).
- The bridge proofs (bridge-ends, rename-after-edit, bridge-memory, one-settings through the bridge) now ask the installed bridge itself, not the plugin's server, so the front's group kill cannot hide a bridge that does not end by itself.
- Not known yet: the plugin's front in a real model session (the lab CLI is not logged in); `references` by name remains the unreliable tool the earlier measure found.

About
: agent-bridge


<a id="rust-ide-focus-measured"></a>
### rust-ide-focus-measured

Date
: 2026-12-03

Brief
: Zed never asks for focus; KWin 6.8 ignores a window rule on map at the default level; a one-shot KWin script gives the focus back per launch

Question
: How can an agent's Zed window open without taking the author's keyboard focus, properly?

Found
: Measured 2026-12-03 on the lab (KDE Plasma 6.8.2, KWin 6.8.2, Wayland):
- Zed on Linux never asks to be activated: its log says `activate is not implemented on Linux, ignoring the call`, and no setting of Zed's opens a window without activation. No XDG_ACTIVATION_TOKEN or DESKTOP_STARTUP_ID is in an agent's environment, so there is no token to withhold. Whether a new window takes the focus is the compositor's decision.
- KWin 6.8's decision (read from src/activation.cpp, the version this machine runs): `Workspace::mayActivateOnMap` returns true at once when the GLOBAL focus-stealing level is Low or below (the default here: the key is unset), and consults a window's own rule (`rules()->checkFSP`) only above it. So a standing window rule for Zed (fsplevel 4, forced, class dev.zed.Zed, written to kwinrulesrc and loaded) cannot stop a new window from being activated: measured - Zed's window became the active window within 12 s with the rule in place. The rule was removed again and kwinrulesrc is as it was.
- The other standing way is the global level (kwinrc [Windows] FocusStealingPreventionLevel) raised to Medium or Extreme: it would change every program's windows on his desktop (a terminal-launched program without a token would no longer be focused), so it is his word, not ours.
- What works, per launch: a one-shot KWin script loaded just before Zed starts, which remembers the active window, and when a window of class dev.zed.Zed becomes the active one gives the focus back to the remembered window and unloads itself (a detached timer unloads it after 40 s if no Zed window comes, e.g. when the CLI hands the folder to a running Zed). Measured: before the launch the active window was com.anthropic.Claude; with `rust-ide-zed --background` the journal says "rust-ide-one focus guard: gave the focus back to com.anthropic.Claude" and the active window stayed it at 3, 6, 9 and 12 s; without it Zed was the active window at 12 s. The window still opens and is visible, as the author wants; his own opening (no --background) takes the focus as usual.
- It is an adapter behind a declared interface (src/desktop.rs, FocusAdapter; settings/desktop.json maps a desktop to an adapter): the launcher asks XDG_CURRENT_DESKTOP, names no desktop in its logic, and says when a desktop has no adapter.

About
: editor


<a id="rust-ide-window-behind-and-witness"></a>
### rust-ide-window-behind-and-witness

Date
: 2026-12-03

Brief
: The new Zed window opens behind the one he works in (his window raised above it); he saw an agent's rename through Zed's git gutter

Question
: Can the agent's window open behind his, and does he see an agent's edit land in Zed?

Found
: The window behind his (2026-12-03, KDE Plasma 6.8.2): after the focus guard gave the focus back, the author's own look found the new Zed window 'stayed top visible window on top of already opened one'. Measured with KWin's stacking order (a script reading workspace.stackingOrder): the new window sat above his. Tried in the guard script, in order: keep-below set and released on the new window (the stacking index read right after showed it above his window - no effect seen); slotWindowLower() on the new window while it is the active one (still above); raising the window he works in after giving it the focus (workspace.raiseWindow(previous)): the end state read by a separate script, 15 s after the launch, is Claude (his window, active) at the top of the Zed windows, the new Zed window one below it - behind the window he works in, still visible and mapped. The stacking order read inside the same handler is stale (it still showed the new window above); only a later read is true, so the guard's log no longer prints indexes. The author's own opening, without --background, is unchanged.
The author's own look (witness, 2026-12-03, through the Top's throwaway worktree demo-author-look): rust-ide-zed --trust --background asked no trust and did not take his focus; the rename through the bridge worked on the second try (the first returned 'content modified' while rust-analyzer indexed - the retry rule held): 4 occurrences in src/scale.rs, which he watched in Zed. He did not catch the exact moment (it happened too fast) but saw the change through Zed's git gutter: a yellow strip on the left marks the changed lines and shows what was there before - his words. So he sees an agent's edits after they happen, marked by Zed itself, with no work of ours; whether he can catch them live is not asked.

About
: editor


<a id="rust-ide-language-table-measured"></a>
### rust-ide-language-table-measured

Date
: 2026-12-03

Brief
: One table, every kind through the lazy front: toml (schema errors), nix, markdown, shell, json, yaml, make (lint); the bridge sent 'initialized' twice and nil exited

Question
: Can the lazy front serve every file kind in the features table from one table Zed and agents both read?

Found
: Measured 2026-12-03 on the lab (the lazy front, one table, every server through the same bridge):
- The table (settings/languages.json) maps a file kind to its server, its project rule and, for Make, its lint: rust (rust-analyzer, Cargo workspace), toml (Tombi 1.11.3), nix (nil), json (vscode-json-language-server), yaml (yaml-language-server), markdown (marksman), shell (bash-language-server with shellcheck on its PATH), make (checkmake, a lint: no server exists). All are in the locked nixpkgs (52 MiB for the new ones). Zed's settings are composed from it by the flake (each server's installed wrapper as its binary with no arguments of Zed's own, the language-server order, the extensions), the front has it compiled in, and the plugin's .lsp.json is rendered from it (rust-ide-front --print-lsp-json) and held equal by a proof: one owner, so what Zed shows is what agents get.
- Through the front, a file of each kind started its own server for its project only when touched: a TOML part of osfact with a misspelled key and its published schema (captured, pinned by a relative #:schema line) gets Tombi's 'packges is not allowed (jsonschema/key-not-allowed)'; a Nix file gets nil's 'Undefined name'; a Markdown file gets marksman's 'Link to non-existent document'; a shell script gets shellcheck's SC2086; broken JSON and YAML get their syntax errors; a Makefile gets checkmake's findings (phony targets) and no server starts; two kinds touched in one session started two bridges and no more. Nothing started in a session that touches none (tests/front.rs).
- A bug found on the way and fixed with a third carried patch (ours, not upstream's yet, patches/mcp-language-server-one-initialized.patch): mcp-language-server sends the LSP `initialized` notification twice, which strict servers take for a protocol error ('Unexpected initialized notification on state Ready') and exit on - nil did, so no Nix file got any answer until it was removed. The other servers tolerate it.
- Not measured / known limits: the bridge cannot send a server settings (mcp-language-server issue #41), so servers that need them for their schemas answer without: JSON and YAML get syntax errors but not SchemaStore schemas (a $schema key or a yaml-language-server modeline in the file still works; GitHub workflows get theirs in Zed, by Zed's own settings, not through the front). Zed installs the nix, tombi and marksman extensions from the settings (its log: installing extension ...); whether each server starts for an opened file in Zed was not read from its log. Tombi's remote schema pin (https) was not fetched in the proof (a relative pin stands in). The pinned schemas of tad's and idealkb's files do not exist: their owners publish them.

About
: agent-bridge


<a id="rust-ide-memory-kill-and-broker"></a>
### rust-ide-memory-kill-and-broker

Date
: 2026-12-03

Brief
: systemd-oomd killed the whole Claude cgroup at 31 of 31 GB RAM and 30 of 33 GB swap; the bridges now have one owner: a broker with one machine-wide budget, shared per project, idle-longest ended first

Question
: What ended the sessions at 14:13, and how do bridges get an owner and a limit (practice 48)?

Found
: The memory kill (2026-12-03 14:13, CET): systemd-oomd (journalctl -u systemd-oomd) marked the whole control group /user.slice/user-1000.slice/user@1000.service/app.slice/app-com.anthropic.Claude-57204.scope - the Claude desktop app and everything it started: every session, their bridges, the Zed servers and test builds - for killing 'due to memory used (31313190912) / total (33551179776) and swap used (30224003072) / total (33550233600) being more than 90.00%'; its swap use alone was 21 GB. RAM (31 GB) and the zram swap (31 GB) were both full. systemd-oomd kills a whole cgroup, so one session's excess takes every session with it. What the bridge log shows: two lines for that day, from the author's own look (a rust-analyzer family of about 1.05 GB); the broker's log did not exist yet (the per-session front logged to the same file only after its 20 s mark). The processes at 14:13 are not recorded anywhere, so the cause is NOT KNOWN beyond: the kill was of the cgroup that holds all sessions, and what this builder's runs left behind in that cgroup is the likeliest contribution - Zed servers of test launches (each a Zed process with its own rust-analyzer, left running when a test failed before ending them), concurrent language-server tests, cargo/clippy of fixtures. Practice 48 says exactly this: a thing a run starts, that run ends.
The design now (decision 2026-12-03-bridges-have-one-owner): one broker per user and machine (rust-ide-broker, src/broker.rs) owns every bridge; the sessions' fronts only ask it. One bridge per (project, server) shared by every session that asks (measured: two sessions on one project, one bridge); one machine-wide budget (RUST_IDE_BROKER_MEMORY_MIB, 8192 MiB to start, the lab's keeper's to set) counted by what each bridge holds now (proportional set size) and, while it is still loading (120 s), at least its declared estimate (rust-analyzer 2000 MiB; the table's memory_mib); a bridge that does not fit makes the one idle longest end first, a bridge in use never, and when only bridges in use are left the asker is told in words (measured: budget 2500 MiB, a second project's bridge ended the idle first one; the log says 'ended for the budget'); a bridge is ended after 20 idle minutes; the broker itself ends after 5 minutes with nothing to hold; every start, stop and tick is recorded (~/.local/state/rust-ide-one/bridge-memory.jsonl, with the server's name) and the broker writes its status (budget, used, each bridge's memory, idle and age) to ~/.local/state/rust-ide-one/bridges.json every 5 s and answers `rust-ide-broker --status` - the patrol's measure. A bridge outlives the session that asked for it (measured) until it is idle, so a session ending leaves nothing running of its own; the broker is no session's child after it is started.
Not measured: how the budget behaves with several real sessions at once; that the 8 GB figure suits the lab (it is a default for the keeper to change); Zed windows left open are not part of this broker (each window's owner and its end are the next item).

About
: agent-bridge


<a id="ide-threads-looked-around"></a>
### ide-threads-looked-around

Date
: 2026-12-03

Brief
: Zed runs many ACP threads per project with one rust-analyzer, but nothing outside Zed can start one unattended; the adapter's settings, hooks and our messaging are the unknowns

Question
: What would it take to run builders and code agents as ACP threads in one warm Zed per project, started by coordinators, and what is lost against desktop sessions?

Found
: WHAT IS OURS (rows of this base, read 2026-12-03).
- Topic 1 (rust-ide-zed-lsp-topic): Zed's side of ACP's LSP proxy, ojkelly/zed 2dc1c62 rebased onto the stable tag the cutting builds. Blocked by rust-ide-zed-rhizcut (rhizoid's zed-integration-cutting, rank 3 in rhizoid's backlog). Not started.
- Topic 2 (rust-ide-adapter-lsp-topic): a fork of claude-agent-acp with the tool pair lsp servers / lsp request. Not started; whether the adapter lets a tool call a custom client method is unread.
- Decision 2026-12-03-agents-through-zeds-rust-analyzer-by-our-topics (proposed): order cutting -> topics 1 and 2 -> integration-follows-releases -> our agent_servers setting. It says moving the fleet into Zed is "a different decision, not made here": this is that decision.
- The broker (decision 2026-12-03-bridges-have-one-owner): one per user, in no session's group, one machine-wide memory budget (8192 MiB default, the lab keeper's number), shares a rust-analyzer per project across sessions, ends the idle-longest first. It was the answer to the 14:13 CET memory kill (research rust-ide-memory-kill-and-broker): systemd-oomd killed the whole Claude app cgroup at RAM and swap over 90 percent - every session and everything they started.
- Windows: an agent's Zed window opens behind his and never takes focus (2026-12-03-agent-window-behind, -focus-by-desktop-adapter); a run's window is its own and closed by it (2026-12-03-a-runs-window-is-its-own, rust-ide-zed --close-mine); one folder trusted per agent (--trust).

WHAT ZED GIVES (Zed 1.30.2 from the locked nixpkgs, its CLI read 2026-12-03; Zed docs read 2026-12-03).
- One Zed process per user data folder; a second launch hands its paths to the running one (-n new window, -e existing, -a add). The CLI has no verb to start an agent thread.
- The agent panel runs many threads at once, each its own agent, context and history; a threads sidebar groups them by project; a thread can be isolated in a git worktree; Zed notifies when a thread waits or is done; follow mode shows each file the agent touches; a review pane shows every hunk it changed.
- From outside: zed://agent opens the panel; zed://agent?prompt= opens a new thread with the prompt filled in (PR #47959) but, since PR #50936, never sends it: the user reviews it, a guard against prompt injection from links. No route reaches an existing thread by session id (discussion #66184, open). So a program cannot today start a thread in a given project and have it work unattended - that is a third topic of ours.
- External agents start per thread as ACP processes (claude-agent-acp for Claude); the docs warn that restoring history, token display and similar depend on the agent.

WHAT THE ADAPTER GIVES (claude-agent-acp 0.114.0, its README read 2026-12-03): the Claude Agent SDK behind ACP - mentions, images, tool calls, edit review, terminals, stored sessions, MCP servers. NOT READ: whether it loads the user's settings, enabled plugins and hooks (ideal-agent's start and guard are a SessionStart and PreToolUse hook), whether skills and subagents work, which permission modes it offers.

WHAT A DESKTOP SESSION HAS THAT A THREAD WILL NOT (from this session's own tools, 2026-12-03): SendMessage and the linked-sessions note (how reports reach the starter), start_session, the app's task list and wrap-up box, the artifacts and browser pane, scheduled tasks, the usage display, and CLAUDE_CODE_SESSION_ID (what rust-ide-zed keys window ownership on).

VECTORS WEIGHED.
A. Desktop sessions stay; each asks the broker's shared rust-analyzer (what is built today). Light in memory already; the author does not see the work live; nothing new.
B. Threads in one warm Zed per project in focus, started by coordinators through a topic of ours (chosen, see the decision).
C. Our own headless ACP client (no window) that also serves the LSP proxy from the broker's rust-analyzer: agents share one server without Zed, but the author sees nothing live and we would write a second editor-side client; it rebuilds what Zed is.
D. Zed's remote server on localhost, headless, with threads attached: not known whether external-agent threads run without a window; more moving parts than B for a window the author wants anyway.
E. A Zed instance per agent (its own data folder): already rejected in 2026-12-03-a-runs-window-is-its-own - a Zed and a rust-analyzer each, the memory the crash taught us to share.

Sources
: zed-agent-panel-docs,zed-external-agents,zed-agent-url-prompt,zed-deeplink-safeguards,zed-thread-url-discussion,claude-agent-acp-repo,zed-lsp-patch-ojkelly,acp-pr-2154-lsp-proxy

About
: ide-threads


<a id="ide-threads-adapter-trial"></a>
### ide-threads-adapter-trial

Date
: 2026-12-03

Brief
: A Claude thread loads ideal-agent and rust-ide-one, runs ideal-agent's start, offers resume and bypassPermissions - but is not signed in: the desktop app's login does not reach it

Question
: Step 1 of the threads design: does a Claude thread (Zed's pinned claude-agent-acp) load our hooks and plugins, how is it guarded, started with a brief, and resumed?

Found
: THE TRY (2026-12-03, 16:03 CET). The adapter Zed's own registry pins for "Claude Agent" (claude-acp 0.114.0: the linux-x64 release of agentclientprotocol/claude-agent-acp, sha256 330fdfdc... checked; it carries its own Claude Code, 2.1.333) was started as an ACP agent over stdio in a throwaway worktree of rust-ide-one at origin/main, with the desktop app's session variables taken away, and sent initialize then session/new. This is what Zed sends when the author opens a Claude thread; Zed was not involved. The answers are in the material folder (adapter-session-new.jsonl, .stderr).

SETTLED, BY WHAT WAS OBSERVED.
- Plugins and skills load in a thread. session/new offered 67 commands, among them all 14 ideal-agent skills and rust-ide-one:rust-ide, because the adapter starts its Claude with settingSources user, project and local (read in the binary) and the user's ~/.claude/settings.json enables ideal-agent@ideal-agent and rust-ide-one@rust-ide-one.
- ideal-agent's start runs in a thread. Its SessionStart hook wrote the thread's state file (~/.local/state/ideal-agent/sessions/SESSION_ID: "role ?", "kept first-prompt"), as it does for a desktop session before the first prompt names the role. A thread's first prompt carrying the Role/Name/Also/Brief header is therefore enough for the start; no change to ideal-agent is needed for the start to reach it. The file was removed after the try.
- A thread has its own session id (the ACP session id is the Claude session id, 3725afd9-... here); its permission modes are default, acceptEdits, plan, auto (the one it starts in) and bypassPermissions.
- Resuming is offered: the adapter advertises loadSession, and session resume, list, fork, close and delete. Zed reloads threads from history for an agent that offers loadSession.
- A thread is NOT signed in. The adapter reported authStatus "Not logged in" and offered no models. The desktop app signs its sessions in through the host (no ~/.claude/.credentials.json exists on the lab); that does not reach an adapter Zed starts. A Claude thread in Zed needs its own sign-in once, on this machine: the author's to do.

NOT SETTLED, NEEDING THE SIGN-IN.
- Whether the guard (ideal-agent's PreToolUse hook) refuses inside a thread: a hook on a tool call needs a model turn. Expected yes, since the same settings load it; not observed.
- Whether a thread is resumed after Zed restarts: offered, not tried.
- Whether CLAUDE_CODE_SESSION_ID reaches the thread's commands (rust-ide-zed keys window ownership on it): the name is in the adapter, not observed.

STARTING A THREAD WITH A BRIEF, IN STOCK ZED. Not unattended: zed://agent?prompt= fills the prompt and Zed never sends it unread (PR #50936), and Zed's CLI has no verb for it (zeditor 1.30.2 help). In stock Zed the author starts it: one Enter on a pre-filled prompt. Unattended start remains topic 3 (ide-threads-zed-start-verb). The try also shows the adapter speaks ACP to any client, so that topic is the only missing piece between a coordinator and a thread.

Sources
: claude-agent-acp-repo,zed-deeplink-safeguards

About
: ide-threads

Material
: research/ide-threads/2026-12-03/


<a id="ide-threads-thread-login-and-peers"></a>
### ide-threads-thread-login-and-peers

Date
: 2026-12-03

Brief
: The author's Zed thread is not signed in (empty API key, no credentials); its roles load without login; a thread joins the desktop sessions' peer list, so they can address it

Question
: Where does a Zed thread's login come from, and what does a thread change for the desktop app's sessions?

Found
: THE AUTHOR'S THREAD (opened 2026-12-03 16:41 CET in rust-ide-zed on rust-ide-one; Zed downloaded the pinned claude-acp 0.114.0 into its data folder). He saw no sign-in and took the thread as signed in because it showed ideal-agent's roles. Read 16:4x, without printing or copying any secret (names of variables and keys only; one value's length):

WHERE ITS LOGIN COMES FROM: NOWHERE YET. Zed starts the adapter with ANTHROPIC_API_KEY set and EMPTY (length 0; Zed's own process has no such variable, no shell file sets it). There is no ~/.claude/.credentials.json and no CLAUDE_CODE_OAUTH_TOKEN. The same Claude the adapter carries, run headless in a throwaway folder with that environment, says "claude auth status": loggedIn false, authMethod none, and a one-word prompt returns "Not logged in · Please run /login". The adapter's log in Zed shows the same "no identity signal" as the headless try. Zed's "Authenticating ... AuthenticationError ... didn't receive login redirect" lines at 16:40-16:41 are Zed's own zed.dev account (client 0), not Claude. The roles he saw are the thread's command list, which loads with no login (research ide-threads-adapter-trial). He will see the refusal on his first message. The thread offers no /login command and the adapter no auth method, so the sign-in is the installed Claude's own "claude auth login", once, in a terminal; where it then keeps the login (a credentials file under ~/.claude is Claude Code's way on Linux) and whether desktop sessions read it is not known.

WHAT A THREAD CHANGES FOR DESKTOP SESSIONS (observed):
- It registers in Claude Code's live-session registry (~/.claude/sessions/PID.json, kind interactive, entrypoint sdk-ts, name rust-ide-one-b8, with a messaging socket and a key file, not read) and so appears in every desktop session's peer listing beside them. Desktop sessions can therefore address a thread by name; whether a thread can send back was not tried (it is not signed in, and it is the author's).
- ideal-agent's start wrote its state file (role ?, kept first-prompt), as for any session.
- ~/.claude.json, which desktop sessions also write, was rewritten at its start (three backups in ~/.claude/backups at 16:4x). No harm seen; concurrent writes were not tested.
- Nothing else: no transcript (no message sent), desktop sessions' processes unchanged.

SESSION ID: a desktop session's Claude process does not carry CLAUDE_CODE_SESSION_ID in its environment, yet its tool commands do - Claude Code sets it for them; the thread runs the same Claude Code, so its commands most likely get it too. Inferred from that, not observed in a thread.

STILL WAITING ON A SIGNED-IN THREAD: the guard on a tool call; resume after Zed restarts (the adapter offers loadSession; nothing to reload yet); the session id observed.

Sources
: claude-agent-acp-repo

About
: ide-threads


<a id="ide-threads-claude-agent-dropped"></a>
### ide-threads-claude-agent-dropped

Date
: 2026-12-03

Brief
: Claude Agent vanished because rust-ide-zed writes Zed's settings.json whole at each launch, dropping the agent_servers entry Zed wrote; restored, and declared in settings/zed.json

Question
: Why did the author's Zed say 'Custom agent server claude-acp is not registered', and how does a launch never break it?

Found
: WHAT HE SAW (2026-12-03, about 16:52 CET): "Custom agent server `claude-acp` is not registered" in his Zed's threads pane.

THE CAUSE (read from the files and Zed's log, 16:5x). When the author added Claude Agent from Zed's ACP registry (16:41), Zed recorded it in its settings file as agent_servers.claude-acp = {type: registry} (Zed's onboarding and registry code write exactly that; its all-settings reference: registry agents use "type": "registry"). rust-ide-zed writes Zed's settings.json whole on every launch from the composition's zed-settings.json (src/launch.rs, prepare: a new file renamed over the old). A launch at 16:51:17 (a new Zed start in the log; not this research's trial, which never launched Zed or wrote its settings) replaced the file and dropped the entry; the restored workspace's Claude thread then named an agent no setting declares. Zed's issue #50807 shows the same message from a start-up race; here the cause is plainer - the entry was gone from the file (settings.json at 16:51:17 had no agent_servers).

RESTORED: the entry written back into his live settings.json at 16:5x (atomically, as the launcher writes), so his running Zed reloads it.

MADE LASTING (branch research-lead/claude-agent-declared, for the builder to land): settings/zed.json declares agent_servers.claude-acp {type: registry}, so the flake's zed-settings.json carries it (built and read: it does) and no launch drops it; proof tests/agent_servers.rs reads the installed zed-settings.json (fails before install, as measured).

THE WIDER GAP: any setting the author changes inside Zed (a font, a theme, an agent, a key) is dropped at the next rust-ide-zed launch, because the launcher writes the whole file. Declaring each in settings/zed.json is the composition's way (one owner of the settings), but the author is not told his change was lost.

Sources
: zed-external-agents

About
: ide-threads


<a id="ide-threads-signed-in-checks"></a>
### ide-threads-signed-in-checks

Date
: 2026-12-03

Brief
: Signed in, a thread resumes from a fresh process, is refused by ideal-agent's guard, has its session id in commands, and messages desktop sessions both ways when modes match

Question
: Step 1's checks that needed a signed-in thread: the guard, resume, the session id, messaging both ways, and the desktop sessions

Found
: THE RUN (2026-12-03, 16:5x-17:0x CET), after the author signed in once (claude.ai, 16:48). Headless: the adapter and Claude that Zed installed (claude-acp 0.114.0) driven over ACP by a fixed sequence of lines, in a throwaway rust-ide-one worktree, with Zed's environment (an empty ANTHROPIC_API_KEY, the desktop app's variables taken away). A first session was made by that Claude in print mode with a chosen id; then a fresh adapter process loaded it (session/load), set its mode and ran two turns. Everything it made was removed after (its transcript, ideal-agent's state file, the worktree, the run folder).

SETTLED, OBSERVED:
- Resume: a fresh adapter process loaded the session and replayed its transcript (the first prompt and its "ready"), then continued with new turns - twice, from two processes. This is what Zed does when it reopens a thread after a restart; Zed's own reopening was not watched.
- The guard holds inside a thread: ideal-agent's PreToolUse guard (0.3.94) refused `python3 -c "print(41+1)"` with its usual words; the command did not run. A push to main was deliberately not used as the probe, so that a guard that failed could do no harm.
- CLAUDE_CODE_SESSION_ID reaches a thread's commands: `echo SID=$CLAUDE_CODE_SESSION_ID` printed the thread's own session id. rust-ide-zed's window ownership works for threads as it is.
- Messaging works both ways when the permission modes match. Desktop session -> thread: held and then expired undelivered while the thread was in its default mode (the desktop session runs in bypassPermissions); delivered and quoted by the thread once it was set to bypassPermissions. Thread -> desktop session: the thread found the desktop session by ListAgents and SendMessage delivered its words ("thread 624ea0d8 here: hello from a Zed thread"). A thread is a peer like any session.
- A permission request is a request to the client: in a mode that asks, a thread waits for its client's answer (Zed shows Yes/No); a coordinator-started thread must run in a mode that does not ask, as desktop sessions here do.
- The desktop sessions: the sign-in is the same account and organization as theirs (compared, not printed); ~/.claude/.credentials.json is new, mode 600, written at the sign-in; ~/.claude.json still parses after both kinds wrote it; every desktop session kept working and listed; threads appear in their peer lists.

NOT TRIED: a subagent inside a thread; Zed's own window reopening a thread after a restart; two desktop and thread sessions writing ~/.claude.json at the same moment.

Sources
: claude-agent-acp-repo

About
: ide-threads


<a id="zed-settings-layers"></a>
### zed-settings-layers

Date
: 2026-12-03

Brief
: Zed reads a global_settings.json below the user's settings.json, per key: the composition can write defaults and leave his file his

Question
: Does Zed have layers of settings, so ide-one writes defaults and the author's own settings override them per key, as VS Code's do?

Found
: Zed 1.30.2 recompute_values merges, later winning per key (objects key by key): built-in default.json, extension settings, the GLOBAL settings file (paths::global_settings_file = config_dir/global_settings.json, watched live), the user's settings.json then its release-channel and OS sections, the active profile, the server's. With --user-data-dir the config dir is DIR/config, so the layer is rust-ide-one/zed/config/global_settings.json beside his file. Zed's UI writes only settings.json. So the composition's settings go in the global file and his file is wholly his: rung 1, no topic. Not measured here: that Zed's UI shows his key over ours in a live window (read from source; a second Zed cannot start while the author's runs). Unknown-key behaviour: the JSON schema denies unknown fields (editor warnings in the file); not needed, the layer keeps comments out of his file.

Sources
: zed-settings-store-v1-30-2

About
: editor


<a id="c-kernel-dts-kconfig-servers"></a>
### c-kernel-dts-kconfig-servers

Date
: 2026-12-03

Brief
: C by clangd from a database made of kbuild's own .cmd records, devicetree by nixpkgs dts-lsp, Kconfig by kconfig-lsp: what each gives agents and Zed

Question
: How do agents get references and rename for kernel C, devicetree and Kconfig, without grep and sed, under the broker's budget?

Found
: C: clangd (nixpkgs clang-tools 21.1.8) with --background-index at low priority, -j=2, pch on disk. Its compilation database comes from the kernel build itself: kbuild leaves a .NAME.o.cmd beside every object (savedcmd_ = the exact command, source_ = the file); rust-ide-compdb (Rust, src/compdb.rs) turns them into compile_commands.json for exactly the config built. bear was weighed and not chosen (it needs the whole kernel built again under it); the kernel's own gen_compile_commands.py reads the same files but is Python (practice 21). Measured on a walleye worktree at the drv commit (O= built for drivers/soc/qcom and drivers/clk/qcom, 275 compiles): clangd 453 MiB proportional after start, 586 MiB peak resident after 100 files indexed and renamed; first references on qcom_cc_really_probe (100 files) 136 s with the index cold, 5 s warm; clangd refuses a rename over 50 files by default (--rename-file-limit=500 set). A full-tree figure (4500 compiles) is not measured: the declared 1000 MiB is the measure of the subset with headroom, and the broker re-measures. Devicetree: nixpkgs dts-lsp 0.1.7 (igor-prusov): definition, references, rename, document symbols; no hover or workspace symbols, so the bridge's by-name definition and references fail on it; a label is followed by renaming it. The better server, kylebonnici/dts-lsp (workspace symbols, diagnostics, devicetree-org and Zephyr bindings, Linux naming checks; the one Zed's devicetree extension runs), is not in nixpkgs and its npm package is unpublished: packaging it from source is the follow-up. Kconfig: nixpkgs kconfig-lsp 0.4.0: definition, references, hover, completion, rename, symbols - more than highlighting; Zed's kconfig extension is a grammar only and registers no server, so Zed gets highlighting and agents get the server. Zed: clangd is Zed's own C server (our wrapper replaces it), the devicetree extension's dts-language-server id is pointed at our wrapper.

About
: editor


<a id="kernel-tools-how-they-are-used"></a>
### kernel-tools-how-they-are-used

Date
: 2026-12-03

Brief
: How kernel developers and maintainers use clangd, cscope/Elixir, checkpatch, sparse, smatch, W=1, dtbs_check, Coccinelle, kernel-doc and b4 today, read from v7.3 and the docs

Question
: What do the world's kernel workflows do with these tools, which are asked of an agent by the kernel's own rules, and which already run in our lanes?

Found
: Navigation: the usual setup today is clangd on a compile_commands.json made after a build (the kernel's own gen_compile_commands.py, run by `make compile_commands.json`); cscope, ctags and gtags (`make cscope tags gtags`) are the older way and still in teaching material; Bootlin's Elixir is the web cross-reference of every tag, including Kconfig and devicetree, with a REST ident query - for versions and trees not on disk. Our rust-ide-compdb already makes the database from kbuild's .cmd records, so none of the three needs a place in the IDE beyond clangd.
What a maintainer asks of a patch (v7.3): checkpatch.pl (Perl) on every patch; a W=1 build; sparse (`make C=1`, which runs sparse on the compile's own flags plus the arch's CHECKFLAGS); for SoC devicetrees no new `dtbs_check W=1` warning (maintainer-soc-clean-dts.rst) and `dt_binding_check` for bindings; kernel-doc comments checked by the W=1 build; Coccinelle's 76 in-tree semantic patches through `make coccicheck` (report, patch, context or org mode); get_maintainer.pl for recipients; b4 to prepare and send (`b4 prep --check` runs checkpatch per patch, the command replaceable by a config key; `--auto-to-cc` runs get_maintainer). smatch (Dan Carpenter) is the heavier cross-function analyser; clang-tidy and the clang analyzer have `make clang-tidy` and `make clang-analyzer` on the compilation database, with no .clang-tidy in the tree. Bots run the same on the lists (0-day, patchwork checks) and, since March 2026, Google's open-source Sashiko reviews patches with an LLM, locally too (`sashiko review RANGE`), which maintainers keep optional.
What the kernel asks of an agent (v7.3, Documentation/process/coding-assistants.rst, generated-content.rst): never a Signed-off-by from an agent; an `Assisted-by: LLM [tools]` trailer naming the analysis tools that were used (coccinelle, sparse, smatch, clang-tidy, not git, gcc, make or an editor); a fix must build, pass checkpatch, name recipients with get_maintainer.pl, say what could not be tested, and the agent never sends anything itself. Our commits carry a Co-Authored-By trailer, which checkpatch already flagged in the walleye lane's own runs (log 2026-11-27-walleye-builder-s2-type-topic).
What already runs in our lanes: the walleye lane builds with LLVM=1 and W=1 in the Nix sandbox (lab-tools bringup kernel.nix), runs `lpoco-bringup dt-check binding|dtbs` (dtschema in a pinned container) and checkpatch --strict by hand in builders' sessions - recorded in research text only, not as a check anyone can run or a gate that refuses; Coccinelle, sparse, smatch, cscope and Elixir are not used; b4 is the distro package.
The tools' languages (the practice-21 question): checkpatch, get_maintainer, checkstack: Perl. coccicheck and tags.sh: bash. gen_compile_commands.py, checkkconfigsymbols.py, spdxcheck.py and (now) kernel-doc: Python, and dt-schema: Python. spatch is OCaml but 73 of the 76 in-tree .cocci files use `script:python` for their report text. sparse and smatch: C. b4: Python (distro package).

Sources
: src-kernel-coding-assistants,src-kernel-soc-clean-dts,src-kernel-coccinelle-doc,src-kernel-sparse-doc,src-b4-prep-docs,src-bootlin-elixir,src-kernel-clangd-setups,src-sashiko

About
: ide-kernel-tools

Material
: research/ide-kernel-tools/2026-12-03/


<a id="kernel-checks-measured"></a>
### kernel-checks-measured

Date
: 2026-12-03

Brief
: checkpatch on the working tree's diff reports only changed lines in compiler-style form; the pinned nixpkgs has every tool; Zed has no problem matcher and no way for us to ship tasks for C

Question
: Which kernel checks can be run per file, in what output shape, from what the composition already holds, and what does Zed let us attach?

Found
: Measured with v7.3's checkpatch.pl (perl, --no-tree) on a scratch repository: one line per finding, `FILE:LINE: LEVEL:TYPE: message`, exit status 1 when it finds anything - the compiler-style line clangd, gcc, clang, sparse and smatch also print, so one parser serves all. Given the working tree's diff on standard input with --showfile, it reports only the lines the change added, numbered in the new file (an old problem on line 6 was not reported, the two new ones on lines 11 and 12 were); given the whole file with -f it judges legacy lines too. That is the inline signal worth having: what the maintainers will see of this change.
sparse's command in the kernel is `$(CHECK) $(CHECKFLAGS) $(c_flags) file` - the compile's own flags, which rust-ide-compdb already has from the .cmd record; the arch's CHECKFLAGS (arm64: -D__aarch64__) are not in it. Not known yet: whether sparse 0.6.4 runs on the LLVM=1 flags without noise, and whether `make C=2 file.o` checks without recompiling.
The pinned nixpkgs (c56a87d8, nixos-26.05) has coccinelle 1.3.1 (OCaml, built with pyml so its Python scripting works), sparse 0.6.4-unstable-2024-02-03, smatch 1.74, cscope 15.9, universal-ctags 6.2.1, global 6.6.14, b4 0.15.2, clang-tools 21.1.8, dtc 1.7.2, dt-schema 2026.04, efm-langserver 0.0.56, dts-lsp 0.1.5, bear 4.0.4; checkpatch.pl and get_maintainer.pl are not packaged but are files of the kernel tree itself (read from the tree being worked on, so they match its rules).
Zed: a task runs a command in the terminal with ZED_FILE and friends; there is no problem matcher, so a task's output never becomes diagnostics. Diagnostics inline come only from a language server, and a new server is registered by an extension (rung 2), which our composition has none of and cannot yet ship (extensions are installed by id from the store: DESIGN.md row 727). An extension may ship tasks only for a language it defines (zed-industries/zed discussion 64026), so tasks for C are not an extension's; Zed reads a global tasks.json (the author's file) and a worktree's .zed/tasks.json.

Sources
: src-zed-tasks-docs,src-zed-extension-tasks-64012,src-kernel-sparse-doc

About
: ide-kernel-tools

Material
: research/ide-kernel-tools/2026-12-03/


<a id="sashiko-free-and-where-it-sends"></a>
### sashiko-free-and-where-it-sends

Date
: 2026-12-03

Brief
: Sashiko is free software (Apache-2.0) but each review sends code to a paid model provider; Gemini (Google) by default, Claude, local-compatible endpoints or agent CLIs possible

Question
: Is Sashiko free, and where does the author's code go when it runs?

Found
: Read from Sashiko's README and licence file on 2026-12-03 (github.com/sashiko-dev/sashiko, v0.9.7). Free: the tool is open source under the Apache License 2.0, installed by `cargo install sashiko` (Rust 1.90+, Git); `sashiko review [RANGE]` reviews commits straight from a local git checkout, with no daemon or database, and leaves the working tree untouched; a local run keeps each request and answer under $XDG_DATA_HOME/sashiko so `--resume` replays them. Not free: it needs a model provider's API key and its README warns that multi-stage reviews 'can incur significant API costs'. Where the code goes: 'Sashiko sends patch data and relevant surrounding files/history from your repository to your configured LLM provider'. The default provider is Gemini, so by default the author's code goes to Google's service. Other providers it lists: Claude, OpenAI-compatible endpoints (which may be a model on a machine of ours), AWS Bedrock, Vertex AI, and the Claude Code CLI, GitHub Copilot CLI and other agent CLIs. Its benchmark (76.6% of known Linux bugs found, Gemini 4 Neon, high effort) is Google's own figure on its own model. It is a Rust program with Linux review prompts built from Chris Mason's; maintainers keep it optional (LWN 1064830).
Trial, then: one run on a patch that is already public (a series on lore, so no private code leaves), with the provider the author picks - the Claude Code CLI provider keeps the code with Anthropic, to whom our agents already send it; Gemini only for public patches, or if he chooses it. Measure the tokens or cost and what it finds that checkpatch, a W=1 build and dtbs_check did not. A private topic is never sent to a provider the author did not name.

Sources
: src-sashiko

About
: ide-kernel-tools


<a id="kernel-pack-prior-art"></a>
### kernel-pack-prior-art

Date
: 2026-12-03

Brief
: VS Code profiles and extension packs, Emacs layers and modules bundle a domain's tools as one declared, switchable unit; which words are taken in our commons

Question
: How do others package a domain's tools into an IDE, what do they call it, and which words are free here?

Found
: How others bundle a domain's tools into an editor. VS Code: a PROFILE is a named set of settings, extensions and layout for one workflow (read: its docs, 2026-12-03); an EXTENSION PACK is an extension whose manifest only lists other extensions to install together; a DEV CONTAINER (devcontainer.json) declares the environment, extensions and settings for one project in one file. Emacs: Spacemacs LAYERS and Doom MODULES each bundle the packages, configuration and key bindings for one language or purpose, switched on by one line in a list. JetBrains: a PLUGIN per language, installed from one place. Eclipse: a PERSPECTIVE arranges the tools for one job (its C/C++ and Linux Tools ones are the kernel's). (The last three and the pack and container manifests are from the tools' well-known design, not re-read today.) What they share: the bundle is declared once, names its parts, and is switched on as one thing; none of them makes a second editor.
Word collisions in our commons, looked up: 'layer' is taken (Zed's settings layers in this base, 13 uses; lab-tools' [layer.kernel] and lpoco-layer); 'profile' is Zed's and VS Code's own word for a saved set of settings; 'module' is the kernel's and Rust's; 'plugin' is the Claude plugin, 'extension' is Zed's; 'console' is the serial console in the lab (console/readable, kmscon); 'pack' is free in this base (0 uses in decisions, parts and DESIGN.md) but lab-tools has `image pack` as a verb and Sashiko has a notes-pack. 'ide-one' is one letter from 'idea-one', the author's new direction (he asked to be reminded of it). The '-one' suffix is the commons' family mark (rust-ide-one, logik-one, one-research): it says 'the one composed whole', which a pack is not.
What our parts say about packaging: the Claude plugin is the agents' one keyhole (one MCP front, one broker with one memory budget; the 2026-12-03 out-of-memory incident came from many servers per agent), the language table is the one owner of kinds and servers (the plugin's .lsp.json and Zed's settings are rendered from it and held equal by proofs), and Zed's customization ladder puts declared files first and one extension of our own second.

Sources
: src-vscode-profiles

About
: ide-kernel-tools


<a id="arch-package-how-it-stands"></a>
### arch-package-how-it-stands

Date
: 2026-12-07

Brief
: rust-ide-one is a per-user nix install, not an Arch package: no needs declared to pacman, no teardown, no clean test; Arch is at or ahead of every pin; 5 pieces need packages of ours

Question
: Is rust-ide-one packaged right for Arch, by the osctrl-arch way, and why is nix used at all?

Found
: rust-ide-one is not an Arch package: it is a per-user nix install (nix run .#install builds the composition into a gc root under ~/.local/share and links into ~/.local/bin, fonts and user units). Against the osctrl-arch way it meets none of the four marks: no need declared to pacman (about 20 programs come from the nix store, a second owner beside pacman - zed and rust-analyzer are installed twice on the lab machine); setup by links an install app makes, the timer enabled by a hand-made link in timers.target.wants, not by files the package owns; no teardown at all; no clean-install test (proofs run on a staging install, CI checks the base only).
Why nix was chosen (decisions 2026-12-03-every-answer-from-its-owner, 2026-12-02-zed-through-our-rhizcut): flake.lock as the one owner of versions, a user build with no root, patches carried, and pacman's zed rejected for "no place for our topics, and root to install". Measured 2026-12-07: Arch is at or ahead of the pin for every piece both have (zed 1.31.0 against 1.30.2, rust-analyzer 20261130 against 2026-11-23, tombi 1.11.4 against 1.11.3), so the pin buys exactness, not freshness. A PKGBUILD carries patches (osctrl-arch, every Arch package with a prepare()), so "no place for our topics" does not hold for a package of our own; root is needed once, for pacman, which is the owner. The nix way's own costs: host-gpu.json and LD_LIBRARY_PATH so nix's Zed finds the host Vulkan (shadowing the host's libraries for everything Zed starts), and two stores.
Five pieces are in no Arch binary repository: the patched mcp-language-server (AUR has it unpatched), nil, dts-lsp, kconfig-lsp (not in the AUR either), checkmake (AUR). They need packages of ours.
The cargo tools the author asked about were weighed by one-research #15 (docs/needs.md): system-deps only checks pkg-config libraries at build; cargo-dist installs dependencies on CI build machines only; cargo-deb and cargo-generate-rpm turn a crate into a .deb or .rpm whose needs apt or dnf satisfy; cargo-aur writes a PKGBUILD for a binary release with dependencies by hand. None replaces pacman or nix: nobody has made cargo an OS package manager, and one-research rejected doing so (one owner per fact: the distro package). For Arch the PKGBUILD is the declaration; cargo-aur adds nothing a hand PKGBUILD lacks.

Sources
: osctrl-arch-packaging,one-research-needs,aur-rpc-2026-12-07

About
: arch-package

Material
: research/arch-package/2026-12-07/


<a id="references-none-causes"></a>
### references-none-causes

Date
: 2026-12-24

Brief
: Agents' calls by name got no answer for five causes: a kept or never re-read folder, types-only search, Type::name unmatched, no readiness, scripts unread

Question
: Why do references and definition return nothing in fresh worktrees, and once start in a deleted one?

Found
: Counted in part of the agents' own transcripts of 2026-12-14 to 12-24 (the scan was ended before the last files; forked sessions repeat some calls): of 149 calls by name 86 were answered and 63 were not - 26 refused ("No project known yet"), 16 sent to a deleted worktree ("the bridge starts: No such file or directory"), 18 told none or not found (some of them rightly, not told apart), 3 given up after 300 s. Reproduced on fixtures with rust-ide-one 0.1.2 and mcp-language-server 0.1.1-2, each cause alone:
1. The front kept the project last worked in and asked it before the caller's folder: a deleted worktree was asked, or, while its server still ran, answered for.
2. The caller's folder was the one the session started in, read once; and a repository with no Cargo.toml at its root (google-walleye-lab: procedures/steps, tools/*) had no project at all. Claude Code tells an MCP server only the project's folder; a PreToolUse hook gets the folder of the moment (cwd) and may change the call (updatedInput) - seen working in a real session, Claude Code 2.1.354.
3. rust-analyzer's workspace/symbol searches types alone by default (workspace.symbol.search.kind = only_types) and falls back to all symbols only when no type matches at all, loosely: beside a type RouterTable, `route` was "not found" in any project, fresh or not. The limit of 128 cuts exact names off as well.
4. The bridge split names on "." only, so `Phone::ready` never matched.
5. The bridge's wait for readiness was one second of sleep: a call made while the workspace loaded said "No references found". rust-analyzer says when it is done (experimental/serverStatus, quiescent) to a client that declares it.
Scripts with their manifest inside (rust-script's cargo block, procedures/*.rs) are read by no rust-analyzer: said plainly now, with the lines where the name stands.

Sources
: mcp-language-server

About
: agent-bridge


<a id="worktrees-in-one-server"></a>
### worktrees-in-one-server

Date
: 2026-12-24

Brief
: Two lab-tools worktrees in one rust-analyzer hold 2.1 GiB, one alone 1.6: a second worktree costs about 0.5 GiB and 22 s, not 1.6 GiB and 67 s

Question
: Can one rust-analyzer serve several worktrees of a repository, and what does it save?

Found
: rust-analyzer 20261221 with one or two workspace folders (builder worktrees outside-login-check and shared-parts-debian-parts of lab-tools), once each on a loaded machine (load about 50), 2026-12-24: one folder ready after 67 s holding 1658 MiB; two ready after 89 s holding 2118 MiB (RAM and swap). workspace/symbol for Repository gave one symbol in each worktree, told apart by path. Limits: build scripts and proc macros were off, so real sizes are larger and the proc-macro servers are not counted; one run each; whether references stay in one worktree, and what a manifest change in one costs the other, was not tried. rust-analyzer reads its folders at the start; adding one later goes by workspace/didChangeWorkspaceFolders (not tried).

About
: agent-bridge

Material
: research/agent-bridge/2026-12-24/


<a id="first-answer-measured"></a>
### first-answer-measured

Date
: 2026-12-24

Brief
: First references in a fresh worktree, load 40 to 48: 102 s (walleye) and 109 s (lab-tools) with an empty build folder, 16 s and 18 s with the repository's shared one

Question
: How long does an agent wait for its first answer in a fresh worktree, and why?

Found
: google-walleye-lab, procedures/steps, on the lab at load about 40, 2026-12-24, one run each. rust-ide-one 0.1.3 as released: 39 s; another run none within 85 s. The change, first worktree with an empty cache: 102 s. A second worktree never opened before, same cache: 16 s. The next call in an open workspace: 1 s. While waiting cargo compiled proc macros (serde_derive, binrw_derive): each worktree had an empty build folder of its own. Asked meanwhile, the bridge waits and past 150 s says not ready yet, never none. Also seen: rust-analyzer 2026-12-21 calls every workspace-level key of the user's rust-analyzer.toml an 'unexpected field' and applies it (config.rs, GlobalWorkspaceLocalConfigInput::FIELDS lists the global and local levels only). lab-tools (its whole workspace), load 45 to 48: 109 s with an empty cache, 18 s for a second fresh worktree.

About
: agent-bridge


<a id="one-server-measured"></a>
### one-server-measured

Date
: 2026-12-24

Brief
: One rust-analyzer held three lab-tools worktrees in 1.8 GiB, one alone 2.0; a worktree joins in 4 to 11 s, and references stay in their own worktree

Question
: Can one rust-analyzer serve all worktrees of a repository, joined and left while it runs, each answered from its own files?

Found
: lab-tools, three fresh worktrees of one commit, our settings (build scripts and proc macros on, no check), RAM and swap of the server and its proc-macro servers, a quiet machine (load 0.3), one run, 2026-12-24. Start with one: ready after 14 s, 1855 MiB, 2024 after the answers. A second by workspace/didChangeWorkspaceFolders: 4 s, 1665 MiB, 1671 after. A third: 11 s, 1609 MiB, 1758 after. The second removed: 5 s, 1748 MiB, 1819 after. The struct Repository was found once per worktree, each with 3 references, all in the same worktree; after the removal the second's was gone. The night before two worktrees of different commits held 2118 MiB against 1658 for one (load 50, macros off). Servers of their own: 1.6 to 2.0 GiB each. Not tried: worktrees far apart, a changed manifest in one while another asks, memory after many joins and leaves. mcp-language-server cannot be shared: its stdio server (mcp-go 0.25.0, server/stdio.go) answers one message at a time, its watcher holds one workspacePath, and it opens every file of it.

About
: agent-bridge

Material
: research/agent-bridge/2026-12-24/

Supersedes
: worktrees-in-one-server


<a id="lsp-clients-surveyed"></a>
### lsp-clients-surveyed

Date
: 2026-12-24

Brief
: No ready program shares one server among worktrees with callers kept apart; the protocol's framing and types come from rust-analyzer's own crates, lsp-server and gen-lsp-types

Question
: What do others have for sharing one rust-analyzer among many worktrees, and for speaking LSP as a client in Rust?

Found
: Read from their sources and crates.io on 2026-12-24.
Programs:
- lspmux 0.3.0 (codeberg.org/p2502/lspmux, formerly ra-multiplex; last commit 2026-03-11; EUPL-1.2): shares one server among editors with the same root. Its key is server, arguments, environment and ONE workspace root (src/instance.rs, InstanceKey); more than one workspace folder is "not supported" (src/client.rs, select_workspace_root); it drops the server's own requests. Worktrees would still get a server each.
- mcpls 0.11.0 (github.com/bug-ops/mcpls; commits the same day; MIT or Apache-2.0; 180,000 lines of Rust): MCP to LSP, 31 tools, waits for indexing. Roots are fixed at the start: its open issue 986 says workspace/didChangeWorkspaceFolders is never sent. Answers are not kept to a caller's worktree.
- agent-lsp 0.30.1 (github.com/blackwell-systems/agent-lsp; 2026-12-23; Go, MIT): can add and remove a folder while it runs, by a tool the agent calls; the folder is the session's, answers are not kept to a caller's worktree, and no rust-analyzer status or check on demand is read. Its shared daemons are one per root and language too (internal/lsp/manager.go, FindRunningDaemon(rootDir, languageID)).
Crates:
- lsp-server 0.10.0 (rust-analyzer's own; 2026-10-08; MIT or Apache-2.0): Message, Request, Response, Notification and their framing, Message::read and Message::write over any reader and writer, no async. Fits a client as well as a server.
- gen-lsp-types 0.11.0 (2026-07-28; MIT): the types generated from the official metamodel; rust-analyzer uses it since it left lsp-types.
- lsp-types 0.97.0: no release since 2024-06-04. async-lsp 0.2.4 (2026-04-24): has a client main loop, but on lsp-types 0.95 and an async runtime, which our broker, made of threads, has not. tower-lsp-server: servers only. lsp-client and async-lsp-client: under 300 downloads in three months, last released 2025.

About
: agent-bridge


<a id="shared-build-folder-lies"></a>
### shared-build-folder-lies

Date
: 2026-12-24

Brief
: In a build folder that worktrees share, cargo gives one worktree's check result and build script output for another's crate of the same name

Question
: Is one cargo build folder for all worktrees of a repository safe?

Found
: No. Found by the review of 0.2.0 and reproduced on 0.1.4, 2026-12-24. Through the tools: a fresh worktree whose code does not compile (E0382) was answered 'No diagnostics found' after the other worktree's check had passed (tests/by_name.rs, a_sound_and_a_broken_worktree_are_each_told_their_own_truth_in_every_order). With cargo alone (1.100): two folders with a crate of one name, a build.rs each, one CARGO_TARGET_DIR: the second got the first's generated file, under the same hash. Cargo names a workspace's own crate by its place inside the workspace, not by the workspace's path, and judges it by the files' times. Of our repositories lab-tools (osfact/build.rs) has such a script. Crates from a registry are the same for all.

About
: agent-bridge
