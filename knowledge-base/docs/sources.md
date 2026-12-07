<!-- Generated from data/ by tad. Do not edit by hand. -->

# Sources

<a id="zed-acp-overview"></a>
### Agent Client Protocol: overview

Url
: https://agentclientprotocol.com/protocol/overview

Year
: 2026

By
: Zed Industries

Takes
: what a client offers an ACP agent: permission, fs read/write, terminal, elicitation - nothing of language servers


<a id="acp-pr-2154-lsp-proxy"></a>
### ACP PR #2154: propose LSP proxy methods

Url
: https://github.com/agentclientprotocol/agent-client-protocol/pull/2154

Year
: 2026

By
: ojkelly

Takes
: open proposal: lsp/servers and lsp/request, with a working Zed patch on _meta; #1292 closed before it


<a id="claude-agent-acp"></a>
### claude-agent-acp

Url
: https://github.com/agentclientprotocol/claude-agent-acp

Year
: 2026

By
: agentclientprotocol

Takes
: Claude Code as an ACP agent in Zed, Apache-2.0; no LSP


<a id="zed-external-agents"></a>
### Zed docs: external agents

Url
: https://zed.dev/docs/ai/external-agents

Year
: 2026

By
: Zed Industries

Takes
: external agents from the ACP registry; Zed's MCP servers may be forwarded; no LSP access named


<a id="zed-remote-development"></a>
### Zed docs: remote development

Url
: https://zed.dev/docs/remote-development

Year
: 2026

By
: Zed Industries

Takes
: source, language servers, tasks and terminal run on the remote host; the window on the author's machine


<a id="zed-collab-readme"></a>
### Zed collab crate README

Url
: https://github.com/zed-industries/zed/blob/main/crates/collab/README.md

Year
: 2026

By
: Zed Industries

Takes
: collab needs Postgres and LiveKit, sign-in through zed.dev; local-collaboration docs removed (#45301): no supported self-hosting


<a id="zed-configuring"></a>
### Zed docs: configuring Zed

Url
: https://zed.dev/docs/configuring-zed

Year
: 2026

By
: Zed Industries

Takes
: settings.json, project .zed/settings.json, auto_install_extensions, lsp.rust-analyzer settings - a composition is declarable


<a id="claude-code-code-intelligence"></a>
### Claude Code: code intelligence plugins and the LSP tool

Url
: https://code.claude.com/docs/en/plugins/code-intelligence.md

Year
: 2026

By
: Anthropic

Takes
: LSP tool (since 2.0.74): definition, references, hover, symbols, implementations, call hierarchy, diagnostics after edits; read-only, no rename; rust-analyzer-lsp plugin; lspServers in a plugin


<a id="claude-code-vs-code"></a>
### Claude Code: VS Code extension

Url
: https://code.claude.com/docs/en/vs-code.md

Year
: 2026

By
: Anthropic

Takes
: the extension gives the CLI mcp__ide__getDiagnostics; on Open VSX


<a id="mcp-language-server"></a>
### mcp-language-server

Url
: https://github.com/isaacphi/mcp-language-server

Year
: 2026

By
: isaacphi

Takes
: Go, BSD-3: definition, references, diagnostics, hover, rename_symbol, edit_file over MCP for any LSP server


<a id="serena"></a>
### Serena

Url
: https://github.com/oraios/serena

Year
: 2026

By
: Oraios AI

Takes
: Python, now GPL-3.0-or-later (SolidLSP MIT): symbol tools incl. rename over LSP


<a id="open-collaboration-tools"></a>
### Open Collaboration Tools

Url
: https://github.com/eclipse-oct/open-collaboration-tools

Year
: 2026

By
: Eclipse / TypeFox

Takes
: MIT, one-container self-hosted server, VS Code, Theia, Monaco; cursors and selections as awareness


<a id="vscode-server-license"></a>
### Visual Studio Code Server license

Url
: https://code.visualstudio.com/license/server

Year
: 2026

By
: Microsoft

Takes
: code serve-web may not be hosted or offered for others: code-server or openvscode-server (MIT) instead


<a id="mcp-agent-mail"></a>
### mcp_agent_mail

Url
: https://github.com/Dicklesworthstone/mcp_agent_mail

Year
: 2026

By
: Dicklesworthstone

Takes
: agents' identities, mail threads and advisory file leases with TTL, called change-intent signalling


<a id="claude-code-agent-teams"></a>
### Claude Code: agent teams

Url
: https://code.claude.com/docs/en/agent-teams

Year
: 2026

By
: Anthropic

Takes
: a shared task list with claims, dependencies, mailboxes and plan approval; ownership by files


<a id="rust-analyzer-config-rs"></a>
### rust-analyzer config.rs at tag 2026-11-23

Url
: https://github.com/rust-lang/rust-analyzer/blob/2026-11-23/crates/rust-analyzer/src/config.rs

Year
: 2026

By
: rust-lang/rust-analyzer

Takes
: where settings are read (initializationOptions, workspace/configuration, user rust-analyzer.toml under the XDG config dir, workspace rust-analyzer.toml) and their precedence: client above the user file for global options; no way to ask the effective configuration


<a id="rust-analyzer-book-configuration"></a>
### rust-analyzer book: configuration

Url
: https://rust-analyzer.github.io/book/configuration.html

Year
: 2026

By
: rust-lang/rust-analyzer

Takes
: rust-analyzer.toml is work in progress: many options not supported yet


<a id="mcp-language-server-pr-140"></a>
### mcp-language-server PR #140: exit on stdin EOF, reliable child teardown

Url
: https://github.com/isaacphi/mcp-language-server/pull/140

Year
: 2026

By
: isaacphi/mcp-language-server

Takes
: the fix for the bridge that outlives its session; open, unmerged


<a id="mcp-language-server-pr-141"></a>
### mcp-language-server PR #141: rename on stale buffers corrupts files

Url
: https://github.com/isaacphi/mcp-language-server/pull/141

Year
: 2026

By
: isaacphi/mcp-language-server

Takes
: rename_symbol plans against buffers opened before a file was edited on disk and can silently corrupt it; open, unmerged


<a id="mcp-language-server-issue-41"></a>
### mcp-language-server issue #41: how to configure the language server (rust-analyzer)

Url
: https://github.com/isaacphi/mcp-language-server/issues/41

Year
: 2025

By
: isaacphi/mcp-language-server

Takes
: no way to pass settings: a fixed gopls codelens map as initializationOptions, {} to workspace/configuration; open since 2025-06


<a id="rust-analyzer-mcp"></a>
### zeenix/rust-analyzer-mcp

Url
: https://github.com/zeenix/rust-analyzer-mcp

Year
: 2026

By
: zeenix

Takes
: a Rust MCP server over rust-analyzer (MIT, v0.4.0): rename returns edits without applying them, refuses while rust-analyzer loads, --config passes settings; README only


<a id="claude-code-plugins-reference"></a>
### Claude Code: plugins reference

Url
: https://code.claude.com/docs/en/plugins-reference

Year
: 2026

By
: Anthropic

Takes
: lspServers fields (command, initializationOptions, settings, startupTimeout...); CLAUDE_PLUGIN_ROOT, CLAUDE_PLUGIN_DATA and CLAUDE_PROJECT_DIR expanded in an MCP server's command, args and env


<a id="claude-code-mcp"></a>
### Claude Code: MCP and its environment variables

Url
: https://code.claude.com/docs/en/mcp

Year
: 2026

By
: Anthropic

Takes
: MCP_TIMEOUT, the server start timeout, 30 s by default; the stdio idle timeout


<a id="zed-linux-docs"></a>
### Zed on Linux (docs)

Url
: https://zed.dev/docs/linux

Takes
: On X11 the scale is GPUI_X11_SCALE_FACTOR, else Xft.dpi, else RandR from resolution and physical size; nothing is said of Wayland


<a id="zed-default-settings"></a>
### Zed default settings.json

Url
: https://raw.githubusercontent.com/zed-industries/zed/main/assets/settings/default.json

Takes
: buffer_font_family .ZedMono, buffer_font_size 15, ui_font_size 16, buffer_line_height comfortable, agent_servers {}


<a id="zed-fonts-readme"></a>
### zed-industries/zed-fonts README

Url
: https://github.com/zed-industries/zed-fonts

Takes
: Zed's default fonts are IBM Plex Sans and Lilex; .ZedMono and .ZedSans resolve to them; earlier Zed Mono was a custom Iosevka build


<a id="zed-toml-docs"></a>
### Zed docs: TOML

Url
: https://zed.dev/docs/languages/toml

Takes
: TOML is an extension with tree-sitter highlighting only; a language server is the Tombi extension


<a id="zed-yaml-docs"></a>
### Zed docs: YAML

Url
: https://zed.dev/docs/languages/yaml

Takes
: YAML is native with redhat yaml-language-server, schemas from SchemaStore or the lsp settings or a modeline; Prettier formats


<a id="zed-markdown-docs"></a>
### Zed docs: Markdown

Url
: https://zed.dev/docs/languages/markdown

Takes
: Markdown is native, tree-sitter, language server N/A, Prettier formats


<a id="zed-makefile-docs"></a>
### Zed docs: Makefile

Url
: https://zed.dev/docs/languages/makefile

Takes
: Makefile support is the community Make extension (caius/zed-make): tree-sitter, no language server


<a id="tombi-json-schema"></a>
### Tombi: JSON Schema

Url
: https://tombi-toml.github.io/tombi/docs/json-schema/

Takes
: Schema priority: #:schema directive (Taplo-compatible), tombi.toml, SchemaStore; raw GitHub URLs; embedded schemas tombi://; 24 h cache; private GitHub fetch with GH_TOKEN


<a id="taplo-directives"></a>
### Taplo: directives

Url
: https://taplo.tamasfe.dev/configuration/directives.html

Takes
: #:schema PATH-OR-URL as the first comment of a TOML file associates a JSON Schema


<a id="zed-agent-panel-docs"></a>
### Zed docs: agent panel

Url
: https://zed.dev/docs/ai/agent-panel

Takes
: Following the agent: Zed's view follows an agent's reads and edits


<a id="fonts-comparison-favtutor"></a>
### 41 coding fonts tested (favtutor)

Url
: https://favtutor.com/best-coding-fonts

Takes
: Cell width and x-height per font: Iosevka 0.5 em, JetBrains Mono 0.6 em x-height 0.55; licences and release days


<a id="fonts-list-dracula"></a>
### 14 best fonts for programming in 2026

Url
: https://draculatheme.com/blog/best-fonts-for-programming-2026

Takes
: Other candidates: Google Sans Code, Intel One Mono, Geist Mono, Martian Mono, Azeret Mono, Red Hat Mono


<a id="lilex"></a>
### Lilex

Url
: https://lilex.myrt.co

Takes
: Zed's bundled default monospace font


<a id="osfact-readme"></a>
### lab-tools osfact README (schema/)

Url
: https://github.com/linux-phone-oco/lab-tools/blob/main/osfact/README.md

Takes
: osfact publishes a JSON Schema per file kind, generated from its types, and each file pins it in #:schema


<a id="kmscon-scale-design"></a>
### kmscon: where a readable console size belongs (DESIGN.md)

Url
: https://github.com/linux-phone-oco/docs/blob/main/upstream/kmscon/kmscon-auto-size-from-physical-size/DESIGN.md

Takes
: The kernel knows the panel's mm; each consumer decides readable size: phoc ceil(dpi/180), mutter 135 dpi target, KWin target by device class; cap keeps 360x540 logical px


<a id="zed-cli-help"></a>
### zeditor --help (the composition's Zed 1.30.2, run locally)

Url
: https://zed.dev/docs/cli

Takes
: -n new workspace, -a add to the open workspace, -e open in an existing window, -w wait, path:line:column


<a id="zed-lsp-patch-ojkelly"></a>
### ojkelly/zed 2dc1c62: agent_servers: Add the _zed.dev/lsp ACP extension

Url
: https://github.com/ojkelly/zed/commit/2dc1c62334e70cb8f563f0508ce6ed689c520050

Takes
: 578 lines, 6 files: lsp_proxy.rs, acp.rs, lsp_store.rs; _zed.dev/lsp/servers and /request, allow-list tested


<a id="rhizoid-backlog-zed"></a>
### git-rhizoid.github.io backlog: zed-integration-cutting and ranks 1-7

Url
: https://github.com/git-rhizoid/git-rhizoid.github.io

Takes
: ranks 3 zed-integration-cutting, 4 integration-follows-releases, 5 bump-follows-assembled-tags; grenudi/zed fork exists


<a id="claude-agent-acp-repo"></a>
### agentclientprotocol/claude-agent-acp (Apache-2.0, 0.114.0)

Url
: https://github.com/agentclientprotocol/claude-agent-acp

Takes
: The adapter has no LSP tool; in-process servers in src/mcp-servers.ts


<a id="zed-agent-url-prompt"></a>
### Zed PR #47959: initial prompt via zed://agent URL

Url
: https://github.com/zed-industries/zed/pull/47959

Takes
: zed://agent?prompt= opens a new thread with a pre-filled prompt


<a id="zed-deeplink-safeguards"></a>
### Zed PR #50936: safeguards for deep link prompt injections

Url
: https://github.com/zed-industries/zed/pull/50936

Takes
: a prompt from outside is never auto-submitted; the user reviews it; control characters stripped


<a id="zed-thread-url-discussion"></a>
### Zed discussion #66184: open an existing agent thread from a URL

Url
: https://github.com/zed-industries/zed/discussions/66184

Takes
: no route yet to reach a thread by session id from outside; the pieces (AgentPanel::load_agent_thread, ThreadMetadataStore) named


<a id="zed-settings-store-v1-30-2"></a>
### Zed v1.30.2 crates/settings settings_store.rs (recompute_values) and crates/paths paths.rs (global_settings_file)

Url
: https://github.com/zed-industries/zed/blob/v1.30.2/crates/settings/src/settings_store.rs

Author
: Zed Industries

Year
: 2026


<a id="src-kernel-coding-assistants"></a>
### Linux v7.3: Documentation/process/coding-assistants.rst

Url
: https://docs.kernel.org/process/coding-assistants.html

By
: Linux kernel

Takes
: agents never add Signed-off-by; Assisted-by names the analysis tools used; checkpatch, get_maintainer, never send


<a id="src-kernel-soc-clean-dts"></a>
### Linux v7.3: Documentation/process/maintainer-soc-clean-dts.rst

Url
: https://docs.kernel.org/process/maintainer-soc-clean-dts.html

By
: Linux kernel

Takes
: SoC DTS changes may add no new dtbs_check W=1 warnings


<a id="src-kernel-coccinelle-doc"></a>
### Linux v7.3: Documentation/dev-tools/coccinelle.rst

Url
: https://docs.kernel.org/dev-tools/coccinelle.html

By
: Linux kernel

Takes
: coccicheck modes patch/report/context/org; COCCI, M, C=1; .cocciconfig


<a id="src-kernel-sparse-doc"></a>
### Linux v7.3: Documentation/dev-tools/sparse.rst and scripts/Makefile.build

Url
: https://docs.kernel.org/dev-tools/sparse.html

By
: Linux kernel

Takes
: C=1/C=2; sparse runs on the compile's own flags plus the arch's CHECKFLAGS


<a id="src-b4-prep-docs"></a>
### b4 end-user docs: prep, preparing your patch series

Url
: https://b4.docs.kernel.org/en/latest/contributor/prep.html

Author
: Konstantin Ryabitsev

By
: kernel.org

Takes
: prep --check runs checkpatch per patch, command replaceable by prep-perpatch-check-cmd; --auto-to-cc uses get_maintainer


<a id="src-bootlin-elixir"></a>
### Bootlin Elixir cross referencer

Url
: https://github.com/bootlin/elixir

By
: Bootlin

Takes
: web cross-reference of all kernel tags incl. Kconfig and devicetree; REST API /api/ident/PROJECT/IDENT?version=&family=; self-host needs its own index


<a id="src-zed-tasks-docs"></a>
### Zed docs: Tasks

Url
: https://zed.dev/docs/tasks

By
: Zed

Takes
: tasks run commands in the terminal with ZED_FILE etc.; no problem matcher; tasks.json global or per worktree


<a id="src-zed-extension-tasks-64012"></a>
### zed-industries/zed #64012 (now discussion 64026): extensions can only ship tasks for languages they define

Url
: https://github.com/zed-industries/zed/issues/64012

By
: Zed community

Takes
: an extension ships tasks only as languages/LANG/tasks.json in a language it owns; no variable for the extension's folder


<a id="src-sashiko"></a>
### Sashiko: agentic code review for the Linux kernel

Url
: https://github.com/sashiko-dev/sashiko

By
: Google

Takes
: open-source local patch review (sashiko review RANGE) on Chris Mason's kernel review prompts; people put it in agent loops; maintainers keep it optional


<a id="src-kernel-clangd-setups"></a>
### How kernel developers set up clangd (bobankh 2025, donaldh 2025, linux-kernel-labs)

Url
: https://bobankh.com/posts/kernel-dev-lsp/

By
: kernel developers

Takes
: clangd with compile_commands.json from gen_compile_commands.py after a build; cscope/tags are the older way (make cscope tags)


<a id="src-vscode-profiles"></a>
### Profiles in Visual Studio Code

Url
: https://code.visualstudio.com/docs/configure/profiles

By
: Microsoft

Takes
: a named set of settings, extensions and layout for one workflow, switchable


<a id="osctrl-arch-packaging"></a>
### osctrl-arch: PKGBUILD, units, sysusers, tmpfiles, osctrl.target, conveyor.toml

Url
: https://github.com/grenudi/osctrl-arch

Year
: 2026

By
: grenudi

Takes
: The worked Arch way: needs in depends, setup as units and .d files, a target to turn it on and off, a clean-container test, the conveyor publishing


<a id="one-research-needs"></a>
### one-research docs/needs.md: how a program's needs are made true

Url
: https://github.com/grenudi/one-research/blob/main/docs/composed/needs.md

Year
: 2026

By
: grenudi

Takes
: system-deps checks only; cargo-deb, cargo-generate-rpm, cargo-aur make distro packages; cargo-dist installs on CI only; nobody made cargo an OS package manager; one owner per fact


<a id="archwiki-unofficial-repositories"></a>
### ArchWiki: Unofficial user repositories

Url
: https://wiki.archlinux.org/title/Unofficial_user_repositories

Year
: 2026

By
: Arch Linux wiki

Takes
: Personal repositories are named after their maintainer (alerque, seblu, heftig, orhun, grawlinson); signed with a key users lsign


<a id="aur-rpc-2026-12-07"></a>
### AUR RPC v5 info for the pieces Arch lacks

Url
: https://aur.archlinux.org/rpc/v5/info

Year
: 2026

By
: Arch User Repository

Takes
: mcp-language-server 0.1.1 (unpatched) and checkmake 0.3.2 in the AUR; nil, dts-lsp, kconfig-lsp not found
