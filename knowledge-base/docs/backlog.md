<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="rust-ide-acp-lsp-upstream"></a>
### Agents work through Zed's own rust-analyzer: ACP's LSP proxy (PR #2154, lsp/servers and lsp/request) in Zed and claude-agent-acp - review, test and support upstream; then the beside-bridge goes

Status
: open

Waits
: the author's word before anything goes upstream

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
: Research once the IDE is in daily use; claims of intent are item intent-claims.

About
: composition

Opened
: 2026-12-02

Needs
: research


<a id="rust-ide-zed-rhizcut"></a>
### Zed through our rhizcut: grenudi/zed as an integration cutting, topics assembled onto each stable release, built by nix on the lab, followed by a timer

Status
: open

Note
: Decision 2026-12-02-zed-through-our-rhizcut. The fork exists: grenudi/zed (2026-12-02). Not measured yet: Zed's build time, memory and disk on the lab - the first build measures them, with no lane build beside it.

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


<a id="rust-ide-one-licence"></a>
### The repository's licence: the author's choice, recorded as a decision

Status
: done

Note
: 0BSD (decision 2026-12-02-licence-0bsd, turn 2026-12-02-133109): LICENSE, REUSE.toml. idealkb's generic check-licences.sh does not know 0BSD's text file yet (asked of its owner).

About
: composition

Opened
: 2026-12-02


<a id="rust-ide-composition-limits"></a>
### Each limit of the composition measured where the design says: bridges whose session is gone, memory per bridge and in all, build folders, the gc root's closure, Zed's old servers - for the patrol

Status
: open

Blocked by
: rust-ide-agent-bridge

About
: composition

Opened
: 2026-12-03

Needs
: build

Proof
: every limits row has a measure that runs and gives a value with its day (tad q design, Limits and lifetimes)

Rank
: 5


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
: Upstream is unmaintained since 2025-06 (research rust-ide-design-after-ways); each carried patch is an upstream item with --carried-in when the flake carries it.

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


<a id="rust-ide-on-the-lab"></a>
### The composition installed on the lab with the install app (a user build), Zed from it on the machine the author works on; he opens a project with rust-ide-zed and watches an agent's rename land; remote development stays declared

Status
: in-progress

Note
: Built 2026-12-03 (decision 2026-12-03-zed-local-now-remote-kept, research rust-ide-zed-on-the-lab-measured): rust-ide-zed opens Zed 1.30.2 on the GTX 1080 and starts the composition's rust-analyzer after a folder is trusted. Left: the author's own look (author-sees-edit), question zed-trust; the remote server stays declared, not installed.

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

Witness
: person
