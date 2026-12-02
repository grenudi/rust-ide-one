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
