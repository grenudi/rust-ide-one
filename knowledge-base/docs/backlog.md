<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="rust-ide-acp-lsp-upstream"></a>
### Agents work through Zed's own rust-analyzer: ACP's LSP proxy (PR #2154, lsp/servers and lsp/request) in Zed and claude-agent-acp - review, test and support upstream; then the beside-bridge goes

Status
: open

Note
: 2026-12-03 (the author's correction): this is our work through topics, not a wait: items rust-ide-zed-lsp-topic and rust-ide-adapter-lsp-topic. What stays here: sending the topics to Zed and to the adapter upstream later, after they run for us, and only on the author's word (ACP PR #2154 is the RFD; still open). Then the beside-bridge goes for Zed-hosted agents; the fleet keeps the lazy front (rust-ide-bridge-lazy-per-call).

About
: agent-bridge

Opened
: 2026-12-02

Needs
: research


<a id="rust-ide-presence-later"></a>
### Later: the author and agents see each other's work live and avoid colliding - following an agent in Zed, shared sessions (Zed's collab is not self-hostable; Open Collaboration Tools is VS Code's), presence of several agents

Status
: open

Note
: Research once the IDE is in daily use; claims of intent are item intent-claims. 2026-12-03: Zed's agent panel can follow an ACP agent (crosshair icon, ctrl on submit) - that half is answered for agents the author starts in Zed; for the fleet it stays open. Zed reloads files changed on disk, so edits in an open worktree appear without a window being opened. See research rust-ide-agents-use-the-ide.

About
: composition

Opened
: 2026-12-02

Needs
: research


<a id="rust-ide-zed-rhizcut"></a>
### Zed through our rhizcut: grenudi/zed as an integration cutting, topics assembled onto each stable release, built by nix on the lab, followed by a timer

Status
: in-progress

Note
: Decision 2026-12-02-zed-through-our-rhizcut; author approved the threads order 2026-12-08 (step a). Done 2026-12-08: rhizoid.graph.toml has the [[integration]] edge for grenudi/zed and the fork edge (import, patches integration); rhizoid.lists.toml has list agents on v1.30.2; grenudi/zed cloned to ~/Projects/grenudi/zed. rhizoid status reads it: 116 commits behind upstream HEAD (tracking branch to fetch, not our change) and 119 upstream tags outside our name scheme (rhizoid's scheme has no pattern for foreign tags - a gap for the rhizoid lane). rhizoid assemble refuses a list without an entry, so the first assembled tag and the build wait on topic 1 (rust-ide-zed-lsp-topic). Not measured yet: Zed's build time, memory and disk on the lab.

Waits
: the rhizoid lane: git-rhizoid items zed-integration-cutting, integration-follows-releases, bump-follows-assembled-tags, carried-topic-names-its-rejection, send-back-as-pull-request (ranked 2-6, git-rhizoid.github.io #60)

Blocked by
: rust-ide-repository

About
: editor

Opened
: 2026-12-02

Needs
: build

Proof
: a Zed stable release followed with no hand: assembled, built, tests/ide_rename.rs passing, installed on the lab


<a id="rust-ide-effective-config"></a>
### rust-analyzer cannot be asked its effective settings, only read from its log: the missing question, prepared as an upstream item for rust-lang/rust-analyzer

Status
: open

Waits
: the author's word before anything goes upstream

About
: language-server

Opened
: 2026-12-03

Needs
: research

Proof
: an upstream item recorded with the request; sent only on the author's word

Rank
: 7


<a id="rust-ide-bridge-gaps"></a>
### mcp-language-server's gaps: carried as patches until upstream merges (exit on EOF #140, fresh buffers #141), and open (no readiness, every file opened, no settings #41)

Status
: open

Note
: Upstream is unmaintained since 2025-06 (research rust-ide-design-after-ways); each carried patch is an upstream item with --carried-in. Carried: PRs 140 and 141, ours one-initialized, ask-again-a-request-the-server-answered, and since 0.1.1-3 know-the-workspace (readiness, Type::method). Open: every file opened, no settings #41.

About
: agent-bridge

Opened
: 2026-12-02

Needs
: build


<a id="rust-ide-repository"></a>
### The composed Rust IDE in grenudi/rust-ide-one as designed: a flake with the rust-analyzer wrapper and its settings, the patched bridge and an install app; settings/rust-analyzer.toml; the plugin

Status
: done

Note
: Built 2026-12-03 from DESIGN.md; all four proofs pass on the lab (research rust-ide-repository-built). Open from it: rust-analyzer's start warning about the settings file, lsp-tool-run and CLAUDE_PROJECT_DIR in a real session (rust-ide-agent-bridge).

About
: composition

Opened
: 2026-12-02

Needs
: build

Proof
: one-settings, no-client-options, plugin-starts, installed-is-main (tests/, cargo test after nix run .#install)


<a id="rust-ide-bridge-trial"></a>
### Try zeenix/rust-analyzer-mcp as the bridge against the same proofs: packaged by the flake, ide-rename, rename-after-edit, bridge-ends, and what applying its returned edits costs an agent

Status
: in-progress

Note
: Trial run 2026-12-03 (research rust-ide-bridge-trial-measured): passes rename, fresh text, ends with its input, needs no retry and no patch; returns edits that the agent applies. Packaged as .#rust-analyzer-mcp, tests/bridge_trial.rs. The keep-or-replace decision waits on the apply cost.

Waits
: a model session to measure what applying the returned edits costs an agent (the lab CLI is not logged in): the Top's or the author's go for a logged-in session

About
: agent-bridge

Opened
: 2026-12-02

Needs
: build

Proof
: the same proofs, run with the trial bridge; a decision that keeps or replaces mcp-language-server


<a id="rust-ide-tools-table-row"></a>
### The composition's row in docs' tools table: what it models (a Rust workspace's symbols, references, diagnostics) and how to ask it - sent to the table's owner, made by it

Status
: done

Note
: Done 2026-12-03: orchestration added the row (docs #1232, project grenudi/rust-ide-one, id rust-ide-one), asked with tad q tools --project grenudi/rust-ide-one; row text from this item, no version in it.

About
: composition

Opened
: 2026-12-03

Needs
: build

Proof
: docs' tools table answers for rust-ide-one with no version in its row

Rank
: 6


<a id="rust-ide-agent-bridge"></a>
### Agents rename, find references and read diagnostics through the composition: the patched bridge and Claude Code's LSP tool from the plugin, the indexing fallback marked a workaround

Status
: in-progress

Note
: Built 2026-12-03; bridge-ends, rename-after-edit and ide-rename pass. Env checked (research rust-ide-plugin-env-checked). ideal-agent keeps ide_rename.rs ignored (its CI has no nix; decision 2026-12-03-ide-rename-stays-ignored-here) - the proof is rust-ide-one's, so it may move here; ide-agent's write-code-by-the-canon points agents at the plugin (ideal-agent 0.3.88). Left: the model-driven run (lab CLI not logged in); CI for the proofs; where ide-rename lives.

Waits
: a logged-in Claude Code session with the plugin installed (the author's or the Top's go) for the model-driven run of the LSP tool and the bridge

About
: agent-bridge

Opened
: 2026-12-02

Needs
: build

Proof
: ide-rename (ideal-agent tests/ide_rename.rs with RUST_IDE), rename-after-edit, bridge-ends


<a id="rust-ide-toml-schemas-in-zed"></a>
### TOML with schemas in Zed: the composition pins Tombi (nixpkgs tombi 1.11.3, MIT) and the TOML extension, so a typo in an osfact part file is marked and keys complete from its #:schema

Status
: open

Note
: Zed has only the TOML extension (tree-sitter, no server) until the Tombi extension is added. Next step: put tombi in the flake, set lsp.tombi.binary.path in settings/zed.json beside the rust-analyzer path, auto_install_extensions toml and tombi. Tombi reads #:schema (Taplo-compatible) and fetches raw GitHub URLs, which are public here, caching 24 h. Decision 2026-12-03-toml-through-tombi-from-the-owners-schemas; research rust-ide-toml-schemas-measured.

About
: ide-schemas

Opened
: 2026-12-03

Needs
: build

Proof
: a test in Rust that runs the pinned tombi lint on a part file with a misspelled key and fails unless it reports that key; then the author sees the mark in Zed


<a id="rust-ide-schema-tad"></a>
### tad-engine publishes the JSON Schema of tables.toml and tad.toml, generated from its types the way osfact does, and each file pins it in #:schema

Status
: open

Note
: Today neither file has a schema. osfact's way (schemars types, osfact schema --kind K, a test holding the file byte-equal) is the pattern. Not written here: the owner publishes, the composition only wires. Research toml-schemas-measured has the evidence.

Waits
: the owner of creation-guidelines/tad-engine (a message from the Top; read-only here)

About
: ide-schemas

Opened
: 2026-12-03

Needs
: research


<a id="rust-ide-schema-idealkb"></a>
### ideal-knowledge-base publishes the JSON Schema of idealkb.toml, and every base's file pins it in #:schema

Status
: open

Note
: idealkb.toml has no schema. Same pattern as rust-ide-schema-tad.

Waits
: the owner of grenudi/ideal-knowledge-base (a message from the Top; read-only here)

About
: ide-schemas

Opened
: 2026-12-03

Needs
: research


<a id="rust-ide-schema-pins-missing"></a>
### The osfact-family files that have a published schema but no #:schema line get one: device.toml (surya-lab has none; others pin a versioned URL), distribution files, oco.toml; Cargo.toml needs none (SchemaStore)

Status
: open

Note
: Measured 2026-12-03: 27 of 119 .toml files in linux-phone-oco carry #:schema (13 part, 9 distro, 2 declaration, 1 install, 2 device). A versioned URL (lpoco-lab-v0.55.10) gives a schema that matches the tool that reads the file; main's URL drifts - the owner decides which.

Waits
: the owners of linux-phone-oco/lab-tools and each device repository (a message from the Top)

About
: ide-schemas

Opened
: 2026-12-03

Needs
: research


<a id="rust-ide-nix-make-toml-support"></a>
### Full support for the three file kinds the author named: Nix (nil with nixfmt, statix and deadnix), Makefile (the Make extension, checkmake and mbake for lint and format), TOML (Tombi), each pinned by flake.lock and set in settings/zed.json

Status
: open

Note
: Zed's Nix is the nix extension (nil on PATH), Makefile the community Make extension with no server, TOML as in rust-ide-toml-schemas-in-zed. Next step: look up the extension ids in Zed's registry (not verified here), add the packages to the flake, point lsp.NAME.binary.path at them, set languages.Nix.formatter. Research rust-ide-languages-measured.

About
: ide-languages

Opened
: 2026-12-03

Needs
: build

Proof
: per language a test in Rust that starts the pinned server on a broken fixture and fails unless it answers a diagnostic or a format edit


<a id="rust-ide-json-yaml-markdown-shell-support"></a>
### Full support for the other file kinds the composition uses: JSON (vscode-langservers-extracted), YAML with the GitHub workflow schema (yaml-language-server, actionlint), Markdown (marksman), shell (bash-language-server, shellcheck, shfmt), prose typos (typos-lsp)

Status
: open

Note
: Zed downloads the JSON, YAML and Bash servers with npm at run time; the composition pins them through nix and sets lsp.NAME.binary.path so the server is the locked one. Markdown has no server in Zed until marksman is added.

Blocked by
: rust-ide-nix-make-toml-support

About
: ide-languages

Opened
: 2026-12-03

Needs
: build

Proof
: the same per-language test as rust-ide-nix-make-toml-support


<a id="rust-ide-enable-for-every-session"></a>
### The plugin is enabled in the user's settings for every session once the front is lazy; the three repositories' own settings stay, and a session in a worktree away from its start folder still has it

Status
: done

Note
: Done, measured 2026-12-08: ~/.claude/settings.json enables rust-ide-one@rust-ide-one for every session (the file last changed 2026-12-07 15:44 CET; who enabled it and when is not recorded - not in this base, nor known to its owner session). The repositories' own settings stay. Sessions now have the tools; whether they use them is counted by ideal-agent ide-use (its research ide-use-measured: 3 of 134 sessions on Rust in the week to 2026-12-08 used them), and the way of working that says to is ideal-agent's decision 2026-12-08-rust-through-the-ide.

Blocked by
: rust-ide-bridge-lazy-per-call

About
: ide-agents-use

Opened
: 2026-12-03

Needs
: build

Proof
: a session started in /home/mll lists the rust tools and renames a symbol in a worktree under ~/.local/share/agent-worktrees


<a id="rust-ide-show-in-the-ide"></a>
### A skill in the plugin: when the author asks to see work, an agent opens the file at its line in his existing Zed window (rust-ide-zed --existing PATH:LINE), never a new window by default

Status
: open

Note
: Zed's CLI has -e/--existing, -n/--new, -a/--add and path:line:column (zeditor --help 1.30.2). Unsettled: whether the CLI started from an agent's session reaches the running instance through its own data folder and the display (the agent's WAYLAND_DISPLAY was set in this session). Settle with one try while the author is at the machine. Zed reloads files changed on disk, so edits in an open worktree already appear without any spawning.

About
: ide-agents-use

Opened
: 2026-12-03

Needs
: build

Proof
: the author asks an agent to show him a function and it appears in his open window without a second window

Witness
: person


<a id="rust-ide-run-debug-profile"></a>
### Running and finding out: a test explorer (nextest through Zed tasks and rust-analyzer's runnables), the debugger (Zed's DAP with lldb or CodeLLDB), and a profiler (samply, cargo-flamegraph), each measured and pinned

Status
: open

Note
: The rows say partial or gap; nothing is tried yet. lldb 21.1.8, cargo-nextest 0.9.151, samply 0.13.1 are in the locked nixpkgs (checked 2026-12-03); codelldb is not. Visual Studio's code lens, test explorer, debugger and profiler are the reference.

About
: ide-features

Opened
: 2026-12-03

Needs
: research


<a id="rust-ide-features-list-kept"></a>
### The features table is kept: a builder who lands a feature sets its row (status, day) in the same change; the author's review settles the statuses; FEATURES.md is re-rendered by make render

Status
: open

Note
: Made 2026-12-03 from research rust-ide-visual-studio-reference. Rows are in tad q features-doc; each gap names its owner and its item.

About
: ide-features

Opened
: 2026-12-03

Needs
: build


<a id="rust-ide-zed-lsp-topic"></a>
### Topic 1 on grenudi/zed: the Zed side of ACP's LSP proxy (_zed.dev/lsp/servers and /request), rebased from ojkelly's patch onto the stable tag the cutting builds

Status
: in-progress

Note
: 2026-12-08: topic/lsp-proxy on grenudi/zed carries Owen Kelly's patch (he stays the author): onto v1.30.2 as 14d2d427c5 (tag topic/lsp-proxy/v1), then rebased cleanly onto v1.31.0 (cb446b746a) when stock zed moved. The handlers and capability live in acp/v1.rs now; lsp_proxy.rs follows agent-client-protocol 5.3's paths and error type. cargo check -p agent_servers and the 3 lsp_proxy unit tests pass on both bases (cmake from nix, a local first try). Assembled and pushed: int/zed/agents/v1.30.2/1 and int/zed/agents/v1.31.0/1. Not done: the proof (an ACP client lists the servers and gets rust-analyzer's definition through a running Zed), protocol v2 (acp/v2.rs has no handler).

About
: agent-bridge

Opened
: 2026-12-03

Needs
: build

Proof
: a test in Zed's tree that an ACP client lists the language servers and gets rust-analyzer's definition through the extension; the assembled tag builds


<a id="rust-ide-adapter-lsp-topic"></a>
### Topic 2: a fork of claude-agent-acp carries a tool pair (lsp servers, lsp request) that forwards to the client's _zed.dev/lsp methods when the client offers them

Status
: open

Note
: Needs no cutting built to start: a fork and a pin. Unread: whether the adapter lets a tool call a custom client method, and how a Node fork is held as a cutting (rhizoid's first). Research rust-ide-zed-lsp-topic-plan.

Blocked by
: rust-ide-zed-lsp-topic

About
: agent-bridge

Opened
: 2026-12-03

Needs
: build

Proof
: an agent thread in the author's Zed renames a Rust symbol through Zed's own rust-analyzer, and the edit is visible in his window


<a id="rust-ide-pin-timer"></a>
### A weekly user systemd timer on the lab opens a pin-move branch by itself (nix flake update on a branch); it lands only when the proofs pass

Status
: dropped

Note
: Dropped 2026-12-08: the pin-move timer went with the nix install (item rust-ide-retire-nix-install, done 2026-12-07, #48: no rust-ide root, link or unit left; systemctl --user list-timers on the lab 2026-12-08 shows none), and the flake is retired (#46); the job never ran. The Arch package is the one install, and its versions move by the conveyor's releases. Whose word: the item's owner session agreed 2026-12-08 when asked by ideal-agent's builder.

About
: composition

Opened
: 2026-12-03

Needs
: build

Proof
: pin-timer (units valid, weekly, installed); the job's own first scheduled run


<a id="rust-ide-agent-trust"></a>
### An agent trusts only the folder it works in: opening Zed or the bridge on a worktree records Zed's per-folder trust for that one folder, so no popup blocks it; the author's own opening keeps Zed's popup

Status
: done

Note
: Done 2026-12-03 (decision 2026-12-03-agent-trusts-only-its-folder): rust-ide-zed --trust FOLDER. Limits: not for an already-running Zed instance; the first start of a data folder has no database.

About
: composition

Opened
: 2026-12-03

Needs
: build

Proof
: agent-trust (tests/agent_trust.rs): one folder recorded once, his rows kept, no parent


<a id="rust-ide-font-default"></a>
### The composition's font: Iosevka (the author's pick) for code, terminal and interface; Lilex and JetBrains Mono stay installed as alternatives

Status
: done

Note
: Done 2026-12-03 (decision 2026-12-03-iosevka-18-default): his pick, witnessed. Open: Iosevka Aile for the interface, one command to compare.

About
: composition

Opened
: 2026-12-03

Needs
: build

Proof
: settings/zed.json names Iosevka; the launcher writes it; his witness 2026-12-03


<a id="rust-ide-scale-rule"></a>
### A default size from the display's own data: the launcher reads the output's millimetres and pixels and sets buffer_font_size and ui_font_size from one rule, the viewing distance a declared setting

Status
: done

Note
: Done 2026-12-03: the constant is fitted (20.39 reference px makes 18 px on his monitor), recorded with his witness in decision 2026-12-03-iosevka-18-default.

About
: composition

Opened
: 2026-12-03

Needs
: build

Proof
: tests in src/ (the anchor, the captured EDID, the lab monitor gives 18) and his witness


<a id="rust-ide-bridge-lazy-per-call"></a>
### The lazy bridge front: the plugin's MCP server answers at once and starts a bridge only when an agent works in a Rust project

Status
: done

Note
: Done 2026-12-03 (decision 2026-12-03-the-lazy-front, research rust-ide-lazy-front-built). Next: the plugin in the author's user settings (item rust-ide-enable-for-every-session).

About
: agent-bridge

Opened
: 2026-12-02

Needs
: build

Proof
: tests/front.rs: starts nothing outside Rust, serves a project elsewhere, its tools are the bridge's, ends with the session, stops idle


<a id="rust-ide-composition-limits"></a>
### Each limit of the composition measured where the design says: bridges whose session is gone, memory per bridge and in all, build folders, the gc root's closure, Zed's old servers - for the patrol

Status
: in-progress

Note
: 2026-12-03: the front records each bridge's memory to ~/.local/state/rust-ide-one/bridge-memory.jsonl as it runs (limit bridge-memory); proof bridge-memory for on-demand figures. Left: build folders, the gc root's closure, bridges whose session is gone (the front ends them), Zed's old servers (none yet - local Zed).

About
: composition

Opened
: 2026-12-02

Needs
: build

Proof
: every limits row has a measure that runs and gives a value with its day (tad q design, Limits and lifetimes)


<a id="rust-ide-agent-windows"></a>
### An agent's Zed window opens without taking the author's focus and without a trust popup: rust-ide-zed --trust --background FOLDER

Status
: done

Note
: Done 2026-12-03 (decisions 2026-12-03-focus-by-desktop-adapter and 2026-12-03-agent-trusts-only-its-folder). Only KDE has an adapter; another desktop is told that it has none.

About
: composition

Opened
: 2026-12-03

Needs
: build

Proof
: unit tests of the adapter and the choice by desktop; the live measure (research rust-ide-focus-measured); agent-trust for the folder


<a id="rust-ide-on-the-lab"></a>
### The composition installed on the lab with the install app (a user build), Zed from it on the machine the author works on; he opens a project with rust-ide-zed and watches an agent's rename land; remote development stays declared

Status
: done

Note
: Done 2026-12-03: his witness (research rust-ide-window-behind-and-witness): the rename was seen through Zed's git gutter. The remote server stays declared, not installed.

About
: composition

Opened
: 2026-12-02

Needs
: build

Proof
: author-sees-edit

Rank
: 4


<a id="rust-ide-bridge-budget"></a>
### The bridges' memory has one owner: the broker, with one machine-wide budget, shared bridges per project, idle-longest ended first, measured for the patrol

Status
: done

Note
: Done 2026-12-03 (decision 2026-12-03-bridges-have-one-owner). The budget's number (8192 MiB by default) is the lab keeper's to set; Zed windows are the next owner to name.

About
: agent-bridge

Opened
: 2026-12-03

Needs
: build

Proof
: tests/front.rs: two sessions share one bridge, the budget ends the idle bridge, an idle bridge ends, the broker's end ends every bridge, a bridge outlives its session; src/broker.rs: the eviction plan


<a id="rust-ide-zed-trust-upstream"></a>
### Zed has no supported way to trust a path from outside: ask for one (a flag or a settings list of trusted paths), and drop the database-row workaround when it exists

Status
: open

Note
: The workaround (rust-ide-zed --trust writes the trusted_worktrees row) stands until Zed has it; the rung-3 topic zed-trust-by-path is declared in settings/zed-topics.json, queued behind rhizoid's Zed cutting. Nothing is sent upstream from here.

Waits
: the author's word before anything goes upstream

About
: editor

Opened
: 2026-12-03

Needs
: research

Proof
: an upstream item recorded; sent only on the author's word


<a id="rust-ide-windows-owned"></a>
### Windows runs open are recorded under their run and closed by it (rust-ide-zed --close-mine)

Status
: done

Note
: Done in the branch builder/languages: --new for a run's window, the adapter reports the window (guard script), records in windows.json, --close-mine and --windows, the skill tells agents. Proved by hand on the lab (decision a-runs-window-is-its-own) and by unit proofs of the scripts, the parsing and the record. Open: the live proof as a test (backlog rust-ide-live-zed-under-cargo-test).

About
: editor

Opened
: 2026-12-03

Proof
: window-owners


<a id="rust-ide-live-zed-under-cargo-test"></a>
### A test that opens real Zed windows must start Zed under cargo test

Status
: open

Note
: Zed's app does not finish starting under cargo test, nor from the agent's shell, while another Zed is running: started directly it says 'zed is already running' whatever the data folder, HOME, XDG_* or TMPDIR (read 2026-12-03); the by-hand starts that worked were with none running. So a live test needs no other Zed - the author's runs one - or a way to give a test Zed its own instance (Zed's check is not by data folder). Until then the live sequences are proved by hand (proof window-owners) and recorded.

About
: editor

Opened
: 2026-12-03

Needs
: research

Proof
: window-owners


<a id="rust-ide-bridge-build-folders-end"></a>
### The bridges' build folders have an owner (the broker) and no end yet

Status
: done

Note
: Done in 0.1.4-1 (decision 2026-12-24-one-build-folder-per-repository): one folder per repository, removed when unused for 14 days. A repository in daily use keeps its folder, which grows with the crates of its past worktrees; look at its size when it is felt.

About
: agent-bridge

Opened
: 2026-12-03

Needs
: build


<a id="ide-threads-adapter-loads-our-start"></a>
### Settle first: does a Claude thread in stock Zed 1.30.2 (claude-agent-acp) load the user's settings, the ideal-agent plugin's start and guard, skills and subagents, and which permission modes and session id it has

Status
: done

Note
: Done 2026-12-03 (research ide-threads-adapter-trial, ide-threads-thread-login-and-peers, ide-threads-signed-in-checks): plugins, skills and ideal-agent's start load; the guard refuses inside a thread (probed with python3, not a push, on purpose); resume from a fresh process; CLAUDE_CODE_SESSION_ID in commands; messaging both ways in matching modes. Not tried: a subagent in a thread, Zed's own reopening after restart.

About
: ide-threads

Opened
: 2026-12-03

Needs
: research

Proof
: not written: a recorded try where the thread shows ideal-agent's start, the guard refuses a push to main, a skill and a subagent run; each observed, with the day


<a id="ide-threads-zed-start-verb"></a>
### Topic 3 on grenudi/zed: Zed's CLI starts an external-agent thread in a project's workspace with a first prompt sent, lists threads as JSON with their state, and sends a message to a thread by session id

Status
: open

Note
: Through the socket the running Zed listens on for its own CLI, not the zed://agent link (which never sends, by PR #50936). Pieces named in Zed discussion #66184: AgentPanel::load_agent_thread, ThreadMetadataStore. A candidate to offer upstream later, on the author's word.

Blocked by
: rust-ide-zed-rhizcut

About
: ide-threads

Opened
: 2026-12-03

Needs
: build

Proof
: not written: a test in Zed's tree that the verb starts a thread in the named workspace, its first prompt is sent, the session id printed, the listing shows it generating then waiting


<a id="ide-threads-warm-holds"></a>
### The broker owns warm holds: rust-ide-zed --hold PROJECT --by SESSION --until T keeps a project's window in the user's one Zed; the window ends after the idle limit once no hold is live and no thread works; Zed's servers count in the one budget

Status
: open

Note
: Zed started by the broker runs in its own user scope, outside the Claude app's group. When Zed holds a project's rust-analyzer the broker starts no bridge for it. Decision 2026-12-03-agents-as-threads-in-one-zed step 4.

About
: ide-threads

Opened
: 2026-12-03

Needs
: build

Proof
: not written: two holds under a small budget - the idle-longest project's window closed through the desktop adapter, never one with a thread generating; the Zed process outside the Claude app's group; rust-ide-broker --status shows each warm project's memory


<a id="ide-threads-launch"></a>
### rust-ide-zed --thread --role R --name N --brief FILE PROJECT starts an agent as a thread of the project's warm Zed with the launch header as its first prompt, records it, and --threads lists every thread with its starter and state

Status
: open

Note
: The thread record is the launcher's state; the patrol and the lanes-waker read --threads.

Blocked by
: ide-threads-zed-start-verb,ide-threads-warm-holds,rust-ide-adapter-lsp-topic

About
: ide-threads

Opened
: 2026-12-03

Needs
: build

Proof
: not written: a launch records the thread and --threads shows it generating, then waiting after its report file is written


<a id="ide-threads-ideal-agent-start"></a>
### In ideal-agent: orchestrate-agents starts a builder as its project's thread where a warm Zed exists; the start and the guard reach a thread; a thread's report is a file in the starter's notes folder and its rows

Status
: open

Note
: Smaller than designed: the start and the guard already reach a thread (research ide-threads-signed-in-checks); what is left is orchestrate-agents starting a builder as a thread, in bypassPermissions, reporting by SendMessage. Owned by ideal-agent; the Top sends it there.

Blocked by
: ide-threads-adapter-loads-our-start

About
: ide-threads

Opened
: 2026-12-03

Needs
: build

Proof
: not written: ideal-agent's own test that a thread's first prompt carries the card and practices, and the guard refuses in a thread


<a id="ide-threads-pilot"></a>
### Pilot: one rust-ide-one builder runs as a thread of rust-ide-one's warm Zed, lands its change, and its report reaches the starter, while the author watches it live

Status
: open

Note
: Then lane by lane. Measures a warm project's memory with threads in it.

Blocked by
: ide-threads-launch,ide-threads-ideal-agent-start

About
: ide-threads

Opened
: 2026-12-03

Needs
: build

Proof
: not written: the builder's PR landed, its report read by its starter, one rust-analyzer for the project counted by the broker, the author saw the edits in his window

Witness
: person


<a id="rust-ide-zed-extensions-declared"></a>
### Zed's grammar extensions declared from the language table, installed by Zed itself

Status
: done

Note
: Each kind in settings/languages.json names zed_extension or zed_builtin; the flake puts every one in auto_install_extensions. Zed installs them at its next start (a running Zed does not install on a settings change). Rung 1 for all: toml, make, nix (grammar) and tombi, nix, marksman (servers); json, yaml, markdown, shell and rust are built into Zed. Not shown live on a fresh data folder: see rust-ide-live-zed-under-cargo-test.

About
: editor

Opened
: 2026-12-03

Proof
: zed-installs-grammar-extensions


<a id="rust-ide-settings-one-owner"></a>
### Zed settings: the composition is the global layer, his settings.json is his; views and promote

Status
: done

Note
: Landed with src/author_settings.rs, global_settings.json, --settings, --promote; proof settings-one-owner (tests/settings_owner.rs). Seen in Zed's source, not in a live window.

About
: editor

Opened
: 2026-12-03

Proof
: settings-one-owner


<a id="rust-ide-c-kernel"></a>
### C, devicetree and Kconfig served and proven on a walleye kernel worktree

Status
: done

Note
: Landed; proofs kernel (tests/kernel.rs: dts and Kconfig run always, the C one is ignored and run with RUST_IDE_KERNEL_WORKTREE/OBJTREE). Open: full-tree clangd memory, kylebonnici's dts-lsp packaged, the build tooling to run rust-ide-compdb.

About
: editor

Opened
: 2026-12-03

Proof
: kernel-c-references-rename


<a id="rust-ide-dts-lsp-kylebonnici"></a>
### Package kylebonnici/dts-lsp (workspace symbols, bindings, diagnostics) for the devicetree kind

Status
: open

Note
: nixpkgs has igor-prusov's dts-lsp only (no hover, no workspace symbols: the bridge's by-name tools fail on it). The better server is TypeScript, npm unpublished: buildNpmPackage from source, then the table's dts-lsp entry points at it.

About
: editor

Opened
: 2026-12-03

Needs
: build


<a id="rust-ide-compdb-in-kernel-builds"></a>
### The kernel build tooling runs rust-ide-compdb after a build, into the source worktree's root

Status
: open

Note
: For the owner of the walleye kernel builds (lab-tools): after each build, rust-ide-compdb --objtree O --write WORKTREE/compile_commands.json, and the file is kept out of git (.git/info/exclude). Until then an agent has C only where the file was made.

Waits
: owned in the base of lab-tools (filed from rust-ide-one #38); this row only tracks it

About
: editor

Opened
: 2026-12-03


<a id="rust-ide-clangd-full-tree-memory"></a>
### Measure clangd on a whole walleye kernel tree (4500 compiles) and set its declared memory from it

Status
: open

Note
: 586 MiB peak is measured on a 275-compile subset; the declared 1000 MiB is that plus headroom. A full build's O= is needed while the walleye builder is idle.

About
: editor

Opened
: 2026-12-03

Needs
: build


<a id="kernel-checks-in-the-table"></a>
### The kernel pack's first step: packs/kernel/ declares the c, dts and kconfig kinds with their servers (moved from settings/languages.json) and the checks (a program, scopes file/diff/range/tree, output shape, kinds); the table reads settings/languages.json plus every enabled pack (flake option packs); a library runs a check and reads compiler-style lines; rust-ide-check list|run; a kind may have a server and checks

Status
: open

Note
: First step of decision 2026-12-03-kernel-tools-by-when-they-help. Also records the limit kernel-build-python (decision 2026-12-03-kernel-python-tools-are-not-ours) with its part once the library exists. lint (checkmake) becomes a check.

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: kernel-checks-table-declares: a Rust test over a scratch git repository: the table's checkpatch check on a diff of a file with one old and one new style problem returns exactly the new one, line numbered in the new file (the case measured 2026-12-03); and the table test no longer says 'a server or a lint, not both'


<a id="kernel-checkpatch-on-the-diff"></a>
### checkpatch.pl, from the kernel tree being worked on, is the first check: the front's diagnostics for a C or devicetree file returns clangd's findings and checkpatch's on the working tree's diff, each line named by its tool

Status
: open

Blocked by
: kernel-checks-in-the-table

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: kernel-front-answers-checkpatch: the front test on a fixture worktree: diagnostics for a file with a new style break lists it beside a compile error, and lists nothing for an untouched file


<a id="kernel-check-tool"></a>
### The front's check NAME [PATH] tool and rust-ide-check run NAME --scope S --root TREE: named checks answer their lines (or a diff, for Coccinelle) and a run record naming the tools that ran; rust-ide-check list is the one list (command line, the front's menu, Zed's task list) saying for each check its scope, needs, installed and measured

Status
: open

Blocked by
: kernel-checks-in-the-table

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: kernel-check-run-record: a test that a run of two checks prints the lines and a final record listing both tools, and that a check not installed says so


<a id="kernel-sparse-measured"></a>
### Measure sparse on the walleye tree: runs on the LLVM=1 flags plus the arch's CHECKFLAGS without unknown-option noise? does make C=2 FILE.o check without recompiling? time per file

Status
: open

Blocked by
: rust-ide-compdb-in-kernel-builds

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: research

Proof
: a research row with the measure and the day; then sparse is declared as a check or dropped, with the reason


<a id="kernel-cocci-named-check"></a>
### Coccinelle 1.3.1 pinned (nixpkgs, with Python scripting inside the package); spatch --sp-file F.cocci PATH in patch mode as a named check answering the diff, with the tree's .cocciconfig; Zed shows the diff in the git panel

Status
: open

Blocked by
: kernel-check-tool

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: kernel-cocci-patch-mode: a test that a one-rule SmPL file with no script:python renames a call in a fixture file and the check's answer is the diff


<a id="kernel-zed-tasks"></a>
### The launcher writes a git-excluded .zed/tasks.json into an opened kernel worktree (checkpatch on the diff, sparse on the file, cocci on the file, dtbs_check for the dtb), each calling rust-ide-check

Status
: open

Blocked by
: kernel-check-tool

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: kernel-zed-tasks-written: a launcher test: a tree with Kbuild gets the file and its exclude line; a tree without gets neither; the author's tasks.json is never touched


<a id="kernel-zed-adapter"></a>
### Rung 2: a small language server of ours (rust-ide-checks, the same library behind LSP) and the extension that registers it for C and devicetree; first a spike: can the composition ship an extension of its own with no store, and does the mark appear in Zed

Status
: open

Blocked by
: kernel-checkpatch-on-the-diff

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a Zed window test: a kernel file with a new style break shows the mark checkpatch's line names; the spike's finding is a research row


<a id="kernel-plugin-skill"></a>
### The plugin's rust-ide skill shrinks to pointers: use the front's tools for every kind the table lists, never grep and sed, ask rust-ide-check list for what a tree offers; its kinds list is rendered from the table and held equal by a proof

Status
: open

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: plugin-skill-names-kernel-kinds: the skill text names every kind of the table that has a server (a test reads the table)


<a id="kernel-unbuilt-files-count"></a>
### Count: of the files the walleye topics change, how many have no entry in the compile database (clangd guesses their flags)? Decides whether a ctags fallback is worth adding

Status
: open

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: research

Proof
: a research row with the count and the day; the question kernel-unbuilt-files is answered from it


<a id="kernel-gate-in-lab-tools"></a>
### lab-tools (lpoco bringup): a kernel check verb runs the gate at range scope in the sandbox: rust-ide-check checkpatch --strict on the range, the W=1 LLVM=1 build of the touched directories, dtbs_check W=1 for touched dtbs and dt_binding_check for touched bindings (the existing dt-check), and prints the run record; also runs rust-ide-compdb after a build (rust-ide-compdb-in-kernel-builds); coccinelle and sparse pinned beside the build's tools

Status
: open

Waits
: owned in the base of lab-tools (filed from rust-ide-one #38); this row only tracks it

Blocked by
: kernel-checks-in-the-table

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a lab-tools test that the verb exits non-zero on a fixture series with a new warning and zero on a clean one, and prints which tools ran


<a id="kernel-gate-in-walleye-land-check"></a>
### The walleye lane's land-check runs the gate for each topic with an upstream item (tad q upstreaming) and refuses on a finding; the trailer rule waits for the author's answer (question kernel-trailers)

Status
: open

Waits
: owned in the base of google-walleye-lab (filed from rust-ide-one #38); this row only tracks it

Blocked by
: kernel-gate-in-lab-tools

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a land-check test that a topic with a new checkpatch finding is refused and the same topic fixed passes


<a id="kernel-b4-config-in-lane"></a>
### The lane's b4 config sets b4.prep-perpatch-check-cmd to the lane's own checkpatch command (rust-ide-check), so b4 prep --check and the gate cannot differ; b4 am for FROMLIST topics; sending stays the author's word

Status
: open

Waits
: owned in the base of google-walleye-lab (filed from rust-ide-one #38); this row only tracks it

Blocked by
: kernel-b4-config-verb

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a test that the config's check command is the gate's command


<a id="kernel-cocci-library-in-lane"></a>
### A home for our own semantic patches (patch mode, pure SmPL, no script:python) in the lane's repository, each with the fixture it was written against

Status
: open

Waits
: owned in the base of google-walleye-lab (filed from rust-ide-one #38); this row only tracks it

Blocked by
: kernel-cocci-named-check

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a test that each .cocci file has a fixture, and applies cleanly to it


<a id="kernel-send-skill"></a>
### ideal-agent: one short skill for sending a kernel patch, as pointers: the order (reproduce, fix, build, rust-ide-check gate, trailers from its record, hand to the author, never send, dry-run read by him), no flag or version in it; bring-up-a-part's upstream step points to it

Status
: open

Waits
: owned in the base of ideal-agent (filed from rust-ide-one #38); this row only tracks it

Blocked by
: kernel-trailers-verb

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a skill-lint test that the skill names no tool version or flag (those are asked of rust-ide-check list), and that bring-up-a-part links it


<a id="kernel-sashiko-trial"></a>
### One Sashiko trial: sashiko review on one already-public series (a FROMLIST topic on lore), provider chosen by the author (Claude Code CLI keeps the code with Anthropic; Gemini sends it to Google), recording tokens or cost and what it finds that checkpatch, W=1 and dtbs_check did not

Status
: open

Note
: The author said yes if free (2026-12-03). Free as a tool; the model calls cost. Needs his go and his choice of provider (and a key kept in a mode-600 file, never in a repository). Public patch only: nothing private leaves.

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: research

Proof
: a research row with the run's cost, the provider named, the findings and which of them the other checks had missed; then the author decides whether it joins the gate as an optional step

Witness
: person


<a id="kernel-trailers-verb"></a>
### rust-ide-check trailers RANGE: validates each commit (no agent Signed-off-by, no Co-Authored-By on upstream-bound topics, Assisted-by present) and prints the Assisted-by line the run record supports; the gate calls it (decision 2026-12-03-kernel-trailers-assisted-by)

Status
: open

Blocked by
: kernel-check-tool

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: kernel-trailers-from-the-record: a test that a commit naming a tool the record does not show is refused, and a clean one prints the line


<a id="kernel-b4-config-verb"></a>
### rust-ide-check b4-config prints the b4 lines of the pack (prep-perpatch-check-cmd set to the pack's own checkpatch command) for a worktree's git config; the lane adds only its recipients

Status
: open

Blocked by
: kernel-checks-in-the-table

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a test that the printed check command equals the gate's checkpatch command


<a id="kernel-pack-name-applied"></a>
### Use the name kernel for the pack from the first commit: folder packs/kernel, flake option, list --pack kernel; no rename of the composition (decision 2026-12-03-kernel-pack-is-named-kernel)

Status
: open

About
: ide-kernel-tools

Opened
: 2026-12-03

Needs
: build

Proof
: a test that the pack's folder name is the id its table rows and flake option use


<a id="rust-ide-arch-missing-pieces"></a>
### Packages of ours for the five pieces Arch lacks: mcp-language-server with its three patches, nil, dts-lsp, kconfig-lsp, checkmake

Status
: done

Note
: Served by [grenudi] since 2026-12-07 (grenudi/arch-repository#2): pacman -Si answers nil, dts-lsp, kconfig-lsp, checkmake and mcp-language-server from grenudi in a clean container; the repository's install check passed for each. A new version is a pkgver/pkgrel move here, then a PR there moving its tag.

About
: arch-package

Opened
: 2026-12-07

Needs
: build

Proof
: each builds in a clean Arch container and pacman -Si NAME answers from [grenudi]


<a id="rust-ide-arch-package"></a>
### rust-ide-one as an Arch package: packaging/arch/PKGBUILD, .SRCINFO, conveyor.toml, the table's arch names, settings composed into /usr/share

Status
: done

Note
: Served from [grenudi] (grenudi/arch-repository#4, taken by v*) and proved 2026-12-07: a clean archlinux:latest container installed rust-ide-one 0.1.0-1 with the README's lines and the proofs at v0.1.0-1 passed against it (136 passed, 0 failed, 6 ignored; packaging/test/prove.sh with no argument). The weekly job proves it again every Monday.

Blocked by
: rust-ide-arch-missing-pieces

About
: arch-package

Opened
: 2026-12-07

Needs
: build

Proof
: arch-package-declares-its-needs


<a id="rust-ide-retire-nix-install"></a>
### Retire the nix install on Arch: remove the gc root and its links, the pin-move timer; the flake goes unless a non-Arch host is named

Status
: done

Note
: Done 2026-12-07 on the lab after the author's reboot: the plugin runs /usr/lib/rust-ide-one/bin/rust-ide-front (diagnostics answered); the README's move-off block ran, plus two more old gc roots (the pin-move stage link, the 2026-12-02 research cache's rust-analyzer); nix-collect-garbage freed 53.1 GiB; no rust-ide root, link or unit is left.

About
: arch-package

Opened
: 2026-12-07

Needs
: build

Proof
: on the lab: none of the install app's links remain and rust-ide-zed resolves to /usr/bin


<a id="clippy-bridge-flake"></a>
### tests/one_settings.rs clippy_shows_through_the_bridge failed once, passed on a re-run: watch for a flake

Status
: open

Note
: 2026-12-09: failed twice in CI at 600 s (only rustc's warning through the bridge, no clippy lint), passed on the third run; not reproduced in 9 local runs (4.4 s each, alone and with the file's other proofs). The bridge's debug log (LOG_LEVEL=DEBUG) is now kept in the workspace and printed on a failure. Lead, unconfirmed: the bridge answers workspace/configuration with one empty object whatever is asked, so flycheck may start under another check command and nothing re-runs it without a save. Read the log at the next failure.

About
: agent-bridge

Opened
: 2026-12-07

Needs
: build

Proof
: the test waits on clippy's own diagnostic, not a time; ten runs in a row pass


<a id="bridge-misses-edits-outside-workspace"></a>
### The bridge does not see an on-disk edit to a file outside its workspace folder

Status
: open

Note
: From the rust-lowering-chains-lensed lane coordinator (2026-12-08). A rust-analyzer cutting worktree patched in through rhizoid use-worktree sits outside the bridge's workspace folder. A probe changed Parse::reparse's arity there: cargo check reported E0061 at the caller, the bridge gave no diagnostic and hover still showed the old signature after 10+ minutes. Go-to-definition into the worktree works. Guess, unchecked: mcp-language-server watches only its --workspace. Measured in grenudi/rust-lowering-chains-lensed research ra-fork-cut-tag-measured; their item ra-fork-submodule waits on this. Next: reproduce, read mcp-language-server's watcher source, then either widen the watched roots from the project's path dependencies or send didChangeWatchedFiles ourselves.

About
: editor

Opened
: 2026-12-08

Needs
: build

Proof
: a test that edits a path-dependency file outside the workspace and sees the diagnostic through the bridge


<a id="definition-by-name-reaches-dependencies"></a>
### definition by name reaches dependencies, not only the workspace

Status
: open

Note
: From builder--ideal-agent--why-agents-skip-the-ide (research ide-skipped-why, 2026-12-08): serde_json::from_str and from_str answer not found in grenudi/ideal-agent while goToDefinition at the use site reaches serde_json-1.0.154/src/de.rs:2709; 14 of 32 Rust text searches in the sessions read were a dependency's API. Likely cause, unchecked: rust-analyzer's workspace symbol search covers the workspace only (setting workspace.symbol.search.scope, workspace_and_dependencies). Next: reproduce, try the scope setting declared in settings, measure its cost.

About
: editor

Opened
: 2026-12-08

Needs
: build

Proof
: a test whose by-name definition of a dependency function answers its registry source file


<a id="rust-ide-skill-names-load-step"></a>
### the rust-ide skill names its load step, outline and dependency definition

Status
: open

Note
: Same source: the skill's tools are deferred in Claude Code and every session that used the IDE fetched them by ToolSearch first; one that loaded the skill fetched none. The description triggers on rename and references only; it names neither documentSymbol (outline, 8 of 32 searches) nor goToDefinition for dependencies. ideal-agent 0.3.99 names both at the moment of a search; the skill text is ours to change.

About
: editor

Opened
: 2026-12-08

Needs
: build

Proof
: the skill text names the ToolSearch load step, documentSymbol and goToDefinition, checked by a test on the file


<a id="ide-tools-always-loaded"></a>
### The front's tools load upfront in Claude Code: alwaysLoad on each tool and on the plugin's server entry

Status
: done

Note
: 2026-12-08, from the Top (ideal-agent research use-claude-fully, grenudi/ideal-agent#186): every tool the front lists carries _meta anthropic/alwaysLoad true (code.claude.com/docs/en/mcp) and plugin/.mcp.json sets alwaysLoad true; released as 0.1.1-1, installed with plugin 627850eaadc8. Measured 2026-12-08 after the author's restart: a fresh headless session (claude 2.1.335, claude -p in an empty folder) lists all six mcp__plugin_rust-ide-one_rust__ tools as callable with no ToolSearch. So plugin servers do honour the per-tool key (or the server key), against issue 56551's report of the config key alone. Not separated: which of the two did it - a control with only one would say. Not seen: an interactive desktop session started fresh; the session this was read from was a resumed one and still had the tools deferred.

About
: editor

Opened
: 2026-12-08

Needs
: build

Proof
: a fresh Claude Code session lists mcp__plugin_rust-ide-one_rust__* tools with no ToolSearch (claude -p, 2026-12-08: passed)


<a id="data-schema-editor-probe"></a>
### Probe: do Tombi and Zed's JSON server take a schema named by a ./ relative path, and do they fall back to the committed local copy when offline, with a raw GitHub URL at a tag as the primary?

Status
: open

Note
: From ideal-agent's research data-schemas (grenudi/ideal-agent#197), the author's go 2026-12-08T20:48:20Z, filed by the Top. Beside rust-ide-schema-tad, rust-ide-schema-idealkb and rust-ide-schema-pins-missing. Two questions to answer by running the editors, not from docs: (1) a schema named by a ./ relative path next to the file - does Tombi take it, and does Zed's JSON language server (vscode-json-languageserver) take it; (2) with a raw.githubusercontent.com URL at a tag as the primary and the committed copy as the other, do they fall back to the copy when offline (network cut), or show no schema. Record the result and what each editor does as research, and a test where one can be written. The Top's order: taken after PR 62 (our Zed's Arch package, item rust-ide-zed-arch-package).

About
: editor

Opened
: 2026-12-08

Needs
: build

Proof
: a probe of each editor offline and online, recorded as research, with a test of the answer where the editor can be driven


<a id="rust-ide-zed-arch-package"></a>
### Our Zed as an Arch package from the cutting's assembled tag, built by CI and served by [grenudi]

Status
: open

Note
: 2026-12-08: packaging/arch/zed-grenudi/PKGBUILD (Arch's zed PKGBUILD as base, source grenudi/zed tag int/zed/agents/v1.31.0/N, pkgrel N, provides and conflicts zed, release profile lightened: no debug, 16 codegen units) and .github/workflows/arch-zed.yml (build and run in clean Arch containers, 350 min, disk freed first). Based on v1.31.0, not v1.30.2: stock zed moved to 1.31.0-1 on 2026-12-08, and a package providing zed 1.30.2 would be a downgrade for the author. topic/lsp-proxy was rebased cleanly onto v1.31.0 (the old commit stays as tag topic/lsp-proxy/v1; 3 unit tests pass on both). Not known yet: the build's time and size on a hosted runner (the first PR run prints them), and whether the conveyor's runner can build it. After it is served: rust-ide-one's depends 'zed' becomes 'zed-grenudi' (today pacman takes Arch's own zed). First CI builds (PR 62, workflow Arch zed): 2026-12-08, link failure in ring until -ffat-lto-objects was restored (22 min in); then the zed binary's thin LTO was killed for memory (SIGKILL) on the 16 GB runner after about 74 min of building. Now: no LTO and 16 GB swap; time and size of a passing build are not known yet.

Blocked by
: rust-ide-zed-rhizcut

About
: editor

Opened
: 2026-12-08

Needs
: build

Proof
: the Arch zed run on a PR passes: zeditor --version from the installed package


<a id="lsp-target-in-tmp"></a>
### LSP build folders filled /tmp: keep them in a disk cache with an end

Status
: done

Note
: 2026-12-09: front --run-server fell back to TMPDIR then /tmp (Claude's LSP tool sets neither AGENT_BUILD nor TMPDIR): 8.5 GB in one folder, /tmp 100% full, stopped another builder. Unused folders dropped by hand (1.6 -> 12 GB free). Now AGENT_BUILD, else rust-ide-one/lsp in the cache home; each start marks its folder .last-used and removes siblings named rust-analyzer-* unused 14 days (decision 2026-11-19-large-outputs-on-disk). A live server older than 14 days without a restart could lose its folder and rebuilds.

About
: agent-bridge

Opened
: 2026-12-09

Needs
: build

Proof
: src/front.rs an_unused_build_folder_is_removed_and_a_used_one_kept


<a id="references-in-fresh-worktrees"></a>
### The language server answers references in a fresh worktree and sees every crate of a lab, procedures/*.rs included

Status
: in-progress

Note
: 0.1.3 and 0.1.4 were released 2026-12-24 and held back before anybody installed them: 0.1.4's shared build folder could say that broken code is clean (research shared-build-folder-lies). 0.1.5-1 gives each workspace a folder begun from its sibling's. Next: the author installs it, the plugin updated, each repository warmed once, tried live, and the agents' answers counted again after some days.

About
: agent-bridge

Opened
: 2026-12-24

Needs
: build

Proof
: references-in-fresh-worktrees

Rank
: 1


<a id="servers-below-the-desk"></a>
### Agents' language servers run below every program of the machine's person, with two cargo jobs each

Status
: in-progress

Note
: Raised by linux-phone-oco's orchestration from surya's coordinator's measurement (2026-12-24 02:59, load 66): about half the busy CPU ran at nice -8, the broker, one rust-analyzer per worktree and its cargo check --workspace with a job per core; ananicy gives the desktop app's -8 to all it starts. Done in 0.1.3-1: proc::below_the_desk (nice -n 40, ionice -c 3, CARGO_BUILD_JOBS=2) starts the broker's bridges and the LSP tool's servers. nice does nothing on the lab while its scheduler is scx_lavd in power-save mode (lab-machine #360), so the cure there is less work: no cargo check unless diagnostics asks (decision 2026-12-24-agents-servers-check-only-when-asked), idle bridges ended after 10 minutes. Left: Claude Code's LSP tool starts a rust-analyzer of its own per session beside the broker's. The broker counted what a bridge holds in RAM only: idle servers, all in swap (1.7 GB each), were nothing to its 8 GiB budget; swap is counted since 0.1.3-1, and the bridge of a deleted worktree ends within seconds. Next: released, installed, measured on the lab.

About
: agent-bridge

Opened
: 2026-12-24

Needs
: build

Proof
: servers-below-the-desk

Rank
: 2


<a id="lsp-tool-shares-bridges"></a>
### Claude Code's LSP tool uses the broker's rust-analyzer instead of starting one per session

Status
: open

Note
: Seen 2026-12-24 on the lab: seven rust-analyzers of the LSP tool, up to 5 hours old, beside the broker's; they are outside its budget and its idle end. Look first at lspmux and at the broker speaking LSP; else an idle end for rust-ide-front --run-server.

About
: agent-bridge

Opened
: 2026-12-24

Needs
: research

Proof
: not written: two sessions' LSP tools on one project hold one rust-analyzer

Rank
: 3


<a id="one-server-per-repository"></a>
### One rust-analyzer serves all worktrees of a repository, each agent answered from its own worktree's files

Status
: in-progress

Note
: Measured and decided 2026-12-24 (research one-server-measured, lsp-clients-surveyed; decisions the-broker-speaks-lsp-itself, lsp-from-rust-analyzers-own-crates). Built and proved against the real rust-analyzer, not yet used by the broker: src/lsp.rs (many askers on one server; crash and hang are not ready for all), src/shared.rs (worktrees join and leave; one whose manifest cargo cannot read stays out) and src/tools.rs (references, definition, hover, diagnostics, rename_symbol in today's words, kept to the caller's worktree; edit_file with no server). Better than the bridge, and to be said in the release: a definition is the function, not its whole impl; columns count UTF-16 units; edit_file with an empty text removes the lines and leaves no blank one; a module's rename moves its file. Next: edit_file in the front for every kind; the broker's switch RUST_IDE_BROKER_SHARED with the budget, the idle end and the status counting shared servers; every proof of 0.1.4 with it on; then 0.2.0. Known: while one worktree joins (4 to 11 s) the others wait too.

About
: agent-bridge

Opened
: 2026-12-24

Needs
: build

Proof
: one-server-per-repository

Rank
: 1


<a id="outside-files-name-schemas"></a>
### plugin/hooks/hooks.json and the rust-analyzer settings name the schema of the program that reads them

Status
: open

Note
: land's schema guard refused both on 2026-12-24 (ideal-agent decision 2026-12-08-a-refused-schema-escalates-to-its-producer); landed with LAND_SCHEMA_OK=1, naming this item. Producers: hooks.json - anthropics/claude-code; rust-analyzer.toml and rust-analyzer-agents.toml - rust-lang/rust-analyzer, which prints its settings' schema (rust-analyzer --print-config-schema) and publishes none at a tag. ideal-agent's owner was asked to record both as producers. Next: a test here that holds both TOML files to the installed rust-analyzer's printed schema, which needs nobody's release; for hooks.json, what ideal-agent's owner finds for its own.

About
: agent-bridge

Opened
: 2026-12-24

Needs
: build

Proof
: not written: every key of settings/rust-analyzer*.toml is in rust-analyzer --print-config-schema, and a misspelt one fails

Rank
: 5


<a id="seed-survives-a-bump"></a>
### A sibling that once built an older version of a crate still gives its build of the version both use

Status
: open

Note
: From the review of 0.1.5, reproduced there: is_built_from (src/builds.rs) leaves out all of build/CRATE when one build in it has an unknown source, an older version's too, and what depends on the crate is compiled again. Costs time, never truth. Possible: leave out only the one build when its unknown source is in cargo's registry or git checkouts, and keep the whole-name rule for a source that is relative or inside a worktree; build script runs have no .d file, so prove that part. The reviewer's script: bump.sh.

About
: agent-bridge

Opened
: 2026-12-24

Needs
: build

Proof
: not written: tests/builds.rs, a sibling with third 1.0.0 and 1.0.1 built gives its 1.0.1

Rank
: 4
