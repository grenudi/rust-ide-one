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
