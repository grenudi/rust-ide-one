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
: Keeping the IDE records in ideal-agent's base: they are this project's domain, there only because this repository did not exist yet. A subject for the author's words: they are a kind of record, not a thing records are about. A layout check in CI now: ideal-agent's layout-check has no pinned install another repository can run (raised to ideal-agent's builder). Copying a licence check here: idealkb is asked to lay one for every base.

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


<a id="2026-12-02-licence-0bsd"></a>
### 2026-12-02-licence-0bsd

Date
: 2026-12-02

Brief
: rust-ide-one is 0BSD: LICENSE holds its text, REUSE.toml covers every path; what comes from Zed keeps GPL/AGPL in grenudi/zed's topics

Decision
: Everything written here is 0BSD (LICENSE, REUSE.toml with SPDX-License-Identifier 0BSD, copyright 2026 grenudi). Code taken from Zed is not placed here: it keeps Zed's GPL/AGPL and lives in grenudi/zed's topics.

Why
: The author, 2026-12-02 (turn 2026-12-02-133109), after the three were explained: yes to 0BSD, 'more prefferable for our work than what we chose before'.

Rejected
: MIT OR Apache-2.0 (the commons' choice so far): the author prefers 0BSD. GPL-3.0, to match Zed: the composition's own files need not carry Zed's terms; Zed's code stays in its fork under its own.

About
: composition

Tracked by
: rust-ide-one-licence


<a id="2026-12-02-the-base-in-knowledge-base"></a>
### 2026-12-02-the-base-in-knowledge-base

Date
: 2026-12-02

Brief
: The base lives in knowledge-base/, named by the root tad.toml; the repository's root is left for the IDE's own files

Decision
: git mv of tables.toml, data/, records/, queries/, docs/, research/ and bin/ into knowledge-base/; tad.toml at the root with base = "knowledge-base"; idealkb.toml (the pin), AGENTS.md (pointing in), CLAUDE.md (@AGENTS.md, @knowledge-base/AGENTS.md), README, Makefile, LICENSE, REUSE.toml and .github/ stay at the root; knowledge-base/AGENTS.md holds idealkb's part and knowledge-base/README.md its map. tad 0.8.0 pinned (knowledge-base/bin/install-tad.sh); ikb 0.8.0 is needed to find the base from the root (idealkb's install-ikb.sh still pins 0.6.1: asked of its owner). Followed idealkb 0.31.0 in the same change.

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
