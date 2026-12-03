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
