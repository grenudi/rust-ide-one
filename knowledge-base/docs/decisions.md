<!-- Generated from data/ by tad. Do not edit by hand. -->

# Decisions

<a id="2026-12-02-its-own-tad-base"></a>
### 2026-12-02-its-own-tad-base

Date
: 2026-12-02

Brief
: rust-ide-one keeps its own tad base, following ideal-knowledge-base: its parts as subjects, and the IDE's decisions, research, backlog and the author's words that led to them

Decision
: tad init and idealkb's follow.sh at 0.27.0; its own part: a subjects table (composition, editor, language-server, agent-bridge) that about may name, with backlog items; README with its map and a README per folder; one CI job running make verify. The IDE records made in grenudi/ideal-agent before this repository existed move here (next change), and ideal-agent keeps a pointer. The author's turns that shaped it are recorded here as data.

Why
: The author, 2026-12-02 (relayed by the Top Coordinator): 'where currently we dont have a place where to place rust-ide-one records, well, now we do, since we made that repo and it can get proper ikb system of its own (the right way, with latest improvements, organizings and so on, with consultation from our steward or something)'. The steward's structure review (2026-12-02): README map and folder READMEs, CI on make verify, the subjects sharpened, the IDE records to move (ideal-agent's 2026-11-17-one-home-for-agent-know-how: a project's domain stays in its own data).

Rejected
: Keeping the IDE records in ideal-agent's base: they are this project's domain, there only because this repository did not exist yet. A subject for the author's words: they are a kind of record, not a thing records are about. A layout check in CI now: ideal-agent's layout-check has no pinned install another repository can run (raised to ideal-agent's builder).

About
: composition


<a id="2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server"></a>
### 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server

Date
: 2026-12-02

Brief
: One composed Rust IDE on Zed; agents rename, navigate and read diagnostics through rust-analyzer via what the composition declares; its own repository; ACP's LSP proxy upstream

Decision
: One composed IDE, not one we write: Zed is its base and the author's window - Zed on the lab machine opened from his machine by Zed's remote development, rust-analyzer running on the lab. Agents use it daily for Rust through its language server, not grep and sed: they rename, find references and read diagnostics through rust-analyzer, and cargo stays the build and test. Until Zed lets an agent ask its own language servers, agents reach rust-analyzer through what the composition declares - Claude Code's LSP tool (navigation, diagnostics after each edit) and mcp-language-server's rename - from the same rust-analyzer settings Zed reads, so the two can't drift apart. The composition's definition lives in its own repository, rustnix grown project-independent (name and place by the author's word): a nix pin of Zed, rust-analyzer and the bridge, Zed's settings, and a Claude Code plugin agents install like ideal-agent. When an agent finds something the engines offer and the composition does not expose, it improves the composition; a lack in an engine is an upstream item - first ACP's LSP proxy (PR #2154), which makes agents work through Zed's own rust-analyzer and retires the bridge, and the bridge's gaps - each only on the author's word. Presence, live watching and claims of intent are later work (items rust-ide-presence-later, intent-claims).

Why
: The author's words (turn 2026-12-02-one-rust-ide-for-agents-and-author): one home for the toolset, used by agents and himself, so it can't drift, and Zed preferred as Rust and lighter than a browser editor. Measured (research rust-ide-rename-measured): agents rename by pattern today (447 sed -i on .rs in 400 transcripts, 0 language-server calls); rust-analyzer's rename was right first time on a real osfact rename and exact where the name is ambiguous (4 occurrences where text gives 20), at 7-11 s and 1.6-1.7 GB per cold bridge. On a name written qualified everywhere the text loop was as right and as cheap, so the gain is certainty on any name and diagnostics without a cargo run, not tokens. Landscape (research rust-ide-landscape): Zed keeps rust-analyzer and agents on the lab with the window remote, and its settings are declarative; what it lacks for agents is one protocol step already proposed upstream with a Zed patch. The first step settles the biggest unknown cheaply: tests/ide_rename.rs already passes against a stand-in composition.

Rejected
: VS Code (VSCodium, code-server or openvscode-server) with Open Collaboration Tools as the base: it meets 'agents through the IDE' today (Claude Code's extension gives getDiagnostics, an MCP extension inside VS Code serves its rename, OCT self-hosts collaboration), but it is the browser-based editor the author would rather not live in, and what Zed lacks is one open protocol step - kept as the fallback if ACP's LSP proxy stalls. Serena as the bridge: Python, now GPL-3, outside our stack (practice 21). Claude Code's LSP tool alone: it can't rename. An LSP client or IDE of our own: the author asked for composition, and every piece exists. rustnix as it is: per project and VSCodium-based - its nix-pinned, declared approach is kept and made project-independent. Zed's collaboration server self-hosted: it needs zed.dev sign-in and its self-hosting docs were removed. Agents using rust-analyzer beside the IDE with nothing declared in common: the drift the author warned of.

About
: composition

Research
: rust-ide-rename-measured

Scope
: the author; every agent writing Rust (builder, programmer); the composition's keeper; ideal-agent's cards and skills

Tracked by
: rust-ide-repository


<a id="2026-12-02-zed-through-our-rhizcut"></a>
### 2026-12-02-zed-through-our-rhizcut

Date
: 2026-12-02

Brief
: Zed is used through our own rhizcut: an integration cutting whose topics rhizoid assembles onto each stable release, built by nix on the lab; rejected topics stay carried

Decision
: Zed is used through our own rhizcut of it, never as a plain download or a distribution's package. How it is built: grenudi/zed (fork on the author's word) as an integration cutting of git-rhizoid - its tracking branch zed-industries/zed's, never committed to; our changes as topic branches (first the ACP LSP proxy's Zed side from PR #2154, then what the composition needs), each a known-good or trying entry of an assemble list whose base is a Zed stable release tag; `rhizoid assemble` merges them with rerere into a tag per release. How it is kept on the lab: the composition's repository pins that assembled tag, and its nix expression builds Zed from it (nixpkgs' zed-editor with our source; a user build, no root) as a job on the lab under its keeper, the window opened from the author's machine by remote development. Cadence: Zed makes a stable minor every Wednesday and 1-3 patch releases a week (12 stable tags 2026-10-14..11-25); we follow stable only - on each new stable tag the topics are carried onto it and assembled, built, tested by tests/ide_rename.rs and the composition's own checks, and installed; a conflict or a failing test stops the move and the lab keeps the last good build. Upstream and rejection: each topic goes upstream as a GitHub pull request on the author's word; accepted, it drops out at the next release (already-in); rejected, it stays a carried topic in the list, named by its upstream item, and keeps composing onto new releases. What rhizoid lacks for this goes to the rhizoid lane as backlog rows (below), and item rust-ide-zed-rhizcut waits on them.

Why
: The author (turn 2026-12-02-zed-through-our-rhizcut): if Zed is chosen, use our rhizcut so we keep up with upstream automatically, improve Zed properly, compose patches to upstream, and keep rejected ones without colliding. rhizoid already has the parts that fit: integration cuttings (topics with no patch branch, a kernel's way), assemble with rerere and recipe tags, send-back drafts, cut tags, bump on a timer. Measured: Zed's cadence (weekly minor, 1-3 patches a week) is too fast for topics moved by hand, which is what rhizoid's update says of an integration cutting today.

Rejected
: Branch mode (one rhizoid/patch branch merged from tracking): it mixes every change into one branch, so a topic can't go upstream or be dropped on its own. Following Zed's preview channel or main: twice the churn for no need of ours. pacman's zed: no place for our topics, and root to install. Building every patch release: the minor per week is enough unless a patch fixes what we use - the follow takes the newest stable tag, whichever it is, at most once a day.

About
: editor

Research
: rust-ide-landscape

Amends
: 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server

Scope
: the author; the rhizoid lane; the composition's keeper on the lab

Tracked by
: rust-ide-zed-rhizcut


<a id="2026-12-02-composition-is-rust-ide-one"></a>
### 2026-12-02-composition-is-rust-ide-one

Date
: 2026-12-02

Brief
: The composition lives in grenudi/rust-ide-one, not rustnix; Zed's fork is grenudi/zed; a user build of Zed on the lab is allowed

Decision
: The composition's repository is grenudi/rust-ide-one, a new one (not rustnix, whose nix-pinned, declared way it takes); Zed's fork for our rhizcut is grenudi/zed (made 2026-12-02); building Zed on the lab as a user job (nix, no root) is allowed. The rest of 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server and 2026-12-02-zed-through-our-rhizcut stands.

Why
: The author, 2026-12-02 (turn 2026-12-02-rust-ide-one-fork-and-user-build): yes to the fork, a new repository under grenudi named rust-ide-one ('one' the system everything is growing into), yes to a user build; the Top made both repositories.

Rejected
: Growing grenudi/rustnix: the author chose a new repository.

About
: composition

Amends
: 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server

Scope
: the author; whoever builds rust-ide-one; the rhizoid lane; the lab's keeper

Tracked by
: rust-ide-repository


<a id="2026-12-02-ide-records-moved-here"></a>
### 2026-12-02-ide-records-moved-here

Date
: 2026-12-02

Brief
: The IDE's decisions, research, backlog, sources and session log made in ideal-agent's base move here whole, ids kept; ideal-agent keeps a pointer

Decision
: Moved whole, same ids and dates, from grenudi/ideal-agent main: decisions 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server and -composition-is-rust-ide-one (about composition), -zed-through-our-rhizcut (editor); research rust-ide-landscape (composition) and rust-ide-rename-measured (agent-bridge, its material research/agent-bridge/2026-12-02/, a copy: the same file is also the material of ideal-agent's how-agents-write-rust-now); backlog rust-ide-repository, -on-the-lab, -presence-later (composition), -zed-rhizcut (editor), -agent-bridge, -bridge-gaps, -acp-lsp-upstream (agent-bridge); their 15 sources; session log 2026-12-02-rust-ide-research. The rows were carried as they were, only about re-cut onto this base's subjects, and checked by tad check against this base's rules. Stays in ideal-agent: how-agents-write-rust-now, rust-ide-cards-and-skills (waits on this base's rust-ide-agent-bridge), tests/ide_rename.rs.

Why
: The author, 2026-12-02: rust-ide-one records now have a place of their own. The steward's structure review named what moves and what stays (2026-11-17-one-home-for-agent-know-how: a project's domain stays in its own data).

Rejected
: Re-typing each row through ikb record by record: 27 long rows retyped risk changing the words; carried whole and checked by tad check keeps them exact. Renaming the ids without the rust-ide- prefix: commits, tests and messages cite them. Moving the research material out of ideal-agent: it is shared with a row that stays.

About
: composition


<a id="2026-12-02-the-base-in-knowledge-base"></a>
### 2026-12-02-the-base-in-knowledge-base

Date
: 2026-12-02

Brief
: The base lives in knowledge-base/, named by the root tad.toml; the repository's root is left for the IDE's own files

Decision
: git mv of tables.toml, data/, records/, queries/, docs/, research/ and bin/ into knowledge-base/; tad.toml at the root with base = "knowledge-base"; idealkb.toml (the pin), AGENTS.md (pointing in), CLAUDE.md (@AGENTS.md, @knowledge-base/AGENTS.md), README, Makefile, LICENSE and .github/ stay at the root; knowledge-base/AGENTS.md holds idealkb's part and knowledge-base/README.md its map. tad 0.8.0 pinned (knowledge-base/bin/install-tad.sh); ikb 0.8.0 is needed to find the base from the root (idealkb's install-ikb.sh still pins 0.6.1: asked of its owner). Followed idealkb 0.31.0 in the same change.

Why
: The author, 2026-12-02 (turn 2026-12-02-141941): 'yes, that makes sense ... maybe it will be more informative to keep the ful name - knowledge-base for the folder'. idealkb decisions 2026-12-02-a-base-may-live-in-a-folder and 2026-12-02-the-base-key-is-tads (v0.31.0, tad 0.8.0). Checked: tad check and make verify from the root and from inside knowledge-base/; tad 0.8.0 checks ideal-agent, docs and walleye's base unchanged.

Rejected
: tad init knowledge-base: it writes .github/workflows and bin/install-tad.sh inside the folder (tad-engine item init-in-a-folder); tad.toml written by hand, the workflow kept at the root. Two bin/ folders (install-tad at the root, idealkb's tools in the base): one bin/, in the base, where follow.sh lays idealkb's tools.

About
: composition


<a id="2026-12-03-the-composition-design"></a>
### 2026-12-03-the-composition-design

Date
: 2026-12-03

Brief
: The composition's design: settings/, plugin/, a nix flake, one rust-analyzer.toml both read, a bridge per worktree, tests; for the author's review before building

Decision
: The composition's design: layout, nix, one settings file, the agent side, the author's side, updates, tests. Whole, so the build follows it.

LAYOUT (one meaning per folder; the repository's root stays for its own entry files):
- flake.nix, flake.lock - the pins and what is built from them: packages rust-analyzer, mcp-language-server, bridge (the one command agents run), zed-settings, later zed. Nothing else holds a version.
- settings/ - what is configured, as data: rust-analyzer.toml (THE one set of rust-analyzer settings), zed.json (Zed's own settings, with no rust-analyzer option in it).
- plugin/ - the Claude Code plugin agents install: .claude-plugin/plugin.json, .mcp.json (server rust), lspServers for Claude Code's LSP tool, one launcher that execs the flake's bridge. The repository's .claude-plugin/marketplace.json points at it.
- tests/ - the composition's own Rust checks; knowledge-base/ - the base (unchanged).
- ideal-agent's tests/ide_rename.rs stays where it is: it is the proof an agent's work meets, run with RUST_IDE at a checkout of this repository.

NIX: a flake. It pins nixpkgs by revision (478c831 today: rust-analyzer 2026-11-23, mcp-language-server 0.1.1) and flake.lock holds the hash. It builds as a user: the machine's nix daemon builds, we need no root and install nothing system-wide; the lab's nix needs flakes turned on (a user-level ~/.config/nix/nix.conf line, or the flag in the launcher). The built outputs are kept by a gc root at a fixed place (nix build --out-link under ~/.local/share/rust-ide-one/), so a garbage collection never takes the IDE from a running session; the research's stand-in used the same.

ONE SET OF rust-analyzer SETTINGS: settings/rust-analyzer.toml is the only place they live. rust-analyzer reads that file itself, whichever client starts it - Zed (through the flake's zed-settings, which carries only the binary path) or the bridge (the flake's bridge starts the pinned rust-analyzer, which finds the same file through the user config path the flake sets). Enforced by two checks: zed-settings is built from settings/zed.json and a check refuses a rust-analyzer option in it (initialization_options), and a test asks rust-analyzer, started once as Zed would and once as the bridge does, for its effective configuration and compares them. If the first test shows rust-analyzer.toml is not read from the path we can set, this decision is amended: the flake then renders both clients' options from settings/rust-analyzer.toml.

THE AGENT SIDE: an agent installs the plugin once (/plugin marketplace add grenudi/rust-ide-one, then install); its .mcp.json starts the bridge for ${CLAUDE_PROJECT_DIR}, so each worktree gets its own bridge, with its own CARGO_TARGET_DIR (two on one target dir failed). The bridge exposes mcp-language-server's tools: rename_symbol, references, definition, hover, diagnostics, edit_file; Claude Code's LSP tool adds navigation and diagnostics after each edit. Agents use rename and references for Rust instead of sed; cargo stays build and test. Fallback: while rust-analyzer indexes or is down ("No references found", "content modified", no answer), an agent asks again a few times, then falls back to cargo check and to grep on a qualified name, and says that it did. Memory: 1.6-1.7 GB per bridge, 2.8 GB peak per whole workspace; one bridge per working worktree is the budget until the bridge's lack of an exit when its input closes is fixed (backlog rust-ide-bridge-gaps) - the launcher runs the bridge so that it ends with its session.

THE AUTHOR'S SIDE: Zed on the lab, window on his machine by Zed's remote development. Once: install Zed on his machine and add the lab as a remote host; the lab side is the composition's own build (zed-settings and the pinned rust-analyzer), installed by the lab's keeper (backlog rust-ide-on-the-lab) - never by hand. Until the rhizcut is built, upstream Zed's stable tag is pinned.

UPDATES: pins move only by `nix flake update` on a branch, and the move lands only when tests/ide_rename.rs and the composition's checks pass on it; a timer can open that branch weekly. The Zed rhizcut (decision 2026-12-02-zed-through-our-rhizcut) changes one input: the zed package builds from grenudi/zed's assembled tag instead of upstream's stable tag; nothing else in the layout moves. When ACP's LSP proxy (PR #2154) lands in Zed, agents work through Zed's own rust-analyzer, and the bridge and plugin's .mcp.json are retired - upstream only on the author's word.

TESTS THAT PROVE IT: tests/ide_rename.rs (ideal-agent) with RUST_IDE at this checkout - rename of one of two functions named read, cargo checks what is left (passed against the stand-in, 6.6 s warm); the settings test above; a plugin test that .mcp.json parses, its launcher starts, answers initialize and exits when its input closes (the exit is the gap being fixed); a fallback test that a first answer of "No references found" is asked again, not taken.

HOW IT FITS: practice 46 - the composition gets a row in the tools table (what it models: Rust's symbols, references and diagnostics of a workspace; how to ask: the bridge's tools, or `rust-ide-bridge` for a workspace) so an agent asks the owner and never greps rust-analyzer's files; the tools table is ideal-agent/docs', and the row is a change to it by its owner. Toward one (one-research decision 2026-12-02-one-is-the-join-among-owners): rust-analyzer is the owner of Rust's own typed graph, the composition the one declared shape it is asked in, and agents and the author the views over it; the later join (osfact's parts referring to crates) goes through this answer, never around it.

Build order after the author's review: rust-ide-repository (the layout, flake, plugin, settings, the first test of the settings mechanism), then rust-ide-agent-bridge (lspServers, fallback, launcher exit), then rust-ide-on-the-lab.

Why
: The author (turn 2026-12-03-012257): asked, before building, whether there is a design and whether the research is solid. This note is built from rust-ide-landscape, rust-ide-rename-measured, the stand-in that passes tests/ide_rename.rs and a look around (rust-ide-composition-looked-around), which says where it is thin.

Rejected
: A non-flake nix (npins or a channel): no lock for the whole closure, and no `nix run` for the plugin's launcher; flakes need a one-line user setting, no root. rustnix's way as it is: per project. Static store paths in .mcp.json or Zed's settings (what the stand-in did): they break on each pin move; the flake writes them. rust-analyzer options carried by each client (initializationOptions in Zed and the bridge both): the drift the author warned of, kept only as the fallback if rust-analyzer.toml is not read. The ide_rename test copied into this repository: two copies drift; it stays with ideal-agent, the proof agents meet. Installing Zed, nix settings or the bridge system-wide or with root: the author's limit. A bridge per agent session with no budget: 1.6 GB each. Building before the author had seen the design: the author asked (2026-12-03) - the code built that morning (a flake with the bridge and zed-settings, a plugin, the test green) is set aside on a branch, not landed.

About
: composition

Research
: rust-ide-composition-looked-around

Amends
: 2026-12-02-composition-is-rust-ide-one

Scope
: the author; whoever builds rust-ide-one; the lab's keeper; ideal-agent's tools table

Tracked by
: rust-ide-repository


<a id="2026-12-03-the-design-as-rows"></a>
### 2026-12-03-the-design-as-rows

Date
: 2026-12-03

Brief
: The design is this base's rows - parts, answers, links, limits, proofs, questions, changes, decisions; DESIGN.md is rendered from them by tad q design, kept fresh by make verify

Decision
: The composition's design is the rows of this base: its parts (parts), how each answers the same questions (answers; what each touches is links), its limits and lifetimes (limits), the tests that prove it (proofs), its open questions (questions), what held and what changed from the first draft (changes), and these decisions. DESIGN.md at the repository's root is their rendering for people, made by one named query: tad q design --format json | jq -r '.[].md' > DESIGN.md. Nobody edits DESIGN.md; make render writes it with the other pages, and make verify (CI) fails when it is not fresh - its one mover. The first draft (2026-12-03-the-composition-design) is superseded whole; what held of it is restated in the decisions of 2026-12-03 and in changes, point by point.

Why
: The author, 2026-12-03 (turn 2026-12-03-013001): the design goes into rust-ide-one's base, and a render into .md from it. one-research F3: state is a record, text a rendering of it.

Rejected
: The design as one long decision, as the draft was: places, versions, states and figures in prose, which go stale unseen (one-research F3). A hand-written DESIGN.md: a second copy of the rows. tad render's one page per table alone: no summary first, no plain words, no diagrams. one-research's answers table referred to across bases: tad cannot refer into another base yet (one-research backlog tad-joins-another-owners-answer); the question ids are copied here and named a copy, with no mover until it can. DESIGN.md under knowledge-base/docs/: that folder is tad render's; the document is the repository's entry for people, at the root, like one-research's OVERVIEW.md.

About
: composition

Research
: rust-ide-design-after-ways

Supersedes
: 2026-12-03-the-composition-design

Scope
: the author; rust-ide-one-builder; whoever changes the design

Tracked by
: rust-ide-repository


<a id="2026-12-03-every-answer-from-its-owner"></a>
### 2026-12-03-every-answer-from-its-owner

Date
: 2026-12-03

Brief
: One owner per fact: flake.lock for versions, a declarer per place, build at install and run from it, one rust-analyzer.toml read as its user file, no client options

Decision
: Every fact of the composition has one owner, is asked of it in the shape it declares, and is answered by the stage that knows it.

VERSIONS: flake.lock is the one owner of every version in the composition (rust-analyzer, the bridge, later Zed). It is asked - nix flake metadata --json for the pin, nix eval --json .#packages.SYSTEM.NAME.version for a part, the binary's own --version for what is running - and no row, README, brief, plugin.json or settings file writes a version down.

PLACES (one-research F4): every place has one declarer, and launchers and checks ask it. The built composition's gc root: the flake's install app declares it once. The worktree: Claude Code's CLAUDE_PROJECT_DIR. A worktree's build folder: ideal-agent's build home (AGENT_BUILD), per worktree. rust-analyzer's settings: a store path the flake builds. The lab's Zed host settings: written by the install app.

STAGES (one-research F7): the composition is built at install (the install app: nix build into the gc root) and only run from what is installed; a session's start never builds (Claude Code's MCP start timeout is 30 s). A check asks the stage it speaks of: what a session runs is asked of the binary in the gc root, not of flake.lock; whether the lab runs main's pin is asked by comparing the gc root's derivation with main's flake.

SETTINGS: one file, settings/rust-analyzer.toml, built into a directory the composition owns. The flake's rust-analyzer is a wrapper that sets XDG_CONFIG_HOME to that directory for rust-analyzer alone, so the file is rust-analyzer's user settings whoever starts it. Every client - Zed through lsp.rust-analyzer.binary.path, the bridge, Claude Code's LSP tool through lspServers - starts that wrapper and sends no options of its own (a client's global options would beat the file). A check refuses rust-analyzer options in Zed's settings and in lspServers. The proof asks behaviour, not a log: a setting with a visible effect (check.command = clippy) shows a clippy lint through each client (proof one-settings). An option the TOML file does not support yet is recorded as found (question ra-toml-options), and only for such options the flake renders client options from the same file.

DECLARED SHAPES (one-research F2): the bridge's tools are what MCP tools/list answers, never listed in our text; the composition gets a row in ideal-agent's tools table saying what it models (a Rust workspace's symbols, references and diagnostics, by rust-analyzer) and how to ask it (the plugin's MCP server rust; nix eval for versions) - a change ideal-agent's owner makes. What has a state (installed, which pin, how many bridges run) is read off the machine or the repository, never written as prose (F3).

Why
: one-research's ways (ideal-agent 0.3.86) and F4; research rust-ide-design-after-ways: the bridge cannot be given settings, client options beat the user file, the start timeout is 30 s

Rejected
: Options carried by each client (Zed's initialization_options, lspServers.initializationOptions): the bridge cannot carry any (mcp-language-server issue #41), and a client's global options beat the file - two owners that drift. A workspace rust-analyzer.toml in each project: every project would hold a copy of the IDE's settings. The user's own ~/.config/rust-analyzer: shared with whatever else the user runs and not pinned with the flake. Reading the effective configuration from RA_LOG: parsing text; rust-analyzer cannot be asked it, and that missing question is raised (backlog rust-ide-effective-config) instead of parsed around. nix run at a session's start (the set-aside code): builds at start and can exceed the 30 s start timeout. Static store paths in .mcp.json (the stand-in): stale at each pin move. Versions written into backlog titles and plugin.json (as the draft's rows did): copies without a mover.

About
: composition

Research
: rust-ide-design-after-ways

Scope
: rust-ide-one-builder; the lab's keeper; ideal-agent's tools table; every agent writing Rust

Tracked by
: rust-ide-repository


<a id="2026-12-03-the-bridge-patched-then-tried"></a>
### 2026-12-03-the-bridge-patched-then-tried

Date
: 2026-12-03

Brief
: Bridge: mcp-language-server with its open fixes carried (exit on EOF, fresh buffers), Claude Code's LSP tool for reading; rust-analyzer-mcp tried on the same proofs; ACP the end

Decision
: The first build keeps mcp-language-server as the agent bridge, packaged by the flake with two patches carried from its open pull requests: exit when its input closes (#140) and rename against fresh buffers (#141). Each patch is a carried upstream item named beside it in the flake and dropped when upstream merges it (upstream is unmaintained since 2025-06, so we carry, and nothing is sent without the author's word). Claude Code's LSP tool, declared in the plugin's lspServers with the same rust-analyzer wrapper, serves reading: definition, references, hover, symbols, diagnostics after each edit.

The bridge's first research step is a trial of zeenix/rust-analyzer-mcp against the same proofs (backlog rust-ide-bridge-trial): if it passes ide-rename and the stale-buffer case and ends with its session, it replaces mcp-language-server - it is Rust, maintained, and answers readiness itself (it refuses while rust-analyzer loads). Its edits are returned, not applied: the trial measures what applying them costs an agent.

Until the bridge answers readiness itself, the agent's fallback - ask again on 'No references found' or 'content modified', then cargo check - is a workaround, marked so in the plugin's instructions with its item (rust-ide-bridge-gaps).

The end is ACP's LSP proxy: when agents in Zed can ask Zed's own rust-analyzer, the bridge and the plugin's MCP server are retired (backlog rust-ide-acp-lsp-upstream).

The vectors weighed (cost in agent-hours, read 2026-12-03): (1) mcp-language-server patched - measured passing ide-rename, 2-4 h, risk: carrying patches on a dead upstream; (2) rust-analyzer-mcp - Rust, maintained, readiness; not in nixpkgs, edits not applied, lifecycle unread; 4-8 h to trial; (3) our own Rust bridge - all gaps ours to close, 15-30 h; (4) Claude Code's LSP tool alone - no rename; (5) wait for ACP #2154 - an open draft, no reviews.

Why
: research rust-ide-design-after-ways: mcp-language-server measured passing ide-rename but unmaintained, lingering and unsafe on stale buffers; rust-analyzer-mcp maintained and ready-aware but untried

Rejected
: mcp-language-server as it is: it outlives its session (measured 2026-12-02) and can corrupt a file edited after it was opened (PR #141, read). Serena: Python (practice 21) and a GPL-3 application. Our own Rust bridge now: it rewrites what exists; it stays the way if both trials fail. Claude Code's LSP tool alone: no rename, which is the core. Waiting for ACP #2154 alone: an open draft RFD with no reviews and its Zed patch on a fork. Making rust-analyzer-mcp the first build untried: README-only knowledge, not packaged, edits not applied.

About
: agent-bridge

Research
: rust-ide-design-after-ways

Scope
: rust-ide-one-builder; every agent writing Rust

Tracked by
: rust-ide-agent-bridge


<a id="2026-12-03-the-composition-limits-have-owners"></a>
### 2026-12-03-the-composition-limits-have-owners

Date
: 2026-12-03

Brief
: Every finite thing the composition makes has an owner, an end and a measure: bridges end with their session, memory budgeted by who starts sessions, build folders end with worktrees

Decision
: Whatever the composition makes that is finite or temporary has an owner, an end and a measure, each a row of limits; the patrol's round reads the measures.
- A bridge and its rust-analyzer: owned by the agent session that started it, ended when that session's input closes (the carried exit patch); measured as bridges whose session is gone.
- Memory: the composition owns the per-bridge figure (a measured row with its day); the number running at once is owned by whoever starts sessions (orchestration), against a budget the lab's keeper sets - not set yet (question memory-budget).
- A worktree's build folder: one per worktree under the build home; it ends with its worktree, removed by whoever removes the worktree (question target-dir-ends names the step).
- The gc root: one per user, replaced by the install app at each pin move; the old closure is freed at the lab keeper's next garbage collection.
- Zed's remote servers on the lab: Zed adds one per client version and nobody removes the old ones - a limit nobody owns, recorded as such.
- A pin move's branch: lands when the proofs pass, or is closed within a week with the failing proof recorded.
- Claude Code's 30 s start timeout: Claude Code's limit; the composition keeps under it by never building at start.

Why
: one-research F5 (6 of 47 pains were limits nobody owned); measured 2026-12-02: a bridge outlives its session, 1.6-1.7 GB each, two on one build folder fail

Rejected
: The draft's 'one bridge per working worktree is the budget' with no owner and no measure. One shared bridge for every worktree: one build folder failed, and one session's rename would reach another's files. Killing bridges by a timer: a measure taken for an owner.

About
: composition

Research
: rust-ide-design-after-ways

Scope
: rust-ide-one-builder; orchestration (who starts sessions); the lab's keeper; ideal-agent's patrol

Tracked by
: rust-ide-agent-bridge


<a id="2026-12-03-zed-server-follows-the-client"></a>
### 2026-12-03-zed-server-follows-the-client

Date
: 2026-12-03

Brief
: Until the rhizcut, Zed's lab server is the one Zed fetches to match the author's client exactly; the composition owns only the lab's Zed settings (rust-analyzer's path, no options)

Decision
: Until our rhizcut builds Zed (decision 2026-12-02-zed-through-our-rhizcut), the author's Zed is upstream's stable release on his own machine, and its remote server on the lab is the one Zed itself fetches to match it exactly. The owner of Zed's version is then the author's client; the composition owns only the lab's Zed host settings - lsp.rust-analyzer.binary.path pointing at the gc root's rust-analyzer wrapper, with no rust-analyzer options - written by the install app into the lab user's ~/.config/zed/settings.json, which Zed merges after the client's and lets win. With the rhizcut, client and remote server are built from one tag and the composition owns both.

Why
: research rust-ide-design-after-ways: the remote server must match the client's exact version; the host's settings win; binary.path resolves on the host

Rejected
: Building Zed's remote server ourselves now: it must match the author's client exactly, and his client's next update would break it. Pinning his client by nix: his machine is not ours to change, and what it runs is not known. A project .zed/settings.json: one copy per project, under worktree trust rules.

About
: editor

Research
: rust-ide-design-after-ways

Amends
: 2026-12-02-composition-is-rust-ide-one

Scope
: the author; rust-ide-one-builder; the lab's keeper

Tracked by
: rust-ide-on-the-lab


<a id="2026-12-03-plugin-enabled-per-rust-repository"></a>
### 2026-12-03-plugin-enabled-per-rust-repository

Date
: 2026-12-03

Brief
: The plugin is enabled per Rust repository by its own .claude/settings.json, not for every session; the plugin lives in plugin/

Decision
: The plugin is enabled per Rust repository, not for every session: each Rust repository's own project settings (.claude/settings.json: extraKnownMarketplaces rust-ide-one from github grenudi/rust-ide-one, enabledPlugins rust-ide-one@rust-ide-one) are committed in that repository through its owner's way, so a session working in Rust has the bridge and a session elsewhere starts none (one bridge per worktree being worked in). rust-ide-one does it for itself first. The plugin moves to plugin/ (marketplace source ./plugin): at the repository's root its .mcp.json would also be read as a project MCP file, where ${CLAUDE_PLUGIN_ROOT} is unset. Rust repositories asked, by message to their owners, not pushed to: ideal-agent, ideal-knowledge-base, lab-tools, git-rhizoid (rhizoid), tad-engine.

Why
: The author (turn 2026-12-03): 'do what best fits our ways' on whether the plugin is for Rust repositories only or every session. Ways: per repository, declared in the repository, committed through its owner; one bridge per working worktree (limit bridge-lifetime) is a limit nobody should start in a non-Rust session.

Rejected
: Enabling it in the user's settings for every session: a 1.6 GB bridge in each session that never touches Rust. A project-level .mcp.json at the root: it would load beside the plugin's server with the plugin's variables unset. Pushing the settings into repositories we do not own: each owner commits its own.

About
: agent-bridge

Scope
: rust-ide-one; the owners of ideal-agent, ideal-knowledge-base, lab-tools, git-rhizoid, tad-engine; agents working in Rust

Tracked by
: rust-ide-agent-bridge


<a id="2026-12-03-zed-local-now-remote-kept"></a>
### 2026-12-03-zed-local-now-remote-kept

Date
: 2026-12-03

Brief
: Zed local on the lab now (rust-ide-zed: nixpkgs zed-editor, own data folder, composition settings, the host's NVIDIA GPU); remote development kept, declared, not installed

Decision
: Zed is used two ways, both read from the same composition and settings, and only the first is installed now. LOCAL, today: Zed runs on the lab machine the author works on; the composition installs it as a user build (nix, no root): the flake's `rust-ide-zed` command, linked into ~/.local/bin by the install app, starts nixpkgs' zed-editor (an upstream stable release at the locked revision, until the rhizcut) with a data folder of its own (--user-data-dir ~/.local/share/rust-ide-one/zed) whose settings.json is the composition's zed-settings (rust-analyzer's wrapper path, no options; auto_update off, so Zed changes only with the pin). It draws with the host GPU: settings/host-gpu.json names the host's Vulkan driver manifest and its userspace folder (the host's, because they must match its kernel module), and the wrapper gives Zed a folder of symlinks to those libraries plus nix's libglvnd and X11 libraries; mesa's software Vulkan stays listed only as the fallback. REMOTE, kept as a supported way, unchanged by this decision (2026-12-03-zed-server-follows-the-client stands): his window on another machine, reached over SSH by whatever network he uses (a VPN too), with Zed's remote server on the lab starting the composition's rust-analyzer; the lab side is the same zed-settings, which Zed's host settings (the lab user's ~/.config/zed/settings.json) can be - a declared output of the flake, not installed now. The GPU declaration matters where the window draws: the author's own machine in that case, not the lab. Zed asks to trust a folder before it starts rust-analyzer there: the author trusts each project once.

Why
: The author (2026-12-03): 'its the same lab machine that we are on', then 'remote development is still part of the design and can be used in future ? over network protocols through vpn and so on ?'. Measured (research rust-ide-zed-on-the-lab-measured, rust-ide-zed-gpu-measured): the cached nixpkgs zed-editor 1.30.2 opens on the GTX 1080 and starts the composition's rust-analyzer wrapper.

Rejected
: Dropping remote development: the author keeps it. Software Vulkan as the default: awful performance, and the popup the author saw. ZED_ALLOW_EMULATED_GPU=1: hides the gap. nixGL with NVIDIA's installer for the version: a 300 MB hash-pinned download for what the host's own userspace already gives. LD_LIBRARY_PATH=/usr/lib: host libraries would beat nix's for everything. Writing the author's ~/.config/zed/settings.json: his own settings stay his. Trusting every worktree in the shipped settings: his choice per folder.

About
: editor

Research
: rust-ide-zed-on-the-lab-measured

Amends
: 2026-12-03-zed-server-follows-the-client

Scope
: the author; the lab; whoever installs the composition

Tracked by
: rust-ide-on-the-lab


<a id="2026-12-03-the-features-are-rows-visual-studio-the-reference"></a>
### 2026-12-03-the-features-are-rows-visual-studio-the-reference

Date
: 2026-12-03

Brief
: The list of what makes it an IDE is the features table (one row per feature or language, owner and gap), rendered as FEATURES.md; Visual Studio for C# is the reference

Decision
: PROPOSED, for the author's review. The features table in this base is the living list. Each row: what Visual Studio does, what the server, Zed and agents give, a status, the gap, its owner and the backlog item that closes it. A builder who lands a feature sets its row in the same change. FEATURES.md is rendered from the rows by tad q features-doc, in plain words, summary first.

Why
: The author asked for a list against Visual Studio and for something the work follows; rows are what this base keeps and renders (decision 2026-12-03-the-design-as-rows). A document of its own would drift from the work.

Rejected
: A one-off comparison document: it ends the day it is written. A checklist in AGENTS.md: instructions hold ways, not specifics (practice 46). Copying Visual Studio's menu one to one: many entries (designers, live unit testing) do not exist for Rust; the table says 'not wanted' for the ones we looked at.

About
: ide-features

Research
: rust-ide-visual-studio-reference

Scope
: rust-ide-one builders, the author's review

Tracked by
: rust-ide-features-list-kept


<a id="2026-12-03-toml-through-tombi-from-the-owners-schemas"></a>
### 2026-12-03-toml-through-tombi-from-the-owners-schemas

Date
: 2026-12-03

Brief
: TOML: the composition pins Tombi and its Zed extension; each format's owner publishes its schema and pins #:schema in the file; the composition writes no schema

Decision
: PROPOSED, for the author's review. The composition pins Tombi (nixpkgs) and enables the TOML and Tombi extensions; it points Zed at the pinned binary. Tombi reads the #:schema line each file carries, then SchemaStore for Cargo.toml and the like. The owner of a format (osfact for parts, distros, declarations, install and device files; tad-engine for tables.toml and tad.toml; ideal-knowledge-base for idealkb.toml) publishes the schema generated from its types and pins it in each file. Three items wait for a message from the Top to those owners.

Why
: osfact already does it (27 files pin a schema, held byte-equal by a test); a schema written beside the type drifts from it (practice 46, one-research's 'ask the owner in a declared shape'). Tombi is what Zed's docs name, maintained, MIT, in the locked nixpkgs.

Rejected
: Taplo: older, quieter, Zed has no extension pointing at it. Schemas written in this repository for others' files: they would drift and are not ours. A Zed-only association table in settings/zed.json mapping file names to schemas: it would be a second place that names each schema, beside the file's own line. VS Code's association settings: not our editor.

About
: ide-schemas

Research
: rust-ide-toml-schemas-measured

Scope
: rust-ide-one builders; owners of osfact, tad, idealkb formats

Tracked by
: rust-ide-toml-schemas-in-zed


<a id="2026-12-03-font-lilex-now-iosevka-narrow"></a>
### 2026-12-03-font-lilex-now-iosevka-narrow

Date
: 2026-12-03

Brief
: Font: Lilex (Zed's bundled, free) stays the default until the author has seen two; Iosevka, through nix, is the narrower alternative; JetBrains Mono the safe one beside it

Decision
: PROPOSED, for the author's review. The default stays Zed's bundled Lilex: free (OFL), ligatures, 0.6 em cell, nothing to install. The narrower alternative is Iosevka (0.5 em, about 20 percent more columns; the Term variant when ligatures should not span cells), installed through nix with fontconfig finding it from rust-ide-zed's data folder; the settings name both so he can switch by one line. JetBrains Mono is the taller, wider third to try. The author picks after seeing them side by side.

Why
: Rows, tables and long lines in sql, toml and markdown reward columns; Iosevka is the densest free font that is actively kept (34.9.1). The one measured table of x-heights and cells (favtutor) and Zed's own history (it shipped Iosevka before Lilex) agree. Every candidate is OFL in the locked nixpkgs.

Rejected
: Iosevka as the default now: a narrow cell makes the same px look smaller, and the author called it small already. Monaspace: 0.62 cell, five families, a style for readers not density. Martian Mono: 0.70. Maple: its CJK strength is not needed. Commit Mono and Recursive: not maintained. Source Code Pro, Hack, Fira Code, Cascadia: nothing over Lilex for our use. Sarasa: for mixed CJK only.

About
: ide-fonts

Research
: rust-ide-fonts-compared

Scope
: rust-ide-one builders, the author

Tracked by
: rust-ide-font-default


<a id="2026-12-03-each-kind-gets-its-pinned-server"></a>
### 2026-12-03-each-kind-gets-its-pinned-server

Date
: 2026-12-03

Brief
: Every file kind we use gets one pinned free server through the flake and settings/zed.json: nil, Tombi, marksman, yaml and json servers, bash with shellcheck; Make gets lint and format only

Decision
: PROPOSED, for the author's review. Nix: nil with nixfmt (nixd later). TOML: Tombi. Makefile: the Make extension for colours, checkmake and mbake for lint and format (no server exists; the row says so). JSON: vscode-langservers-extracted. YAML: yaml-language-server with the workflow schema, actionlint beside. Markdown: marksman. Shell: bash-language-server with shellcheck and shfmt. SQL and spelling: tried after, not decided. Each is a nixpkgs package from flake.lock, started by lsp.NAME.binary.path, never fetched by Zed at run time. The named three (Nix, Makefile, TOML) first, the rest after; each lands with a test that starts the server on a broken fixture.

Why
: The same rule as rust-analyzer: one version owner (flake.lock), the server the lab's agents and the author both run. All are in the locked nixpkgs (read by nix eval).

Rejected
: Zed's own download of servers (npm at run time): unpinned, not offline, two versions beside one lock. nixd first: needs evaluation and is heavier; nil gives the author's named need now. Writing a Make server: out of our work; a lint and a formatter give most of it. Giving agents these servers through the bridge: not asked, and a second server needs the bridge's per-call routing first.

About
: ide-languages

Research
: rust-ide-languages-measured

Scope
: rust-ide-one builders

Tracked by
: rust-ide-nix-make-toml-support


<a id="2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front"></a>
### 2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front

Date
: 2026-12-03

Brief
: Every agent that works on code gets the IDE: a lazy bridge front first, then the plugin enabled for every session; windows are shown on the author's request through the Zed CLI, never by default

Decision
: PROPOSED, for the author's review. Today the answer to 'will every agent use the IDE' is no: the plugin loads only where a project's settings enable it, in sessions that start in one of three repositories, and our launchers start in /home/mll. The plan: (1) the bridge becomes a front that starts rust-analyzer lazily for the workspace a call names and ends it when idle, so an unused bridge costs almost nothing; (2) the plugin is enabled in the user's settings for every session; the three repositories' own settings stay; (3) a skill in the plugin tells an agent to open a file at its line in the author's existing window (rust-ide-zed -e PATH:LINE) when he asks to see it. Until (1) and (2) are in, the Top says in every code-writing agent's brief: use the LSP or bridge where loaded, say when not, fall back to cargo check. ACP does not change this for the fleet: it reaches only agents run in Zed.

Why
: Measured: three repositories enable the plugin; the user's settings and cache hold ideal-agent only; most messages are made in /home/mll; a bridge costs about 1.6 GB per session, so enabling now would charge sessions that never touch Rust (the earlier decision's own reason). The cost is the fixed workspace and the eager start; fixing those removes the reason against enabling it everywhere.

Rejected
: Enable for every session now: 1.6 GB each. Per-repository only (stay as it is): does not reach sessions started in /home/mll, nor a worktree away from the start folder. Launchers starting inside repositories: a session works across several. Windows for every agent: nine would steal the author's focus. Moving the fleet into Zed through ACP: the fleet is Claude desktop sessions; ACP for them is not offered. Waiting for ACP PR #2154: open since 2026-11, and only for Zed-hosted agents.

About
: ide-agents-use

Research
: rust-ide-agents-use-the-ide

Amends
: 2026-12-03-plugin-enabled-per-rust-repository

Scope
: every session that works on code; the author's user settings; the Top Coordinator's briefs

Tracked by
: rust-ide-bridge-lazy-per-call


<a id="2026-12-03-scale-is-three-owners-one-rule"></a>
### 2026-12-03-scale-is-three-owners-one-rule

Date
: 2026-12-03

Brief
: Scale has three owners: KDE the screen's scale, Zed px to pixels, the composition only its two font sizes, set by one rule from the output's mm and a declared distance, fitted to the author's try

Decision
: PROPOSED, for the author's review. (1) If he wants every program bigger, that is KDE's scale, his desktop setting; the composition does not change it. (2) Zed turns a px and the desktop's scale into pixels; the composition does not fake a scale (no GPUI_X11_SCALE_FACTOR set by us). (3) The composition declares buffer_font_size and ui_font_size. A rule in the rust-ide-zed launcher computes them from the active output's pixels and millimetres (kscreen-doctor -j on KDE; the same on other desktops by their tool) and one declared target, and writes them into the settings it links at each start. The target is fitted once, from the author trying 16, 17, 18 px (UI 17, 18) on the lab monitor.

Why
: Measured: this machine reports scale 1.0 and 92.5 dpi, so the display's data alone changes nothing; what is small to him is distance, which no display reports. The kmscon work reached the same shape: the physical size is the input, a target by device and distance is the policy, and compositors each carry their own.

Rejected
: Setting GPUI_X11_SCALE_FACTOR or Xft.dpi: it would scale only Zed through a path Wayland does not use. A fixed bigger size: right for this monitor, wrong on a 4K one and on the lab's other screens. Asking the author for KDE's scale: it is his to change, not a default we set. Reading the scale in Zed's source and patching it: no upstream need yet.

About
: ide-scale

Research
: rust-ide-scale-measured

Scope
: rust-ide-one builders, the author

Tracked by
: rust-ide-scale-rule


<a id="2026-12-03-agents-through-zeds-rust-analyzer-by-our-topics"></a>
### 2026-12-03-agents-through-zeds-rust-analyzer-by-our-topics

Date
: 2026-12-03

Brief
: Agents inside Zed work through Zed's own rust-analyzer by two topics of ours (Zed side from ojkelly's patch, adapter side new), ranked first after the cutting; not a wait on upstream

Decision
: PROPOSED, for the author's review. The Zed side of ACP's LSP proxy is carried as the first topic on grenudi/zed, rebased from ojkelly's 578-line patch onto the stable tag the cutting builds; a fork of claude-agent-acp carries the second, the tool pair that calls it. Order: the rhizoid cutting (zed-integration-cutting, rank 3 now) is asked to go first, since it needs only add, an integration edge and assemble; then topic 1 and topic 2 together; then integration-follows-releases and bump-follows-assembled-tags so each weekly release is carried by itself; then Zed's agent_servers setting for our adapter, pinned by nix. Sending the topics upstream is a later, separate step on the author's word. The fleet outside Zed keeps the lazy bridge front.

Why
: The author asked why anything waits when the rhizcut exists for it; the earlier decision 2026-12-02-zed-through-our-rhizcut already names this as its first topic. The Zed side exists as a patch; the RFD does not have to be accepted for an extension namespace to work for us. It is the one route where the author sees an agent's edits live and no second rust-analyzer runs.

Rejected
: Waiting for ACP PR #2154 or for Zed to merge: nothing we do depends on it. Doing the topic on the fork by hand outside rhizoid: the flow belongs to rhizoid (the land skill). Waiting for integration-follows-releases first: it saves hours a week, it does not block a first topic. Moving the fleet into Zed to use it: a different decision, not made here.

About
: ide-agents-use

Research
: rust-ide-zed-lsp-topic-plan

Amends
: 2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front

Scope
: the rhizoid lane's queue, rust-ide-one builders, the author

Tracked by
: rust-ide-zed-lsp-topic


<a id="2026-12-03-launcher-is-rust-size-from-the-display"></a>
### 2026-12-03-launcher-is-rust-size-from-the-display

Date
: 2026-12-03

Brief
: rust-ide-zed is a Rust program: font and size options, the size from the display's EDID and KDE's scale by the CSS reference pixel's angle, one declared constant

Decision
: The launcher is a Rust program (src/: display, scale, launch; rust-ide-zed), not shell, because it now has logic: options (--font, --size, --explain, a folder), the display read from the kernel and KDE, a rule, settings composed fresh at each start and the host GPU's libraries linked. Its invocation surface is declared once with argenv (practice 43); the flake builds it (rustPlatform, a fileset source) and wraps it with RUST_IDE_ZED_CONFIG, one JSON the flake writes (Zed's path, the composition's settings, the host GPU, the scale rule from settings/scale.json, the font names). The text size follows from the display by the CSS reference pixel's visual angle: the panel's millimetres (EDID) and pixels give the pixel pitch, the desktop's scale (kscreen-doctor) divides in, the display's class by diagonal gives a default viewing distance, and the one declared constant is how many reference pixels tall comfortable buffer text is (settings/scale.json; 18 to start, fitted by the author's try-out of 16, 17 and 18 px, recorded with his witness). The interface is one pixel more than the buffer. --size N overrides, --explain shows the derivation and the constant that would make N the default. Settings.json is a file written at each start (no symlink to the store), so Zed may rewrite it and the next start restores the composition's. The fonts of the try-out (Lilex, Iosevka, JetBrains Mono) are installed for the user by the install app, a link under ~/.local/share/fonts.

Why
: The author (2026-12-03): 'isnt there a default comfortable size dynamically derived from the panel physical size, pixel density and default comfortable position of sitting in front of a panel?' and 'i need to see what works best for me'. Practice 21: logic is Rust; practice 43: the surface is declared with argenv. Measured: research rust-ide-scale-measured.

Rejected
: A shell wrapper with option parsing and the rule: logic in shell. The author's chosen px as the default: right on one monitor only (his earlier rejection of a hand-picked number). GPUI_X11_SCALE_FACTOR or Xft.dpi: not the Wayland path. Reading the scale from KWin's own heuristic: it is integer steps from dpi, not a viewing-distance rule. A symlink to the store settings: Zed cannot write its own changes there.

About
: editor

Research
: rust-ide-size-rule-built

Amends
: 2026-12-03-scale-is-three-owners-one-rule

Scope
: the author; the lab; the console work may share the rule

Tracked by
: rust-ide-scale-rule


<a id="2026-12-03-pin-move-weekly"></a>
### 2026-12-03-pin-move-weekly

Date
: 2026-12-03

Brief
: A weekly user timer opens a pin-move branch; it lands only when the proofs pass on a staging install, then the real install follows

Decision
: A weekly user systemd timer on the lab moves the pins by itself, and the move lands only when the proofs pass. The composition keeps it: the flake builds the job (rust-ide-pin-move) and the two units (rust-ide-pin-move.service and .timer, Mondays 07:00 with a random delay up to 30 minutes, Persistent so a missed week runs at the next start); the install app links the units into ~/.config/systemd/user, and enabling the timer is one command, systemctl --user enable --now rust-ide-pin-move.timer. The job: a branch from main (the agent environment's branch), nix flake update, nothing more if flake.lock did not change; a staging install into a folder of its own (XDG_DATA_HOME, XDG_BIN_HOME and XDG_CONFIG_HOME pointed away, so neither the real install nor the author's links, fonts and units are touched); cargo test against that install; only if every proof passes, commit and land; then the real install is replaced from the landed main. A failing proof stops the job: the unit fails, its log is in the journal, nothing lands, and the branch's worktree is pruned in three days (limit pin-move-branch). Shell is used as glue only: commands in order, no parsing.

Why
: The author (2026-12-03, '1 yes 2 yes'): yes, a weekly timer on the lab may open a pin-move branch by itself. The design: a pin moves only by nix flake update on a branch that lands when the proofs pass. Pattern: tad-update-pins and idealkb-update-pins are the same shape (a user timer running a job that lands through CI).

Rejected
: Running the proofs against the real install: a bad pin would replace what sessions run before the proofs said so. Enabling the timer from the install app: the standing change is one visible command. A timer that lands without proofs: the design says it lands only when they pass. A weekly job as Rust: it only orders commands; no parsing or branching beyond a changed-lock test.

About
: composition

Scope
: the lab's user; the composition's keeper

Tracked by
: rust-ide-pin-timer


<a id="2026-12-03-agent-trusts-only-its-folder"></a>
### 2026-12-03-agent-trusts-only-its-folder

Date
: 2026-12-03

Brief
: No trust-all: the author keeps Zed's popup; an agent records trust for the one folder it works in (rust-ide-zed --trust FOLDER)

Decision
: The author's rule (2026-12-03, after hearing what trust_all_worktrees allows): no trust-all. His own opening of a folder keeps Zed's popup. An agent trusts only the folder it works in, itself, so no popup waits for it: `rust-ide-zed --trust FOLDER` records that one folder as a row in Zed's own database (trusted_worktrees, the row Zed writes when he clicks Trust), before Zed starts. Never a parent, never all folders; a folder already recorded is not recorded twice; his own rows stay. It cannot reach a Zed instance already running (Zed reads the table when it opens a project), and the first start in a data folder has no database yet, so that one folder asks.

Why
: The author (2026-12-03): 'i think then a popup is better. i just dont want to see the popup when an agent spawns and uses ide, so the agent will trust it by themselves instead of being blocked by the user clicking'. Measured: research rust-ide-zed-trust-measured.

Rejected
: session.trust_all_worktrees in the shipped settings: it trusts every folder, which is what he rejected. Trusting a parent folder (/home or the worktree home): it covers other agents' and his own unrelated folders. A bypass that edits Zed's settings per run: the table is Zed's own record and the same row his click writes.

About
: editor

Research
: rust-ide-zed-trust-measured

Scope
: agents opening Zed or the bridge on a folder they work in; the author

Tracked by
: rust-ide-agent-trust


<a id="2026-12-03-iosevka-18-default"></a>
### 2026-12-03-iosevka-18-default

Date
: 2026-12-03

Brief
: Iosevka for code, terminal and interface and 18 px (comfortable_css_px 20.39) are the default, by his try-out; --font, --ui-font and --size override

Decision
: The author's choice (2026-12-03, witnessed by trying 16, 17 and 18 px of the three fonts: "rust-ide-zed --font iosevka --size 18 ~/Projects/grenudi/ideal-agent seems to work best") is the default: Iosevka in settings/zed.json for the code text, the terminal and the interface, and 18 px for the buffer through the scale rule's one constant - comfortable_css_px 20.39 in settings/scale.json, the number `rust-ide-zed --explain --size 18` printed - so the automatic size is 18 on his monitor and the rule scales it on other screens (not a fixed 18). --font and --size still override for a try; --ui-font sets the interface alone (Iosevka Aile, the proportional sibling, is installed for him to compare; the default interface is the same Iosevka until he says otherwise). The interface is one pixel more than the buffer. Lilex and JetBrains Mono stay installed as alternatives.

Why
: The author, 2026-12-03, after trying the three fonts at 16, 17 and 18 px: 'rust-ide-zed --font iosevka --size 18 ... seems to work best'. His question 'does fonts apply to the whole editor' showed --font set only the code text (research rust-ide-font-scope-measured).

Rejected
: Fixing 18 px as a number: the rule gives 18 on his monitor by its constant and scales on others. Lilex or JetBrains Mono as the default: not his pick. Aile as the interface default now: untried by him; one command shows it.

About
: editor

Research
: rust-ide-font-scope-measured

Amends
: 2026-12-03-font-lilex-now-iosevka-narrow

Scope
: the author; the lab

Tracked by
: rust-ide-font-default


<a id="2026-12-03-zed-customization-ladder"></a>
### 2026-12-03-zed-customization-ladder

Date
: 2026-12-03

Brief
: Zed is customized on the lowest rung that can do it: declared files, then our own extension, then a rhizcut topic naming why those were not enough

Decision
: Customizing Zed is a ladder; each change goes on the lowest rung that can do it. RUNG 1: Zed's own declared files - settings, keymap, tasks, snippets and themes - as files in this composition (settings/zed.json today, composed with the size, font and the rust-analyzer path by rust-ide-zed). RUNG 2: our own Zed extension in rust-ide-one, through Zed's extension API (language servers such as tombi, nil and marksman, grammars, context servers, slash commands, themes, snippets, debug adapters). RUNG 3: a rhizcut topic in grenudi/zed - a change to Zed's source - only where the extension API cannot do it (as with the ACP LSP proxy), each topic declared in settings/zed-topics.json naming what it does, why settings were not enough, why an extension was not enough, and the upstream item it travels with. Where the composition stands today, checked against the ladder: rung 1 only - settings/zed.json (auto_update off, the fonts, the rust-analyzer wrapper path and no rust-analyzer option) written fresh by the launcher at each start; rung 2 empty (no extension of ours yet; the planned language servers will arrive as rung 2, not as topics); rung 3 empty (grenudi/zed is a plain fork of upstream, its branches upstream's; no topic carried, the list is empty); nothing sits on the wrong rung. The proof zed-topics-name-their-reason (tests/zed_topics.rs, src/topics.rs) fails for a topic that does not name both reasons, so a source change cannot be added without saying why the lower rungs were not enough.

Why
: The author (2026-12-03): 'do we properly organize customizations to zed, as our own plugin or what? so that we touch its source with rhizcut topics only where established by zed proper way of customizing isnt enough and dont make a mess, is it already so?'. Checked: today only rung 1 is used; grenudi/zed carries no topic; the proof is new.

Rejected
: Topics for what an extension can do (language servers, grammars): each would have to be carried across every Zed release, rejected upstream or not. Our own plugin for Zed as the only rung: Zed's extension API is rung 2, but rung 1 (declared files) needs no code at all. A topic list without reasons: the mess he asked to avoid.

About
: editor

Scope
: everyone who changes how Zed works for the author; the rhizoid lane (grenudi/zed topics)

Tracked by
: rust-ide-zed-rhizcut


<a id="2026-12-03-the-lazy-front"></a>
### 2026-12-03-the-lazy-front

Date
: 2026-12-03

Brief
: The plugin's MCP server is a lazy front in Rust: it starts a bridge only for a Rust project a call works in, stops it when idle, records each bridge's memory

Decision
: The plugin's MCP server is the lazy front (rust-ide-front, a Rust program in this repository), not the bridge: it answers at once and starts a bridge - mcp-language-server with its rust-analyzer, about 1.6-2 GB on a big workspace - only for the Rust project a tool call works in, so the plugin can be enabled in every session for the cost of a few MB outside Rust. Which project: the outermost Cargo workspace above the call's file path, else the nearest Cargo.toml, worktrees included; a call with only a symbol name goes to the project last worked in, else to the session's own folder if it is a Cargo project, else it is refused in words. One bridge per project (a project is as Cargo finds it: the nearest workspace root above the file, canonical paths), at most 4 at once per session (RUST_IDE_FRONT_MAX_BRIDGES; at the limit the one unused longest is stopped), each stopped after 20 idle minutes, all ended with the session (and with a killed front, through the bridge's own exit on input close); a bridge that answers an error stays loaded; each one's memory is recorded to ~/.local/state/rust-ide-one/bridge-memory.jsonl (at 20 s after start, at an idle stop, at the end) so the limit bridge-memory has data. The tool list is the bridge's own, kept in tests/fixtures/bridge-tools.json and held equal to the bridge's answer by a proof. The bridge stays the engine; the front is its owner's session-side half until ACP's LSP proxy replaces both.

Why
: FEATURES.md (#19): the bridge is started per session with one fixed workspace and 1.6 GB, so it cannot be enabled everywhere; the author's go to enable it in his user settings after the front (2026-12-03, 'Yes, after the front'). Measured: research rust-ide-lazy-front-built. The programmer review found and I fixed: an error answer dropped a loaded bridge, a dead bridge failed the next call, Cargo's workspace rule, non-canonical paths, no cap, a double kill, JSON-RPC details.

Rejected
: Starting the bridge at the session's start for the session's folder (what the plugin did): 1.6 GB in every session, none of it useful outside Rust, and the wrong project when an agent enters another repository's worktree. Making the front a shell script: it has routing and process management. Patching mcp-language-server to start rust-analyzer lazily: a second carried patch on an unmaintained upstream, and the bridge would still be one per session. Copying the tool list into prose: it is the bridge's answer, held by a proof.

About
: agent-bridge

Research
: rust-ide-lazy-front-built

Scope
: every agent session with the plugin; the author's user settings

Tracked by
: rust-ide-bridge-lazy-per-call


<a id="2026-12-03-focus-by-desktop-adapter"></a>
### 2026-12-03-focus-by-desktop-adapter

Date
: 2026-12-03

Brief
: An agent's Zed window never takes the author's focus: a desktop adapter (KDE: a one-shot KWin script per launch) behind a declared interface, not a Zed setting

Decision
: An agent's Zed window must not take the author's keyboard focus (he does not mind that it opens). It is not a rung of the customization ladder: nothing in Zed - not its settings, an extension or a topic - decides it, since Zed never asks for activation and the compositor chooses; it is an ADAPTER to the desktop behind one declared interface (src/desktop.rs, FocusAdapter: hold the focus for the next window of a class). settings/desktop.json maps a desktop (XDG_CURRENT_DESKTOP) to an adapter and names Zed's window class; the launcher chooses the adapter from the desktop it detects, names no desktop in its own logic, and says on standard error when a desktop has none. KDE Plasma's adapter is a one-shot KWin script for one launch (remember the active window, give the focus back when a Zed window takes it, unload itself; a detached timer unloads it after 40 s otherwise), loaded by `rust-ide-zed --background`. A standing KWin window rule was tried and does not work at the default global level (research rust-ide-focus-measured), and the global level is his desktop's. The author's own opening takes focus as usual; an agent opens with `rust-ide-zed --trust --background FOLDER`.

Why
: The author (2026-12-03): agents' windows should not steal his focus, 'all done properly in proper places, not makeshift. and where it interacts with some infrastructure like kde plasma its just an adapter and not hardcoded relation'; 'its alright that the windows spawns'. Measured: research rust-ide-focus-measured.

Rejected
: A standing KWin window rule for Zed (fsplevel extreme): measured not to stop the window from taking the focus at the default level, and it would hit his own opens. Raising KWin's global focus-stealing level: changes every program on his desktop. A Zed setting or xdg-activation: Zed never requests activation on Linux and offers none to withhold. Calling kwin or qdbus inside the launcher's logic: a hardcoded relation to one desktop. Hiding the window (minimized, another desktop): he wants it visible.

About
: editor

Research
: rust-ide-focus-measured

Amends
: 2026-12-03-zed-customization-ladder

Scope
: agents opening Zed; the author's desktop; any future desktop adapter

Tracked by
: rust-ide-agent-trust


<a id="2026-12-03-interface-font-same-iosevka"></a>
### 2026-12-03-interface-font-same-iosevka

Date
: 2026-12-03

Brief
: The interface keeps plain Iosevka, one font across everything; Iosevka Aile was tried and not chosen

Decision
: The interface font stays plain Iosevka - the same font across everything, as the default already is. The author tried Iosevka Aile (the proportional sibling) for the interface beside it (`--ui-font iosevka-aile`) and did not choose it: "i like that one more, with the same font across everything, it less distracts attention". Iosevka Aile stays installed for anyone to try; nothing else changes.

Why
: The author, 2026-12-03, after trying rust-ide-zed --ui-font iosevka-aile: 'i like that one more, with the same font across everything, it less distracts attention'.

Rejected
: Iosevka Aile for the interface: tried by him, not chosen - a second face draws more attention. Removing Aile from the install: it costs little and stays an option.

About
: editor

Amends
: 2026-12-03-iosevka-18-default

Scope
: the author; the lab

Tracked by
: rust-ide-font-default


<a id="2026-12-03-agent-window-behind"></a>
### 2026-12-03-agent-window-behind

Date
: 2026-12-03

Brief
: An agent's Zed window opens behind the window he works in: the focus guard raises his window after giving it the focus

Decision
: The focus guard also keeps the new window behind the one he works in: after giving the focus back it raises that window (workspace.raiseWindow), so the new window stays visible and mapped but below it. Lowering the new window (keep-below toggled, or slotWindowLower while it is active) was tried and did not take. Same adapter, same FocusAdapter interface, the same one-shot script; nothing new is hardcoded in the launcher.

Why
: The author's own look (2026-12-03): the window 'stayed top visible window on top of already opened one'. Measured by the stacking order (research rust-ide-window-behind-and-witness).

Rejected
: keepBelow toggled on the new window and slotWindowLower on it: measured, the window stayed above. Minimizing the new window or putting it on another desktop: he wants it visible, only not in front.

About
: editor

Research
: rust-ide-window-behind-and-witness

Amends
: 2026-12-03-focus-by-desktop-adapter

Scope
: agents opening Zed; the author's desktop

Tracked by
: rust-ide-agent-windows


<a id="2026-12-03-the-language-table"></a>
### 2026-12-03-the-language-table

Date
: 2026-12-03

Brief
: One table of file kinds (settings/languages.json) that Zed's settings, the lazy front and the plugin's .lsp.json all come from; every kind served lazily per project

Decision
: The lazy front serves every file kind of the features table, from one table (settings/languages.json) that Zed and the agents both read. The table lists the kinds (rust, toml, nix, json, yaml, markdown, shell, make) with their files, the project each is worked in (a Cargo workspace for Rust, the repository for the others), and the server that answers or, for Make, the lint that stands in; each server is built from the pin and installed as one wrapper (rust-ide-ls-NAME) that runs it with its own arguments. The flake composes Zed's settings from the table (binary, language-server order, extension) and gives the front its resolved paths; the front has the table compiled in and starts a bridge for the (project, server) pair a tool call's file belongs to, under the same limits (idle stop, at most 4, ended with the session, memory logged with the server's name); Claude Code's LSP tool reads plugin/.lsp.json, rendered from the table and held equal by a proof, through the plugin's launcher. A third carried patch makes the bridge send `initialized` once (nil exits on two). Schemas stay with the format's owner: a TOML file pins its owner's with a #:schema line and Tombi reads it; the composition writes none. Make: checkmake's output as its diagnostics, no server; formatting (mbake) is not wired. Servers needing client settings for their schemas (JSON, YAML) answer syntax errors only through the front until the bridge can send settings.

Why
: The author (2026-12-03): the setup that starts a project's rust-analyzer when an agent touches a file 'can work not only for rust ... especially for toml ... real time corrections from schemas, and for other files like make file'. Measured: research rust-ide-language-table-measured.

Rejected
: A table per client (Zed's settings by hand, the front's own list, a hand-kept .lsp.json): three places that name the same servers and drift. One bridge per project for all kinds: a server per kind is what the bridge speaks. A Make language server: none exists (the research); the lint stands in. Schemas written here for others' files: the owners publish theirs. Skipping nil until the bridge is fixed: the fix is one line.

About
: agent-bridge

Research
: rust-ide-language-table-measured

Amends
: 2026-12-03-each-kind-gets-its-pinned-server

Scope
: every agent session with the plugin; Zed's settings; the format owners (schemas)

Tracked by
: rust-ide-bridge-lazy-per-call


<a id="2026-12-03-bridges-have-one-owner"></a>
### 2026-12-03-bridges-have-one-owner

Date
: 2026-12-03

Brief
: One broker owns every bridge on the machine: shared per project, one machine-wide memory budget, idle-longest ended first, measured for the patrol

Decision
: Every bridge on the machine has one owner: the broker (rust-ide-broker), one per user, started by the first front that needs it and in no session's group. Sessions' fronts no longer start bridges; they route a tool call (by file kind and project, from the language table) and ask the broker, which starts one bridge per (project, server) and shares it with every session that asks for the same. One machine-wide budget (RUST_IDE_BROKER_MEMORY_MIB, 8192 MiB by default - the lab keeper's number to set, with the author's word) is counted by what each bridge holds (proportional set size) and, while a bridge loads (120 s), at least its declared estimate; to start one that does not fit, the idle bridge idle longest is ended first, never one in use, and with nothing idle to end the asker is told in words that the budget is used. A bridge ends after 20 idle minutes (RUST_IDE_BROKER_IDLE_SECONDS); a bridge outlives the session that asked for it until then; the broker ends after 300 s with no bridge and nobody asking. The measure is the patrol's: the memory log (a line per start, stop and the 20 s mark, with the server) and bridges.json (the budget, what is used and each bridge, every 5 s) and `rust-ide-broker --status`. The front keeps no pool, no idle timer and no per-session cap.

Why
: The author, 2026-12-03: 'linux terminated claude because of memmory shortage. that what we are working on right now really shows to be essensial.' Evidence: systemd-oomd killed the whole Claude app cgroup at RAM and swap both over 90 percent (research rust-ide-memory-kill-and-broker). Practice 48: every limit has an owner and an end. Before this, each session's front could start up to 4 bridges of about 2 GB, so the limit was per session and the sum across sessions was nobody's.

Rejected
: A per-session cap (the front's own 4): a limit per session, so N sessions hold N times it. A shared rust-analyzer started by whichever session came first, owned by it: it would end with that session and take the others' answers with it. A systemd user service for the broker: a standing unit to install and keep, for what a socket and an on-demand start do; its lifetime is the work's. Killing idle bridges by a timer outside the owner: a measure acting for an owner nobody named. Counting bridges instead of memory: a rust-analyzer on lab-tools and a nil hold very different amounts.

About
: agent-bridge

Research
: rust-ide-memory-kill-and-broker

Amends
: 2026-12-03-the-lazy-front

Scope
: every agent session with the plugin; the lab's keeper (the budget); the patrol (the measure)

Tracked by
: rust-ide-composition-limits


<a id="2026-12-03-a-runs-window-is-its-own"></a>
### 2026-12-03-a-runs-window-is-its-own

Date
: 2026-12-03

Brief
: A window a run opens is a new one, recorded under its run and closed by it: rust-ide-zed --close-mine, through the desktop adapter

Decision
: A window a run opens is its own and is closed by its own run. rust-ide-zed, when its caller has an owner (the session id the harness puts in CLAUDE_CODE_SESSION_ID), opens the window with Zed's --new (never the folder added to a window already open, never the author's window reused), and the desktop adapter reports the window that appears: owner, the path opened, the window's id. The adapter is the one behind the declared interface (settings/desktop.json: kwin-windows for KDE; the KWin script reports through the user's journal). The launcher keeps the record in ~/.local/state/rust-ide-one/windows.json. rust-ide-zed --close-mine closes the caller's windows through the adapter and no others, and says how many of other runs it left; rust-ide-zed --windows lists the windows runs left open, for the patrol. The author's own opening has no owner and is never recorded or closed. The rust-ide skill tells agents to close their windows when done and at the end of the run.

Why
: The author: windows of agents must be closed by the run that opened them (practice 48: a run that starts a thing ends it or hands it on by name); the Top coordinator relayed it with the design (owner, record, --close-mine through the adapter, tests that close their own windows). Measured 2026-12-03 by hand on the lab: two runs opened two windows behind the author's, --windows listed each with its owner, a stranger's --close-mine closed none and said 2 were left alone, each run closed only its own. Found on the way: without --new, a second launch into a running Zed took over the first window (one window, caption of the second folder), so the first run's window was swallowed.

Rejected
: One Zed instance per owner (its own data folder, ended by killing it): costs a Zed's memory for each run and a trust database that does not exist before an instance's first start, so --trust cannot precede it. Matching windows by pid: every window of one Zed instance has the same pid. Matching by window caption: two runs can open the same folder, and a caption is only a name. Keeping the record only in the journal: it rotates; the launcher merges what it reads into its own file at each call. Closing by Zed's own quit: ends the author's windows too.

About
: editor

Scope
: rust-ide-zed, the desktop adapter, the rust-ide skill, every agent that opens Zed

Tracked by
: rust-ide-windows-owned


<a id="2026-12-03-agents-as-threads-in-one-zed"></a>
### 2026-12-03-agents-as-threads-in-one-zed

Date
: 2026-12-03

Brief
: Builders and code agents run as ACP threads in one warm Zed per project in focus, held by coordinators, owned by the broker, started by a CLI verb of ours; coordinators stay desktop

Decision
: TAKEN: approved by the author on 2026-12-03 and again on 2026-12-08 ("Approve, start it"); its order is being built.

1. WHO BECOMES A THREAD. Builders, programmers and keepers whose resource is a project's code run as ACP threads (claude-agent-acp) in the agent panel of one warm Zed, in the window of their project. The Top, coordinators, lane-coordinators, the orchestrator, research leads, the patrol, stewards and keepers of hardware stay desktop sessions: they start and message sessions, read widely, or touch devices, not code.

2. THE ORDER. (a) rhizoid's zed-integration-cutting (rust-ide-zed-rhizcut); (b) topic 1, the LSP proxy in Zed (rust-ide-zed-lsp-topic), and topic 2, the tool pair in the adapter (rust-ide-adapter-lsp-topic), together; (c) our agent_servers setting pinning that adapter; (d) topic 3 on grenudi/zed: a local start verb (ide-threads-zed-start-verb); (e) the warm holds (ide-threads-warm-holds); (f) the launcher (ide-threads-launch) and ideal-agent's start and report for threads (ide-threads-ideal-agent-start); (g) one rust-ide-one builder as a thread, with the author watching (ide-threads-pilot); then lane by lane. Before all of it, and needing none of it: ide-threads-adapter-loads-our-start, which settles the biggest unknown in an hour on stock Zed.

3. TOPIC 3, THE START VERB. Zed's CLI, through the socket a running Zed already listens on for its own CLI (a same-user local caller, not a link), gains: start an external-agent thread in a project's workspace with a first prompt read from a file and sent, printing the thread's ACP session id; list threads as JSON (session id, project, agent, state generating / waiting / stopped by error, started); and send a message to a thread by session id (a "continue" after a usage limit). The zed://agent?prompt= link stays as Zed made it, never sent unread.

4. THE WARM ZED. One Zed process per user - the author's own - with one workspace window per project in focus; each project's rust-analyzer is the one Zed starts there, shared by every thread in it and by him. "In focus" is a hold, a written wish with an end: a coordinator takes one for a project while its queue holds work there or its lane holds the slot (rust-ide-zed --hold PROJECT --by SESSION --until T, renewed as it goes); the author's own window is a hold nobody else ends. The broker owns every hold (it already owns the bridges and the machine's one memory budget): a project's window ends when no hold is live and no thread in it is generating, after the idle limit (20 minutes, as for bridges), closed through the desktop adapter; Zed's language servers count in the same budget, and a hold that does not fit ends the idle-longest warm project first, never one with a thread working. When Zed holds a project's rust-analyzer, the broker starts no bridge of its own for that project: one per project, whoever holds it. A Zed the broker starts runs in its own user scope, outside the Claude app's group, so one session's excess does not kill it and it is not counted as the app's. Windowed, behind his window, never taking focus, one folder trusted (the decisions on windows hold).

5. STARTING A THREAD. A coordinator runs rust-ide-zed --thread --role R --name N --brief FILE PROJECT: it takes or renews the hold, opens the workspace if needed and starts the thread with the same first prompt a desktop session gets (the Role / Name / Also / Brief header); it records the thread (session id, project, role, name, starter, when) in the launcher's state, which --threads prints for the coordinator, the waker and the patrol. A thread is its starter's: the starter archives it when its report has come and is read back from main.

6. REPORTS AND WAKING. A thread cannot message a session. Its last act is the same as now in substance: its work landed, its hand-over row, and its report as a file in the starter's notes folder; its state becomes waiting. The starter learns of it from --threads at its pauses and from the lanes-waker, which reads --threads on its round. The slot hand-off is between coordinators and is unchanged.

7. USAGE LIMITS AND RECOVERY. A thread stopped by a limit stays in Zed's history; when the limit resets its coordinator sends it "continue" by the start verb's send. If Zed itself ended, its threads are loaded from history where the adapter can load a session (not known yet; question ide-threads-resume).

8. IN IDEAL-AGENT AND THE APP. orchestrate-agents: a builder for a project that has a warm Zed is started as its thread, otherwise as a desktop session as today. The start: under the adapter the plugin's hooks bring the card and the guard if the adapter loads them; if not, the launcher puts the start's output into the first prompt and the guard is the gap to close first. The app needs no change; threads do not appear in its linked-sessions note, so --threads is that view.

THE THINGS IT MAKES, each answering the questions (know-the-thing; detail in the document's table, plain row things): the warm workspace (runs; owner the broker; ends by idle after its last hold), the hold (intent; owner the coordinator that takes it; ends at its until or when its queue has nothing there), the thread (runs; owner its starter; ends archived by it), the thread record (evidence; owner the launcher's state; ends with the thread). Not known yet: the adapter's settings, hooks and resume; a warm project's memory with several threads.

Why
: The author (2026-12-03): he agreed with the ACP route and with the Top's point that threads inside one Zed share its one rust-analyzer per project - lighter than bridges per session, and his "one home for humans and agents"; and: "those session of zed could stay up in the back while the project is in focus, so that it all doesnt have to coldstart between short builder, agent sessions". The memory kill of 14:13 CET (research rust-ide-memory-kill-and-broker) showed that what sessions start must be shared and owned. Zed already runs many threads per project with one language server, follow mode and a review pane (research ide-threads-looked-around); what is missing is a way to start a thread from outside, which Zed's own link refuses on purpose - so it is a topic of ours, as decision 2026-12-02-zed-through-our-rhizcut makes room for.

Rejected
: Keeping every agent a desktop session on the broker's shared bridge (what is built): light enough, but the author does not see the work live and agents do not work through his IDE - not his intent. Our own headless ACP client serving the LSP proxy from the broker: shares the server without Zed but rebuilds an editor-side client and shows him nothing. Zed's remote server headless on localhost: not known whether external-agent threads run without a window, more moving parts for a window he wants anyway. A Zed per agent or per project (own data folder): a Zed and a rust-analyzer each, the memory the crash taught us to share, and no trust database before its first start (already rejected in 2026-12-03-a-runs-window-is-its-own). Starting threads through zed://agent?prompt=: Zed never sends such a prompt unread, on purpose; patching that guard off would open every link on the machine. Coordinators and the Top as threads too: they need to start and message sessions, which a thread cannot. Keeping the broker's bridge beside Zed's server for the same project: two rust-analyzers for one project.

About
: ide-threads

Research
: ide-threads-looked-around

Amends
: 2026-12-03-agents-through-zeds-rust-analyzer-by-our-topics

Scope
: rust-ide-one builders, the broker, rust-ide-zed, the rhizoid lane, ideal-agent's orchestrate-agents and start, coordinators, the lanes-waker and patrol, the author

Tracked by
: ide-threads-pilot


<a id="2026-12-03-threads-design-accepted-with-defaults"></a>
### 2026-12-03-threads-design-accepted-with-defaults

Date
: 2026-12-03

Brief
: The author approved the threads design; its three open questions take the design's proposals as defaults until he says otherwise; step 1, the trial, goes first

Decision
: ACCEPTED: decision 2026-12-03-agents-as-threads-in-one-zed is no longer only proposed; the author approved it. Its open questions take the design's proposals as defaults, each standing until he says otherwise: threads live in his own Zed and their windows never take his focus (question ide-threads-in-his-zed); a warm Zed's idle limit is 20 minutes (ide-threads-idle-limit); the roles that become threads are builders, programmers and code keepers (ide-threads-who-is-a-thread). Work begins with step 1 alone, the trial of one Claude thread in stock Zed (ide-threads-adapter-loads-our-start); no topic is built and no rhizoid cutting changed until its result is reported.

Why
: The author, relayed by the Top 2026-12-03: "Approve, try it" (turn of today); the Top set the three defaults to the design's own proposals, to stand until he says otherwise.

About
: ide-threads

Research
: ide-threads-looked-around

Amends
: 2026-12-03-agents-as-threads-in-one-zed

Scope
: the author, the Top, rust-ide-one builders, the broker

Tracked by
: ide-threads-adapter-loads-our-start


<a id="2026-12-03-the-composition-declares-the-claude-agent"></a>
### 2026-12-03-the-composition-declares-the-claude-agent

Date
: 2026-12-03

Brief
: The composition declares Zed's Claude Agent (agent_servers.claude-acp, type registry) in settings/zed.json, so a launch that writes Zed's settings never drops it

Decision
: settings/zed.json carries agent_servers: {claude-acp: {type: registry}}; the flake puts it in zed-settings.json and rust-ide-zed writes it with the rest. An agent or option the author wants kept across launches is declared there the same way.

Why
: The author's thread broke on 2026-12-03 when a launch rewrote settings.json without the entry Zed had written (research ide-threads-claude-agent-dropped); the Top asked that the composition declare it as data so no launch breaks it.

Rejected
: Letting the launcher merge Zed's own file with the composition's: two owners of one setting, and the composition no longer says what Zed runs with. Leaving it to the author to re-add after each launch: it breaks his threads silently. A custom agent_servers entry pointing at a pinned adapter path: the registry entry is what Zed itself writes and keeps current; a pin of our own adapter is topic 2's later step.

About
: ide-threads

Research
: ide-threads-claude-agent-dropped

Scope
: settings/zed.json, rust-ide-zed, the author's Zed

Tracked by
: ide-threads-adapter-loads-our-start


<a id="2026-12-03-threads-are-peers-and-run-unasked"></a>
### 2026-12-03-threads-are-peers-and-run-unasked

Date
: 2026-12-03

Brief
: A thread is a peer session: it reports by SendMessage and can be messaged; started by a coordinator it runs in bypassPermissions, guarded by ideal-agent's hook

Decision
: Amending the design in two points, from what step 1 observed. (1) Reports and waking: a thread is a peer session; its report is a SendMessage to its starter, as for desktop sessions, and a coordinator can message a thread (a "continue" after a usage limit, a correction). The report file in the starter's notes folder and the waker's round over --threads stay only as the fallback for a message held or lost. (2) A thread a coordinator starts runs in bypassPermissions, the mode desktop sessions run in here: in a mode that asks, the thread waits on its client for each tool, and messages between sessions of different modes are held. The guard, which a thread loads, stays the line that holds.

Why
: Observed 2026-12-03 (research ide-threads-signed-in-checks): messages crossed both ways once modes matched; held and expired while they differed; a thread in a mode that asks stalls on each tool; the guard refused inside a thread.

Rejected
: Report files and a waker round as the main path: slower and a second channel when the first works. A thread in the default mode with a client that answers permissions: our launcher would have to answer them, a second guard beside the one that holds.

About
: ide-threads

Research
: ide-threads-signed-in-checks

Amends
: 2026-12-03-agents-as-threads-in-one-zed

Scope
: rust-ide-zed --thread, coordinators, ideal-agent's orchestrate-agents, the lanes-waker

Tracked by
: ide-threads-launch


<a id="2026-12-03-one-owner-per-zed-setting"></a>
### 2026-12-03-one-owner-per-zed-setting

Date
: 2026-12-03

Brief
: The composition is Zed's global settings layer: it writes global_settings.json and never the author's settings.json; his keys override per key

Decision
: rust-ide-zed writes the composition's settings (settings/zed.json, the language table, the size rule, the font asked for) to Zed's global layer, config/global_settings.json, with a header comment saying whose it is, at every start. The author's settings.json is wholly his: Zed merges his keys over ours per key, as VS Code's user settings over defaults. The launcher never writes it, except one move while the layer is new: the old whole-file write had copied every declared key into it, so copies equal to ours, nix store paths where ours is one too, and computed sizes are taken out (each said with the value it had; comments and his other keys untouched; skipped, and said, when settings.json is a link). The move runs before the layer file is written, so a failed start meets it again. rust-ide-zed --settings shows which of his keys override a composition setting and which are only his; --promote KEY --into FILE writes his value of a key into a declaration file (a key already declared is refused). A settings.json that is not JSON stops the start and is left as it is. A consequence: Zed's zoom writes buffer_font_size into his file, and from then on it wins over the display's size rule until he removes it. Rung 1 of the customization ladder; no rung 2 or 3. It amends where the launcher's start wrote 'settings composed fresh at each start' (2026-12-03-launcher-is-rust-size-from-the-display).

Why
: The author chose B, one owner per setting on the proper rungs (his turn, 2026-12-03), and then asked for VS Code's shape: defaults written by us, his settings over them per present key. Zed has exactly that layer (research zed-settings-layers), so no merge into his file and no owner comments in it are needed. The whole-file write had dropped the claude-acp entry (research ide-threads-claude-agent-dropped).

Rejected
: Merging declared keys into his file in place with owner comments (built first, dropped): two owners of one file, his comments mixed with ours, keys restored over his choices. A whole file the composition owns (A): his changes lost silently. A rhizcut topic adding a layer: Zed already has one. Per-key stale removal of keys the composition stops declaring: not needed, the global file is rewritten whole.

About
: editor

Research
: zed-settings-layers

Amends
: 2026-12-03-launcher-is-rust-size-from-the-display

Scope
: rust-ide-zed, settings/zed.json, the author's Zed

Tracked by
: rust-ide-settings-one-owner


<a id="2026-12-03-c-devicetree-kconfig-served"></a>
### 2026-12-03-c-devicetree-kconfig-served

Date
: 2026-12-03

Brief
: C, devicetree and Kconfig are kinds of the language table, served lazily by clangd, dts-lsp and kconfig-lsp; the compilation database comes from kbuild's records through rust-ide-compdb

Decision
: settings/languages.json gains kinds c (.c .h, clangd, Zed built in), dts (.dts .dtsi .dtso, dts-lsp, Zed extension devicetree) and kconfig (names Kconfig and Kconfig.*, kconfig-lsp, Zed extension kconfig, agents only: Zed has no way to attach it). Each server is a wrapper the front starts only when a file of its kind is touched, one per project under the broker. A call that names a symbol and no file follows the last bridge of any kind. rust-ide-compdb --objtree O --write FILE writes the database from the .cmd records of the build in O (the kernel build tooling runs it after a build and puts the file in the source worktree's root). clangd declares 1000 MiB (measured 586 MiB peak on a 275-compile subset).

Why
: The author (2026-12-03): agents' work often deals with C, and relying on grep and sed in kernel files would be silly. The kernel's own records of the build are the exact config built.

Rejected
: bear around the kernel build: rebuilds everything under it. gen_compile_commands.py: Python (practice 21). dts-lsp from kylebonnici: not packaged, npm unpublished: follow-up. A Kconfig-in-Zed server: no extension registers one (rung 2/3 work, not needed).

About
: editor

Research
: c-kernel-dts-kconfig-servers

Scope
: rust-ide-one, the kernel build tooling (it runs rust-ide-compdb)

Tracked by
: rust-ide-c-kernel


<a id="2026-12-03-kernel-tools-by-when-they-help"></a>
### 2026-12-03-kernel-tools-by-when-they-help

Date
: 2026-12-03

Brief
: Kernel tools sit by when their answer helps: clangd and checkpatch-on-the-diff inline; sparse, dtbs_check, Coccinelle on request; the lane's gate before landing; b4 sends only on the author's word

Decision
: A tool goes where its answer is useful in time, not where it is convenient to run. Three places and a fourth outside, one table.
THE UNIT is a check: a program the composition pins, with a scope (a file, the working tree's diff, a commit range, the tree), the output shape it prints (compiler-style lines `file:line[:col]: level: text`, the shape of checkpatch --terse --showfile, sparse, smatch, gcc and clang) and the kinds it applies to. Checks are declared in settings/languages.json beside the servers, where `lints` already is: a kind may have a server and checks (today's test 'a server or a lint, not both' changes), and a library in rust-ide-one runs a check and reads its lines. The front (agents) and the Zed adapter (the author) both call that one library, so both get the same findings; the lane's gate calls the same binary (`rust-ide-check`), as lab-tools already runs `rust-ide-compdb`. The lane declares which checks gate which topic; it does not redeclare how a check is run.
1 INLINE, while editing (seconds, per file): clangd (have: references, rename, compile warnings with the build's own flags, from the database rust-ide-compdb makes from kbuild's records); checkpatch run on the working tree's diff of the file (`git diff HEAD -- FILE | checkpatch.pl --terse --showfile --show-types -`: measured to report only the lines this change added, numbered in the new file: what the maintainers will see of this change); the devicetree and Kconfig servers (have; the binding checks of kylebonnici's dts-lsp are the devicetree's inline check once packaged). Agents get these through the front's `diagnostics`, which for a kind returns its server's findings and its inline checks' together, each line named by its tool. The author gets them in Zed from a small language server of ours (rung 2: the same library behind LSP): a later step, after its two unknowns are settled - how the composition ships an extension of its own, and that the adapter earns its keep beside tasks.
2 ON REQUEST, one named check (seconds to minutes; a file, a directory or a dtb): sparse on a file (the compile's own flags from the compdb entry plus the arch's CHECKFLAGS), `dtbs_check` for the dtb of the dts being edited, Coccinelle's spatch with a chosen semantic patch on a file or directory in patch mode (its answer is a diff, which the author sees in Zed's git panel and an agent in the tool's reply), checkpatch on a range. Agents: the front's `check NAME [PATH]` tool. The author: Zed tasks (rung 1; Zed has no problem matcher, so a task's output is read in the terminal pane, not as marks), declared in the opened kernel worktree's .zed/tasks.json (git-excluded) by the launcher - the global tasks.json is his, and an extension may ship tasks only for a language it defines, which for C is not ours.
3 THE GATE, before landing or sending a series (it refuses): in the lane, never in the IDE: checkpatch --strict on the commit range, the W=1 build of the touched directories, `dtbs_check W=1` for touched dtbs (the SoC tree's rule: no new warnings) and `dt_binding_check` for touched bindings, and the trailer rules of the kernel's coding-assistants document (the agent adds no Signed-off-by; `Assisted-by:` names the tools the run record says ran). Owner: lab-tools' `lpoco bringup` (the sandbox, the pins, the containers) running rust-ide-check; the walleye lane's land-check names which topics it applies to (the ones with an upstream item). get_maintainer.pl names the recipients and prints them: a gate output, not an IDE feature.
4 OUTSIDE, on the author's word only: `b4 send` and every mail-sending variant (the ideal-agent guard already refuses them; the author reads the dry-run's recipient lines first). b4 is otherwise welcome and read-only for agents: `b4 am`, `mbox` and `shazam` fetch others' series from lore for FROMLIST topics; `b4 prep --check` is set (`b4.prep-perpatch-check-cmd`) to the lane's own checkpatch command so that b4's check and ours cannot differ.
PER TOOL: clangd keep; checkpatch inline on the diff, and strict in the gate; get_maintainer in the gate; sparse a named check and a gate step for touched directories once measured on LLVM=1 builds; smatch later (heavy, a cross-function database; not now); W=1 in the gate (clangd shows its warnings inline only when the build was W=1); dtbs_check and dt_binding_check a named check and in the gate; kernel-doc only through the W=1 build; Coccinelle a named check, our own semantic patches kept in the lane's repository in patch mode; cscope, ctags, gtags and Elixir not in the IDE (see rejected; a ctags fallback is a measured question); b4 outside as above; Sashiko (Google's LLM patch reviewer, which runs locally) a possible extra gate step - the author's call and a cost, recorded as a question.

Why
: The author asked (2026-12-03) for the best setups in the world for a vast Linux codebase and for how they integrate properly into the IDE, so that agents and he stop using grep and sed. The world's answer is not one place: clangd inline for navigation, a patch checker at the patch (checkpatch, per patch, which b4 itself runs), maintainers' rules at the series (W=1, sparse, dtbs_check), mail by hand. Placing each tool by when its answer helps matches that, and it keeps the IDE's inline marks to what is fast and truthful (a diagnostic that takes minutes or judges legacy lines teaches people to ignore the marks). One declared table is the shape the languages already have (one table, one owner), so the author and the agents get the same thing and the lane does not carry a second list. checkpatch on the diff is the one inline signal that exists nowhere else as a language server and costs a Perl script that is already in the tree. The kernel's own rules for agents (coding-assistants.rst) make the gate's trailer and 'never send' checks a requirement, not a taste.

Rejected
: Everything inline in Zed through efm-langserver (Go, nixpkgs 0.0.56): it needs the same rung-2 extension to be registered, keeps a second configuration (errorformat strings per language) beside the table, runs per file only (the gate and tree-scope checks do not fit), and gives agents nothing, who do not speak LSP through Zed; the check library is a few hundred lines of Rust and serves both. Kept as the fallback if our adapter proves heavy. A generic Zed task for everything and no server: tasks have no problem matcher, so findings are text in a terminal, not marks. checkpatch -f on the whole file as the inline check: it judges legacy lines the change never touched, so every old file is red. Running sparse, smatch or Coccinelle on save: minutes on a tree, wrong place in time. Self-hosting Elixir (Python, an index per tag, a server): `git show TAG:PATH`, git grep and clangd already answer for every tag in the clone; the public Elixir is for a look at a tag we do not hold. cscope/gtags beside clangd: a second, approximate index of the same built files; only the files outside the built config are a gap, and that is measured before adding ctags (question kernel-unbuilt-files). bear around the kernel build: rejected already (decision 2026-12-03-c-devicetree-kconfig-served). smatch now: its cross-function database is a build of its own; sparse first. Putting the gate into the IDE: a refusing step in an editor is skipped; the lane's land-check is where a refusal holds.

About
: ide-kernel-tools

Research
: kernel-tools-how-they-are-used

Scope
: rust-ide-one (table, front, launcher, plugin skill), lab-tools (kernel build tooling and gate), the walleye lane, ideal-agent (one skill), agents and the author


<a id="2026-12-03-kernel-python-tools-are-not-ours"></a>
### 2026-12-03-kernel-python-tools-are-not-ours

Date
: 2026-12-03

Brief
: No Python of ours around the kernel's tools: gen_compile_commands.py is replaced by Rust, the kernel's own W=1, dtbs_check and spatch Python stay inside their pinned packages and are named as a limit

Decision
: We write no Python for the kernel's tools, and nothing of ours calls a kernel script that is Python. Three classes. (1) Python of ours: none (practice 21). (2) The kernel's Python scripts that someone would call around the build: gen_compile_commands.py is replaced by rust-ide-compdb (done); checkkconfigsymbols.py and spdxcheck.py are not used (checkpatch checks the SPDX line; kconfig-lsp checks symbol references); a need for another is met by a Rust reader of the same records, as the compdb was. (3) Python inside a pinned package or the kernel's own build, which runs because we ran the package's own command: kbuild's W=1 build runs kernel-doc (Python) itself, `dtbs_check` runs dt-schema (Python, pinned: nixpkgs 2026.04, or the lane's container by digest), and spatch (OCaml, built with pyml) runs the `script:python` of the in-tree semantic patches (73 of 76) in report mode. These stay, are named as a limit (Python inside the kernel's own build and the pinned packages), and are entered only through the package's command (`make W=1`, `make dtbs_check`, `spatch`), never imported, wrapped or parsed by us. Our own semantic patches are written in patch mode, pure SmPL, with no `script:python` and no report text of Python's. b4 is Python and is the distro package the ideal-agent guard lets through; it is run, never written to or imported. checkpatch.pl and get_maintainer.pl are Perl: not Python, not a package of ours - read from the kernel tree being worked on, so that they carry that tree's own rules.

Why
: The author's rule (practice 21) is that our work does not depend on Python; the kernel's tools are partly Python (read from v7.3, research kernel-tools-how-they-are-used), and the kernel's own W=1 build and dtbs_check cannot be had without it. The line that holds is between code we author or call around the build, and a package's own command that the kernel's build runs for itself: the first we replace (as gen_compile_commands.py was), the second we pin and name as a limit with its owner (the kernel, upstream).

Rejected
: Forbidding every tool with Python inside: no W=1 build, no dtbs_check, the maintainers' own checks lost - the gate would be weaker than what maintainers run. Porting kernel-doc, dt-schema or the .cocci library to Rust: a fork of upstream's rules that would drift; the rules are theirs. Vendoring Python helpers of our own around them: the very thing practice 21 says no to.

About
: ide-kernel-tools

Research
: kernel-tools-how-they-are-used

Scope
: rust-ide-one, lab-tools, the walleye lane


<a id="2026-12-03-kernel-is-a-pack-of-the-one-composition"></a>
### 2026-12-03-kernel-is-a-pack-of-the-one-composition

Date
: 2026-12-03

Brief
: The kernel toolset is a pack of the one composition (packs/kernel/): kinds, servers, checks, tasks, b4 lines declared once, one keyhole; skills shrink to pointers; the console is the one list

Decision
: The kernel toolset is a PACK of the one composition, not a second plugin and not a page of instructions. A pack is a folder `packs/NAME/` of rust-ide-one that declares, once, everything one domain adds to the IDE, and that the composition switches on as one thing (the flake's `packs` list; the lab's composition has `kernel`). What the kernel pack holds, each fact in one place: (1) its KINDS and SERVERS (c with clangd, dts with dts-lsp, kconfig with kconfig-lsp: moved out of settings/languages.json) and its CHECKS (checkpatch on the diff, checkpatch on a range, sparse, dtbs_check, dt_binding_check, Coccinelle's spatch, the W=1 gate step) - the table is read from settings/languages.json plus every enabled pack, and a test holds that no two declare the same kind; (2) the PACKAGES the flake pins for it (clang-tools, dts-lsp, kconfig-lsp, coccinelle, sparse, dtc, dt-schema, b4) and the binaries it ships (rust-ide-compdb, rust-ide-check); (3) the ZED parts: the grammar extensions, the git-excluded .zed/tasks.json the launcher writes into an opened tree that has Kbuild and Kconfig at its root, and, later, its server registration inside the composition's one extension; (4) b4's settings, as lines `rust-ide-check b4-config` prints for a worktree's git config (the lane adds only its own recipients); (5) the text of the skill, which is produced from the declarations, not written beside them.
ONE KEYHOLE: the agents' front, the Claude plugin and the broker stay one each. Agents reach the pack through the front's definition, references, rename, diagnostics and `check` tools; the author reaches it through Zed (language servers, tasks, later marks) and through the same command, `rust-ide-check`. The 'developer console for work' is not a new program: it is the pack's one declared list of what can be asked of a kernel tree - `rust-ide-check list` - shown three ways from the same rows: on the command line, as the front's `check` tool's menu, and as Zed's task list. Asking it says for each check its scope, what it needs (a built tree, a dtb, a .cocci file), whether it is installed and measured, and who runs it in the gate.
WHERE THE LINE IS: the pack holds what is true of any Linux tree (so it could serve the author's other kernel work). What is true of the walleye lane stays in the lane: which topics go through the gate, the Pixel 2's board files, its recipients. The lane's land-check calls the pack's `rust-ide-check gate`; it does not redeclare a check. lab-tools runs the pack's binaries in its sandbox, as it already runs rust-ide-compdb.
THE LADDER: kinds, checks, tasks and b4 lines are rung 1 (declared files); the server registration is rung 2 (one extension for the whole composition, in which each pack adds its servers; the extension-shipping spike is unchanged); no rung 3. A pack adds no topic to grenudi/zed.
SKILLS BECOME POINTERS: a skill holds the way and where to ask, never a flag or a version (practice 46); the specifics are asked of `rust-ide-check list --format json`, the model. The plugin's rust-ide skill shrinks to: use the front's tools for every file kind the table lists, never grep and sed, ask `check list` for what a tree offers; its list of kinds is rendered from the table and held equal by a proof, as .lsp.json is. The ideal-agent skill for sending a kernel patch shrinks to the order of the steps (reproduce, fix, build, gate, trailers from the run record, hand to the author; never send) and points at `rust-ide-check gate` and `trailers`. The lanes' instructions drop their copied command lines for one pointer line each; their tests ask the list, not the files. This amends 2026-12-03-kernel-tools-by-when-they-help only in where the checks are declared (packs/kernel/ beside settings/languages.json) and in adding the verbs `list`, `trailers` and `b4-config`.

Why
: The author (2026-12-03): converge the kernel toolset on one custom unit, 'one like developer console for work', so that it is not scattered in instructions but backed by an integrated environment, for agents and humans through the same keyhole. The commons already has the shape: one table owns kinds and servers and the plugin's .lsp.json and Zed's settings are rendered from it; one plugin is the agents' keyhole; one broker holds the memory budget (the 2026-12-03 out-of-memory incident came from many servers). A pack is the same bundle VS Code calls a profile or extension pack and Emacs a layer or module: declared once, named parts, switched on as one thing. A separate plugin would give agents two fronts and two brokers for one tree, a second table (or a contract between two) for the same kinds, and a second thing to pin and release; the pack gives the author's 'one unit' by declaration, not by another program.

Rejected
: A separate Claude plugin (`linux-kernel-ide-one`) with its own front: two keyholes and two budgets for one tree, a duplicated language table or a contract between repositories, and agents would load two plugins for C. A separate Zed extension per pack: extensions are installed by id and we cannot yet ship even one (question kernel-extension-shipping). Leaving it in instructions and skills: the specifics (flags, versions, order) drift from the tools, which the author named as the thing to stop. A new program as the 'console' (a TUI or app): the list rendered three ways from the same rows is the console; a program would be a fourth place to keep it. Putting the lane's policy into the pack: the pack would then serve one phone; the lane's land-check names which topics are gated.

About
: ide-kernel-tools

Research
: kernel-pack-prior-art

Amends
: 2026-12-03-kernel-tools-by-when-they-help

Scope
: rust-ide-one (table, flake, launcher, plugin skill), lab-tools, the walleye lane, ideal-agent skills, agents and the author


<a id="2026-12-03-kernel-trailers-assisted-by"></a>
### 2026-12-03-kernel-trailers-assisted-by

Date
: 2026-12-03

Brief
: Upstream-bound kernel commits carry Assisted-by naming the tools the gate's run record shows, no agent Signed-off-by, no Co-Authored-By; the author said yes

Decision
: On kernel commits that go upstream (the topics that have an upstream item; `tad q upstreaming` names them) we follow the kernel's own coding-assistants rule: an agent adds no Signed-off-by (the author's is added when he sends); the commit carries `Assisted-by: Claude [tool ...]` naming the analysis tools that were run on it (coccinelle, sparse, smatch, clang-tidy - not git, gcc, make or an editor), and not our Co-Authored-By trailer. The tool list is taken from the run record of the pack's gate, not written from memory: `rust-ide-check trailers RANGE` prints the Assisted-by line the record supports and the gate refuses a commit that carries an agent Signed-off-by, lacks the line, or names a tool the record does not show. Commits that stay in our own repositories keep their usual attribution; the rule is for what is sent to the kernel.

Why
: The author, 2026-12-03: 'yes, obviously'. Documentation/process/coding-assistants.rst at v7.3 asks exactly this, and checkpatch flagged our Co-Authored-By trailer in the lane's own run (log 2026-11-27-walleye-builder-s2-type-topic). A line taken from the run record cannot claim a tool that did not run.

Rejected
: Keeping Co-Authored-By on upstream-bound commits: not the kernel's form and flagged by its checker. Listing every tool an agent might have used: the kernel asks for the analysis tools that were used. Writing the line by hand in the commit message: the one thing that drifts from what ran.

About
: ide-kernel-tools

Research
: kernel-tools-how-they-are-used

Scope
: the walleye lane (upstream-bound topics), the gate, every agent that commits kernel work

Tracked by
: kernel-gate-in-walleye-land-check


<a id="2026-12-03-kernel-pack-is-named-kernel"></a>
### 2026-12-03-kernel-pack-is-named-kernel

Date
: 2026-12-03

Brief
: The kernel pack is called kernel (packs/kernel) inside rust-ide-one; no separate product name and no rename of the composition (the author)

Decision
: There is no separate product name and no rename. The kernel toolset is the pack `kernel` (folder packs/kernel/, `rust-ide-check list --pack kernel`) inside rust-ide-one, and rust-ide-one stays the name of the one developer environment for agents and the author. 'pack' stays the word for a declared, switchable bundle of one domain's tools. This settles the questions kernel-pack-name and composition-name-later; the item kernel-pack-name-applied is met by using `kernel` from the first commit.

Why
: The author, 2026-12-03: 'on the name rust-ide-one sounds about right, thats what one is there for, it speaks for itself on multiple levels'. Nothing to rename, so the binaries, plugin id and tool names stay stable.

Rejected
: linux-kernel-ide-one and kernel-one (a separate product name for a pack: it is not a whole composition); kdev (a made-up word); renaming the composition to dev-one, bench-one, ide-one (one letter from his idea-one) or code-one: the author keeps rust-ide-one. Words for the bundle already rejected: layer, profile, module, plugin, extension, console, bundle, kit, perspective.

About
: ide-kernel-tools

Research
: kernel-pack-prior-art

Amends
: 2026-12-03-kernel-is-a-pack-of-the-one-composition

Scope
: rust-ide-one and every repository that names the pack

Tracked by
: kernel-pack-name-applied


<a id="2026-12-07-rust-ide-one-is-an-arch-package"></a>
### 2026-12-07-rust-ide-one-is-an-arch-package

Date
: 2026-12-07

Brief
: On Arch, rust-ide-one is a pacman package in [grenudi]: Arch's own zed, rust-analyzer and servers as depends, our packages for the 5 Arch lacks; the flake retires when its proofs pass

Decision
: On Arch, rust-ide-one is delivered as a pacman package, rust-ide-one, built by the conveyor from a PKGBUILD in this repository, and installed with pacman from the shared signed repository [grenudi] (conveyor decision 2026-12-07-one-arch-repository-grenudi).
- Needs: every program the composition starts is a depends= of the package, taken from Arch's own packages where Arch has it (zed, rust-analyzer, tombi, vscode-json-languageserver, yaml-language-server, marksman, bash-language-server, shellcheck, clang, the four fonts); the five Arch lacks are packages of ours in the same repository (the patched mcp-language-server, nil, dts-lsp, kconfig-lsp, checkmake). The one language table (settings/languages.json) names each server's Arch package in a field `arch`, so the table stays the one owner and the PKGBUILD's depends are checked against it (proof arch-package-declares-its-needs).
- Build: our Rust programs (rust-ide-zed, rust-ide-front, rust-ide-broker) built by cargo in the PKGBUILD; the settings (Zed's, rust-analyzer.toml, the front's config) composed at build into /usr/share/rust-ide-one, naming /usr/bin paths. settings/host-gpu.json and the LD_LIBRARY_PATH workaround go: Arch's zed uses the system's Vulkan loader.
- Setup and teardown: an editor runs no service, so nothing system-wide is enabled; whatever is placed is under /usr and goes with pacman -R. What the launcher writes per user (Zed's data folder) stays the user's and is named in the README. The weekly pin move gives way to a weekly CI proof against current Arch in a clean container; a failure is reported and the package's pkgrel does not move.
- Versions: Arch's rolling versions, proved weekly; flake.lock stops being the owner of versions on Arch. The flake is retired once the package's proofs pass, unless a non-Arch host is named by then.
- Zed's rhizcut, when it is built, is its own package (zed-rhizcut, provides and conflicts zed) in the same repository: a PKGBUILD carries the topics as patches.

Why
: The author (turn 2026-12-07-062454): packaged right for Arch, the way Lighthouse found, needs described and propagated, set up and taken down with .d files; why nix at all. Research arch-package-how-it-stands: the nix install meets none of the osctrl-arch marks (needs, setup, teardown, clean test), runs a second store beside pacman with zed and rust-analyzer installed twice, and costs a GPU workaround; Arch is at or ahead of every pin, so the pin buys exactness, not freshness; a PKGBUILD carries patches, so "no place for our topics" (2026-12-02-zed-through-our-rhizcut) does not hold for a package of ours. one-research #15: one owner per fact, and the distro package is that owner.

Rejected
: Keep the nix install only: a second owner of programs beside pacman, no teardown, no declared needs - what the author asks to leave. Both, side by side on the same machine: two owners of zed and rust-analyzer, which one-research ruled out. An Arch package that carries the nix closure (/nix inside a .pkg): pacman would own files whose needs it cannot see, and nix stays a runtime need. Holding Arch's versions back (IgnorePkg, or our own builds of zed and rust-analyzer at pinned versions): it fights a rolling distro and duplicates Arch's maintainers' work for exactness the proofs already guard. cargo-aur, cargo-dist or cargo-deb as the packager: cargo-aur writes a binary-release PKGBUILD with needs by hand, cargo-dist installs needs on CI only, cargo-deb makes .deb; none declares needs better than a PKGBUILD (one-research #15). Publishing to the AUR instead of a binary repository: every user builds Zed's dependencies' worth from source, and the AUR does not sign.

About
: arch-package

Research
: arch-package-how-it-stands

Amends
: 2026-12-03-every-answer-from-its-owner

Scope
: rust-ide-one (the composition, its install, settings/languages.json), rust-ide-one-builder, the conveyor

Tracked by
: rust-ide-arch-package


<a id="2026-12-07-the-package-lives-in-the-project"></a>
### 2026-12-07-the-package-lives-in-the-project

Date
: 2026-12-07

Brief
: rust-ide-one's PKGBUILD lives in this repository (packaging/arch/, packaging/conveyor.toml), as osctrl-arch's does; a separate repository only for a program that is not ours

Decision
: The package of a project of ours is declared in that project: packaging/arch/PKGBUILD and .SRCINFO, packaging/conveyor.toml, packaging/test/ - changed in the same change as the code it packages, released by the project's own tags. The five pieces Arch lacks get their PKGBUILDs under packaging/arch/NAME/ here, the project that needs them, until a second project needs one; then it moves to a repository of its own named NAME-arch, as osctrl-arch is. The shared repository [grenudi] holds no PKGBUILD: it takes built packages, signs and serves them.

Why
: The author (turn 2026-12-07-062454) asked whether another repository should distribute it. osctrl-arch is separate because osctrl is jmpsec's program and the packaging is ours; rust-ide-one is ours, so its package changes with its code, and one owner per fact puts its declaration beside what it declares.

Rejected
: A separate rust-ide-one-arch repository: a second place that must follow every change of settings and programs, and a release in two repositories for one change. PKGBUILDs collected in the shared repository (as archlinux/packaging or chaotic-aur do): it makes the repository the owner of every project's declaration, against the author's own shape (prepared in the project, taken by the repository).

About
: arch-package

Research
: arch-package-how-it-stands

Scope
: rust-ide-one, the conveyor's shared Arch repository

Tracked by
: rust-ide-arch-package


<a id="2026-12-07-each-piece-its-own-release-tag"></a>
### 2026-12-07-each-piece-its-own-release-tag

Date
: 2026-12-07

Brief
: Each of the five pieces is released from rust-ide-one as its own tag NAME-vPKGVER-PKGREL, never the latest release; [grenudi] takes each at its tag

Decision
: The five pieces Arch lacks (nil, dts-lsp, kconfig-lsp, checkmake, mcp-language-server) each have packaging/arch/NAME/PKGBUILD here, every file it needs beside it (the bridge's three patches, fetched at the tag). CI (.github/workflows/arch-pieces.yml) builds each in a clean Arch container and installs it in another: a server must answer LSP initialize (packaging/test/lsp-answers.sh), a tool must start. On main, a piece whose pkgver-pkgrel has no release gets one, tag NAME-vPKGVER-PKGREL, PKGBUILD attached, --latest=false; every release without its arch-packages.sha256 is handed to the conveyor's arch-release.yml@v1 by a run of its own (arch-piece-release.yml, workflow_dispatch), so a failed attach is retried by the next run. grenudi/arch-repository takes each piece at its own tag (release = the tag); 'latest' stays rust-ide-one's own release; a piece's new version is a PR there moving its tag. checkmake and mcp-language-server build on the AUR's PKGBUILDs (credited); nil, dts-lsp and kconfig-lsp follow nixpkgs' builds at the versions the flake pins. Our mcp-language-server patch moves from patches/ to packaging/arch/mcp-language-server/ (the flake reads it there until it retires).

Why
: The conveyor's arch-release.yml builds one PKGBUILD per release (the release's asset named PKGBUILD) and names its artifact without the tag, so one call per run; arch-repository's take reads 'latest' as the project's newest release, so one project releasing six packages needs one release per package and tags the take can name. Decision 2026-12-07-the-package-lives-in-the-project keeps the pieces' PKGBUILDs here until a second project needs one. The author: 'Build it now' (turn 2026-12-07-072700).

Rejected
: One split PKGBUILD making all six: split packages share pkgver and pkgrel, so nil would carry rust-ide-one's version. A repository NAME-arch per piece now: the decision keeps them here until a second project needs one. Every piece at 'latest': GitHub's latest is one release, so all but one take would fail. A matrix of arch-release.yml calls in one run: its fixed artifact name collides (409). The PR patches fetched from github.com/.../commit/SHA.patch: generated on each request, so its checksum can drift. --version as the servers' smoke: kconfig-lsp ignores it and exits 0 on a closed input. Gaps raised to the Top for the conveyor, not bent around: a take by tag prefix (newest NAME-v*), and an artifact named per tag.

About
: arch-package

Scope
: rust-ide-one, grenudi/arch-repository

Tracked by
: rust-ide-arch-missing-pieces


<a id="2026-12-07-the-package-composes-in-rust"></a>
### 2026-12-07-the-package-composes-in-rust

Date
: 2026-12-07

Brief
: The package composes its settings and wrappers at build with rust-ide-compose into /usr/lib/rust-ide-one; the programs find it by a root built in; /usr/bin/rust-ide-zed is the one command

Decision
: packaging/arch/PKGBUILD builds the Rust programs with RUST_IDE_ONE_ROOT=/usr/lib/rust-ide-one (compose::built_for: the installed programs find rust-ide-zed.json and rust-ide-front.json there with no environment), and runs rust-ide-compose (src/compose.rs, the flake's composition logic in Rust) to write into that place what the flake wrote into its gc root: bin/ (rust-ide-analyzer, rust-ide-bridge, one rust-ide-ls-NAME wrapper per server, the programs), zed-settings.json, the launcher's and the front's declarations, config/rust-analyzer/. Same shape as the gc root, so the proofs ask one place (tests/common: RUST_IDE_ONE_INSTALLED, else the package's place when installed, else the gc root). /usr/bin gets only rust-ide-zed and rust-ide-compdb, the commands a person runs. The launcher's GPU fields become optional (nix_gpu): the package declares none, Arch's zed uses the system's Vulkan loader. The source is the release tag (git); CI builds a pull request's commit by RUST_IDE_ONE_SOURCE. The README's install lines are one file, packaging/test/install.sh, which the proof runs and a test holds the README to. The weekly pin move's successor is the weekly proof of the served package (arch-package.yml schedule); the pin-timer proof checks it on Arch.

Why
: One owner per fact: the composition was nix code, and a PKGBUILD composing JSON with jq would be logic in shell (practice 21); in Rust it is tested (compose's unit proofs) and the same file serves both installs until the flake retires. A root built in keeps every client (Zed, the plugin's launchers, agents) starting the same binary with nothing set. /usr/lib/PACKAGE is Arch's place for a package's own programs.

Rejected
: jq or a shell script in the PKGBUILD composing the settings: logic in shell, untested. Shell wrappers in /usr/bin setting RUST_IDE_ZED_CONFIG (the flake's wrapProgram): a second program per command, for a path known at build. Every rust-ide-ls-NAME in /usr/bin: ten names on every PATH that only the composition starts. /usr/share/rust-ide-one for the whole: share holds no programs. The tarball of the tag as source: a pull request's commit has no tarball; git's tag is the release's.

About
: arch-package

Scope
: rust-ide-one

Tracked by
: rust-ide-arch-package


<a id="2026-12-07-the-flake-is-retired-the-arch-package-is-the-one"></a>
### 2026-12-07-the-flake-is-retired-the-arch-package-is-the-one

Date
: 2026-12-07

Brief
: The flake is retired: the Arch package is the one install, and leaving the nix install is the README's five commands, run by the author

Decision
: flake.nix, flake.lock, plugin/install-root and settings/host-gpu.json go; the plugin's launchers start only the package's front (/usr/lib/rust-ide-one) and say so when it is missing; the proofs run against the package alone (RUST_IDE_ONE_INSTALLED for another place); the language table drops its nixpkgs names (the wrapper of rust-analyzer is told by its binary, rust-ide-analyzer); the launcher's nix GPU workaround goes (Arch's zed uses the system's Vulkan loader). The README's 'Moving off the nix install' gives the commands: disable the pin-move timer, remove its units, the links and the gc root, nix-collect-garbage.

Why
: The brief (2026-12-07): retire the flake only after the package is proved from [grenudi]; root steps and the removal of the old gc root are the author's, given as commands. No non-Arch host is named, so nothing keeps the flake.

Rejected
: A removal job that names every link and stops on a stranger (the backlog item's first plan): the removal is the author's, once per machine, and five plain commands he reads are clearer than a program he must trust; keeping the flake beside the package for other distributions: no host asks for it, and two installs of one thing drift.

About
: arch-package

Tracked by
: rust-ide-retire-nix-install


<a id="2026-12-08-plugin-enabled-for-every-session"></a>
### 2026-12-08-plugin-enabled-for-every-session

Date
: 2026-12-08

Brief
: The plugin is enabled for every session in the user's settings, as decision 2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front planned; the repositories' own settings stay

Decision
: rust-ide-one@rust-ide-one is enabled in ~/.claude/settings.json, so every session is offered the bridge's tools and the LSP tool; the lazy front starts nothing until a call works in a Rust project. The repositories that enable it in their own settings keep doing so.

Why
: Seen 2026-12-08 in ~/.claude/settings.json (last changed 2026-12-07 15:44 CET; who enabled it is not recorded). It is step 2 of decision 2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front, whose step 1, the lazy front, is done (item rust-ide-bridge-lazy-per-call); item rust-ide-enable-for-every-session said it supersedes the per-repository decision when taken.

Rejected
: Keeping the per-repository decision as the record: it no longer says what is, and a session in /home/mll or in a worktree away from its start folder now has the tools.

About
: ide-agents-use

Supersedes
: 2026-12-03-plugin-enabled-per-rust-repository

Scope
: every Claude Code session of the user; the repositories' own .claude/settings.json

Tracked by
: rust-ide-enable-for-every-session


<a id="2026-12-08-rust-ide-command-names-stay"></a>
### 2026-12-08-rust-ide-command-names-stay

Date
: 2026-12-08

Brief
: The rust-ide-* command names stay as the 2026-12-03 design named them; they are not folded into one command with subcommands

Decision
: rust-ide-one ships 16 commands named rust-ide-* (rust-ide-zed, rust-ide-front, rust-ide-compdb and the rest), named in the 2026-12-03 design with no naming decision recorded until now. They keep those names, rust-ide-zed included.

Why
: The author, 2026-12-08, asked why the command is rust-ide-zed and, told it is one of 16 named in the design: 'i just didnt know the established structure. let it stay as is' (turn of that day, relayed by the Top).

Rejected
: Folding them into one rust-ide-one command with subcommands: the author did not ask for it once he knew the structure; each command is its own program with its own declared invocation surface (argenv), started by name by hooks, units and other sessions.

About
: editor

Scope
: the author, rust-ide-one builders, ideal-agent and every session that starts a rust-ide-* command


<a id="2026-12-09-arch-builds-are-release-steps"></a>
### 2026-12-09-arch-builds-are-release-steps

Date
: 2026-12-09

Brief
: rust-ide-one's checks are one land-check (the data verify); the Arch package builds are release steps on main, not pull-request checks

Decision
: The Makefile's land-check runs tad engine and make verify, with tad pinned under the cache; the tad workflow runs only make land-check. arch-package.yml, arch-pieces.yml and arch-zed.yml no longer run on pull requests: they build and prove each package on a push to main (arch-zed only when its PKGBUILD changes), on request, and arch-package weekly; their release jobs follow.

Why
: one-research's backlog item checks-declared-once, the author's go of 2026-12-09, asked by b-ia-cdo; GitHub is a mirror, land's local route is the gate (decision 2026-12-09-land-merges-locally-github-a-mirror). A package build is minutes (pieces, 2 to 17) to an hour (Zed) and needs Docker and the network: it belongs with the release, not in the merge gate.

Rejected
: Running the package builds inside land-check: Docker and an hour of Zed on the lab host before every landing. Keeping the workflows on pull requests beside land-check: a second list of checks, what checks-declared refuses. Making the package proof the only pre-merge proof of src/ changes: the cargo tests run against the installed package (packaging/test/prove.sh) and stay in the release proof on main; a src/ change is therefore proved after it merges - to be revisited if a bad one reaches main.

About
: composition

Scope
: rust-ide-one


<a id="2026-12-24-a-call-by-name-asks-the-callers-repository"></a>
### 2026-12-24-a-call-by-name-asks-the-callers-repository

Date
: 2026-12-24

Brief
: A call by name asks every Cargo workspace of the caller's repository that holds the name, at the folder of that moment, and never calls a missing answer none

Decision
: The plugin's PreToolUse hook (hooks/hooks.json, rust-ide-front --caller-folder) adds the caller's folder to references and definition; both also take `path`, a place the agent names. The front (src/by_name.rs) finds the repository, the Rust files that hold the name as a word (git grep) and their workspaces, asks at most four, the caller's and the defining ones first, and makes one answer that names what was asked, not asked, gave no answer, and is read by no server. The project last worked in is asked only from a folder with no Rust, and only while it exists; the broker ends the bridge of a deleted project. The bridge waits until rust-analyzer has read the workspace (150 s at most, then the error "not ready yet"); symbols are searched among all, not types alone.

Why
: The author's agents lost their references daily (research references-none-causes); an empty answer that is not one is worse than none, since it is believed.

Rejected
: One rust-analyzer over all workspaces (linkedProjects): it loads every tool crate of a lab for one name, and is a client option, which no client sends. Asking all workspaces: walleye has about twenty, the budget holds four servers; the text search finds the few that can matter. Keeping the last project first: the cause of the deleted worktree. The hook deciding permission (allow): it would approve calls the person did not. Making manifests for scripts: files of ours in another's repository; a later item if it costs enough. A session's folder read from /proc: it is not the shell's.

About
: agent-bridge

Research
: references-none-causes

Amends
: 2026-12-03-the-lazy-front

Scope
: every agent's references and definition

Tracked by
: references-in-fresh-worktrees


<a id="2026-12-24-agents-servers-run-below-the-desk"></a>
### 2026-12-24-agents-servers-run-below-the-desk

Date
: 2026-12-24

Brief
: Every language server started for an agent runs at the lowest CPU priority and idle I/O, and its cargo builds with two jobs

Decision
: The broker and rust-ide-front --run-server start a server through nice -n 40 ionice -c 3 with CARGO_BUILD_JOBS=2; all it starts inherits both.

Why
: The lab machine is also the author's desk. Loading one Rust file starts cargo check on the whole workspace with a job per core, at the -8 ananicy gives the desktop app's processes: ahead of his own programs, though no agent chose it (measured 2026-12-24 at load 66). ananicy has no rule named rust-analyzer that would raise it again.

Rejected
: The jobs in settings/rust-analyzer.toml (as proposed): that one file also sets the author's own Zed, whose checks would slow down. nice -n 19: from -8 it gives 11, level with our builds. An ananicy rule: a file of the system's, which the package would have to own and other desks do not run. A cgroup CPU weight by systemd-run: works too, but needs a unit per server and a user manager, which a container has not. check.workspace = false: hides errors in the crates that use the changed one.

About
: agent-bridge

Scope
: the broker's bridges and Claude Code's LSP tool; not the author's Zed

Tracked by
: servers-below-the-desk


<a id="2026-12-24-agents-servers-check-only-when-asked"></a>
### 2026-12-24-agents-servers-check-only-when-asked

Date
: 2026-12-24

Brief
: Agents' rust-analyzer runs no cargo check at load or save; the bridge's diagnostics asks for the check of the file's own crate and waits for its end

Decision
: rust-ide-compose lays settings/rust-analyzer-agents.toml (checkOnSave = false, check.workspace = false) over the one rust-analyzer.toml into config-agents/, read through the wrapper rust-ide-analyzer-agents; Zed reads rust-analyzer.toml alone. The bridge sends rust-analyzer/runFlycheck before it answers diagnostics, waits up to 120 s for the progress of that check to end, and says NOT COMPLETE when it did not. An idle bridge ends after 10 minutes, not 20.

Why
: With checkOnSave rust-analyzer checks the whole workspace once at its load (crates/rust-analyzer/src/main_loop.rs), so every worktree an agent opened compiled on the author's desk. Where the scheduler is scx_lavd in its power-save mode, nice and cgroup weights do nothing (measured by lab-machine, #360): only less work spares him. Diagnostics said none found before any check had run.

Rejected
: One server per repository, not per worktree (asked by the Top): a rust-analyzer answers from one worktree's files, and each agent's worktree differs; a shared one would answer for another's branch. check.workspace = true on demand: compiles the crates that use the file's one too, for a question about one file. The same for Zed: a person at an editor wants errors as they save. The LSP tool loses the compiler's errors after an edit and keeps rust-analyzer's own; the bridge's diagnostics gives both.

About
: agent-bridge

Amends
: 2026-12-03-every-answer-from-its-owner

Scope
: the broker's bridges and Claude Code's LSP tool; not the author's Zed

Tracked by
: servers-below-the-desk


<a id="2026-12-24-one-build-folder-per-repository"></a>
### 2026-12-24-one-build-folder-per-repository

Date
: 2026-12-24

Brief
: All worktrees of a repository share one cargo build folder for agents' servers; a folder unused for 14 days is removed

Decision
: The broker names a bridge's CARGO_TARGET_DIR by the repository's common git folder, not by the worktree; at each start it marks that folder used and, beside the start, removes those unused for 14 days (front::use_and_prune, as the LSP tool's).

Why
: An agent's worktree is minutes old; rust-analyzer is not ready before build scripts and macros are compiled, and compiled anew per worktree that took up to 102 s: an agent goes back to grep. 127 folders held 35 GB on the lab and nothing ended them.

Rejected
: Building the macros before anyone asks: work on the author's desk for worktrees that may never ask. sccache or a shared RUSTC_WRAPPER: one more program, and it changes how rustc is called. Sharing with the agents' own cargo target folders: their long builds would hold the lock the server waits for. Known cost: two servers of one repository that compile at once wait for each other's lock.

About
: agent-bridge

Research
: first-answer-measured

Scope
: the broker's bridges

Tracked by
: rust-ide-bridge-build-folders-end


<a id="2026-12-24-the-broker-speaks-lsp-itself"></a>
### 2026-12-24-the-broker-speaks-lsp-itself

Date
: 2026-12-24

Brief
: One rust-analyzer per repository serves its worktrees, driven by an LSP client of our own in the broker, not by mcp-language-server

Decision
: The broker keys a rust-analyzer by the repository's common git folder. A call's worktree is joined with workspace/didChangeWorkspaceFolders when first asked for, and left when it is deleted or unasked for ten minutes; the server ends when none is left. Requests of several agents go at once, told apart by id; each answer keeps only places inside the caller's worktree (a path dependency outside it is kept and named). rust-analyzer watches the files itself (files.watcher = server, agents' settings). The six tools keep their names, arguments and words, so the proofs of 0.1.4 (tests/by_name.rs, front, rename_after_edit, bridge_ends, one_settings) hold it to today's behaviour; new ones: two worktrees with different text each answered from its own, a slow diagnostics that holds up nobody, a rename that touches one worktree only. mcp-language-server stays for the other kinds until they are moved, then its package goes.

Why
: Memory: 21 GB of swap on the author's machine was mostly one rust-analyzer per worktree; three in one server cost what one does. Time: joining takes 4 to 11 s. The bridge would have to be rewritten to be shared (one message at a time, one folder), it is unmaintained since 2025-06, and we carry five patches on it, about 900 lines.

Rejected
: A sixth patch that gives mcp-language-server several folders and concurrency: the larger half of a program nobody maintains, in Go. rust-analyzer-mcp (zeenix): one workspace per process too, and returns edits the agent must apply. lspmux: shares one server among editors, by the same root; it does not join worktrees. One server per machine for all repositories: one crash or reload for everybody, and nothing saved, since repositories share few crates at one version.

About
: agent-bridge

Research
: one-server-measured

Amends
: 2026-12-24-one-build-folder-per-repository

Scope
: the broker; rust-analyzer first, the other servers after

Tracked by
: one-server-per-repository


<a id="2026-12-24-lsp-from-rust-analyzers-own-crates"></a>
### 2026-12-24-lsp-from-rust-analyzers-own-crates

Date
: 2026-12-24

Brief
: The broker's LSP client is built on lsp-server (framing) and gen-lsp-types (types), rust-analyzer's own crates; ours is only the sharing: joining worktrees and keeping callers apart

Decision
: Ours to write: which worktrees a server holds, when one joins and leaves, readiness after a join, whose answer is whose, and the six tools. Not ours: messages, framing, types.
Proofs added at the Top's word: when the server crashes or hangs, every agent waiting on it is told "not ready" and none "none", and the next call starts a new one; a worktree whose manifest or sources are broken changes no answer in another. mcp-language-server's way stays reachable by one setting (RUST_IDE_BROKER_SHARED=false) until the new one has served a day of work.

Why
: The Top asked whether others had been looked at; the earlier decision set lspmux aside unread. Read now, its reason holds, and the crates take the protocol off our hands.

Rejected
: lspmux: one root per server, by its key; and EUPL-1.2 code cannot go into a 0BSD work. mcpls: roots fixed at the start (its issue 986); giving it joining and per-caller answers is a change through 180,000 lines and its security model, yet it is the one to offer our findings to, and to look at again when 986 is closed. agent-lsp: joins folders, but for one session, in Go, and says nothing of whose worktree an answer is from. async-lsp: an older types crate and an async runtime for one child process. lsp-types: dormant.

About
: agent-bridge

Research
: lsp-clients-surveyed

Amends
: 2026-12-24-the-broker-speaks-lsp-itself

Scope
: the broker

Tracked by
: one-server-per-repository


<a id="2026-12-24-a-build-folder-begins-from-a-siblings"></a>
### 2026-12-24-a-build-folder-begins-from-a-siblings

Date
: 2026-12-24

Brief
: Each workspace has a build folder of its own, begun with its repository's last used one's third-party builds and nothing else

Decision
: src/builds.rs: a new folder copies (cp --reflink=auto) from the last used sibling no cargo is writing to, held by cargo's own locks, the builds of third-party crates: those cargo metadata gives a source, that need no crate built from a path, share their name with none, and whose recorded sources (rustc's .d files) are the very ones this worktree has the crate from, so that a sibling's fork by path is not taken for the crate of its name. A macro with a build script is left out: it may keep a path into the sibling's folder. Only the layout known here is read (PROFILE/build/CRATE, or TRIPLE/PROFILE/build/CRATE); anything else is left out. The folder is both cargo's target and build directory (CARGO_TARGET_DIR, CARGO_BUILD_BUILD_DIR), whatever the repository or machine sets. It is made under a name of its own and renamed whole. A gone workspace's folder is removed at the next start, but the last used one stays to begin from; a repository's folders go after 14 days unused. Known limit: a third-party build script that reads an environment variable without telling cargo (rerun-if-env-changed) keeps the sibling's value when the two worktrees' [env] differ; cargo does the same within one folder when that setting changes.

Why
: Shared folders gave false verdicts (research shared-build-folder-lies); empty ones cost up to 109 s before the first answer.

Rejected
: One shared folder with the checks alone kept apart (a cargo wrapper by the variable CARGO): a build script's output still crosses. Copying all and taking the repository's own crates out: the first draft; its review reproduced three ways in which something of ours was not foreseen and crossed (a set build.target, build.build-dir, an optional path crate the other worktree does not use). No copy at all: sound, as 0.1.3 is, and up to 109 s before the first answer, when agents go back to grep. Hard links: cargo writes some files in place.

About
: agent-bridge

Research
: shared-build-folder-lies

Supersedes
: 2026-12-24-one-build-folder-per-repository

Scope
: the broker's bridges

Tracked by
: references-in-fresh-worktrees


<a id="2026-12-24-review-and-packaged-proof-before-a-release"></a>
### 2026-12-24-review-and-packaged-proof-before-a-release

Date
: 2026-12-24

Brief
: No release goes out before a review of its change, and none is handed to the author before the core proofs passed on the released package's own files

Decision
: Before a version bump lands: a review by the programmer role of the whole change, every finding fixed or answered. After the release, before the author is given a line: tests/by_name.rs run against the package's own files. Its core is a_sound_and_a_broken_worktree_are_each_told_their_own_truth_in_every_order. A release found wrong is marked a pre-release, which grenudi/arch-repository does not take, and the repository is run again; it then serves the newest sound one.

Why
: The Top, 2026-12-24: twice the author was given a line and twice it was taken back; the third shall hold. 0.1.3 and 0.1.4 were released with every proof passing; trying the first on a real lab, and the review after the second, found what the proofs had not asked.

Rejected
: Deleting a wrong release: whoever has it could no longer see what it was and why it was withdrawn.

About
: agent-bridge

Scope
: rust-ide-one's owner

Tracked by
: references-in-fresh-worktrees
