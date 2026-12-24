<!-- Generated from data/ by tad. Do not edit by hand. -->

# Upstream Items

<a id="checkmake-0-3-2-fails-to-build-make-s-default"></a>
### checkmake 0.3.2 fails to build: make's default goal lints and the tag fails it; build 'binaries checkmake.1'; upstream moved to checkmake/checkmake

Upstream
: aur-checkmake

Form
: finding

State
: draft

From work
: rust-ide-arch-missing-pieces

About
: arch-package

Local ref
: packaging/arch/checkmake/PKGBUILD

Waits
: the author's go: a comment on the AUR is a message on his behalf

Last update
: 2026-12-07


<a id="ask-again-a-request-the-server-answered"></a>
### Ask again a request the server answered ContentModified (-32801): a rename that met the watcher's didChange failed though it succeeds a moment later

Upstream
: mcp-language-server

Form
: patch

State
: draft

From work
: rust-ide-bridge-gaps

About
: agent-bridge

Local ref
: packaging/arch/mcp-language-server/ask-again-when-content-modified.patch

File
: upstream/mcp-language-server/ask-again-a-request-the-server-answered/

Carried in
: grenudi/rust-ide-one packaging/arch/mcp-language-server (pkgrel 2) and flake.nix

Waits
: the author's go: a pull request upstream is a message on his behalf

Note
: Seen 2026-12-07 when main's Arch package run failed rename_after_edit with 'content modified (code: -32801)' on GitHub's runner, the same commit having passed on the pull request; the patch carries its own transport tests. Next: on the author's go, open it upstream beside PRs 140 and 141.

Last update
: 2026-12-07


<a id="know-the-workspace"></a>
### Wait until the server has read the workspace (experimental/serverStatus), and match Type::method

Upstream
: mcp-language-server

Form
: patch

State
: draft

From work
: references-in-fresh-worktrees

About
: agent-bridge

Local ref
: packaging/arch/mcp-language-server/know-the-workspace.patch

Carried in
: grenudi/rust-ide-one packaging/arch/mcp-language-server (pkgrel 3)

Waits
: the author's go: a pull request upstream is a message on his behalf

Note
: Carries its own unit tests. Upstream is unmaintained since 2025-06. Next: on the author's go, open it beside PRs 140 and 141.

Last update
: 2026-12-24


<a id="ra-user-file-fields"></a>
### The user's rust-analyzer.toml: workspace-level keys are applied and yet reported as unexpected fields

Upstream
: rust-analyzer

Form
: patch

State
: draft

From work
: first-answer-measured

About
: agent-bridge

Local ref
: packaging/arch/mcp-language-server/know-the-workspace.patch

Waits
: the author's go: a pull request upstream is a message on his behalf

Note
: GlobalWorkspaceLocalConfigInput::FIELDS (crates/rust-analyzer/src/config.rs:3609 at 2026-12-21) lists GlobalConfigInput and LocalConfigInput; WorkspaceConfigInput::FIELDS is missing. A one-line patch and a test. WORKAROUND(ra-user-file-fields): the bridge's withoutKnownSettings. Next: look whether upstream has it reported; on the author's go, send it.

Last update
: 2026-12-24
