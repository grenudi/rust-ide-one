<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="rust-ide-one-licence"></a>
### The repository's licence: the author's choice, recorded as a decision (the commons' default is MIT OR Apache-2.0; Zed's own code is GPL/AGPL)

Status
: open

Note
: The steward's review, 2026-12-02: a public repository with no licence. Then LICENSE files, REUSE.toml and a licence check in CI (idealkb's bin/check-licences.sh, once idealkb lays it for every base).

Waits
: the author

About
: composition

Opened
: 2026-12-02


<a id="rust-ide-repository"></a>
### The composed Rust IDE in grenudi/rust-ide-one: Zed's settings, rust-analyzer and the bridge pinned by nix (rustnix's way, project-independent), and a Claude Code plugin (lspServers, .mcp.json server rust) agents install

Status
: open

Note
: Decisions 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server and 2026-12-02-composition-is-rust-ide-one. The repository exists (README only, main). Ready to build: rust-analyzer from a nix pin, mcp-language-server, the plugin; tests/ide_rename.rs passes against a stand-in (~/.cache/research-rust-ide/composition) and goes green against this.

About
: composition

Opened
: 2026-12-02

Needs
: build

Proof
: tests/ide_rename.rs with RUST_IDE at its checkout


<a id="rust-ide-agent-bridge"></a>
### Agents rename, find references and read diagnostics through the composition: Claude Code's LSP tool (rust-analyzer) and mcp-language-server's rename, declared in its plugin

Status
: open

Note
: Measured 2026-12-02: a cold bridge renames in 7-11 s at 1.6-1.7 GB; it must ask again while rust-analyzer indexes. Until ACP gives agents Zed's own language servers (item rust-ide-acp-lsp-upstream) this rust-analyzer runs beside Zed's, from the same settings.

Blocked by
: rust-ide-repository

About
: agent-bridge

Opened
: 2026-12-02

Needs
: build

Proof
: tests/ide_rename.rs, its ignore taken away


<a id="rust-ide-on-the-lab"></a>
### Zed and the composition on the lab machine, kept by its keeper; the author opens it from his machine by Zed's remote development and watches an agent's rename land

Status
: open

Blocked by
: rust-ide-repository,rust-ide-zed-rhizcut

About
: composition

Opened
: 2026-12-02

Needs
: build

Proof
: the author sees an agent's edit appear in Zed's buffer as it is made

Witness
: person


<a id="rust-ide-bridge-gaps"></a>
### mcp-language-server's gaps, as upstream items: no sign of readiness while indexing, no exit when its input closes, every workspace file opened in the language server, one target dir per bridge

Status
: open

Note
: Seen 2026-12-02 (research rust-ide-rename-measured).

Waits
: the author's word before anything goes upstream

About
: agent-bridge

Opened
: 2026-12-02

Needs
: build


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
