# The design's thin points, read from their sources (2026-12-03)

A read-only researcher's report for the design research `rust-ide-design-after-ways`: each answer with where it was
read. Nothing was changed anywhere. The finding is the research row; this is its material.

## 1. rust-analyzer's settings (tag 2026-11-23, commit 37721d1 - the build nixpkgs carries)

- Client settings come from initializationOptions (session.rs:106). On workspace/didChangeConfiguration it ignores
  the payload, asks workspace/configuration for section rust-analyzer, and replaces the client settings with the
  reply (handlers/notification.rs:228-260).
- The user file: `<dirs::config_dir()>/rust-analyzer/rust-analyzer.toml` - on Linux `$XDG_CONFIG_HOME/rust-analyzer/`,
  or `~/.config/rust-analyzer/` (config.rs:1189-1196, global_state.rs:455). Workspace files: `<root>/rust-analyzer.toml`,
  one per crate source root possible.
- Precedence (config_data! getters, config.rs:3320-3440): local and workspace options - the nearest
  rust-analyzer.toml, then client, then user file, then default; global options - client, then user file, then
  default (a workspace file cannot set them); client options - client only.
- No flag gates rust-analyzer.toml; the book still says many options are not supported yet.
- The effective configuration cannot be asked: the CLI has only --print-config-schema; analyzerStatus reports
  workspaces, not settings. The documented way is RA_LOG=rust_analyzer=info and reading the log (text).
- The user config dir moves with XDG_CONFIG_HOME (the dirs crate). `__TEST_RA_USER_CONFIG_DIR` exists, test-named.
- Confidence: high (source read).

## 2. isaacphi/mcp-language-server (v0.1.1 46e2950, 2025-05-16; main e439584, 2025-06-03)

- Sends a fixed gopls codelens map as initializationOptions to every server (internal/lsp/client.go:180); answers
  workspace/configuration with [{}]; never sends didChangeConfiguration. Issue #41 (rust-analyzer settings) open.
- Does not exit on stdin EOF: mcp-go v0.25.0's ServeStdio returns, main blocks on a channel closed only by
  SIGINT/SIGTERM or re-parenting to PID 1. Open PR #140 fixes it; #150 and issue #149: orphaned servers, leaked fds.
- Open PR #141: rename_symbol plans against stale buffers and can silently corrupt files edited on disk after
  they were opened.
- Tools: edit_file, definition, references, diagnostics, hover, rename_symbol.
- Unmaintained in practice: last release 2025-05-16, last commit 2025-06-03, 69 open issues and PRs (34 PRs,
  the newest 2026-09).

## 3. Other bridges

- oraios/serena v2.1.0 (2026-10-19, active): rename, references, implementations, diagnostics, safe delete;
  rust-analyzer via rustup or ls_path; its own initializationOptions; GPL-3.0-or-later app, Python; not in
  nixpkgs at our pin. Lifecycle not read.
- zeenix/rust-analyzer-mcp v0.4.0 (2026-08-22, pushed 2026-10-30; Rust, MIT; not in nixpkgs): --config key=value;
  rename returns edits and changes no file; refuses while rust-analyzer loads; diagnostics, workspace
  diagnostics. README only (commit 6b0e839) - medium confidence.
- Smaller: os-tack/fcp-rust (MIT, applies renames), dexwritescode/rust-mcp (stale since 2025-07), qkal/rustmcp
  (rename preview only) - low confidence.
- Claude Code's LSP tool: lspServers in plugin.json or .lsp.json (command, args, env, initializationOptions,
  settings via didChangeConfiguration, startupTimeout, restartOnCrash, ...). Read-only: definition, references,
  hover, symbols, implementations, call hierarchy, diagnostics after edits; no rename.

## 4. Claude Code plugin .mcp.json

- ${CLAUDE_PLUGIN_ROOT}, ${CLAUDE_PLUGIN_DATA}, ${CLAUDE_PROJECT_DIR} expand in a stdio server's command, args,
  env, and are exported to it; ${VAR} and ${VAR:-default} expand from the environment.
- A stdio server's working directory: not documented (servers are told to use CLAUDE_PROJECT_DIR).
- MCP_TIMEOUT: start timeout, 30000 ms by default (set when launching claude); MCP_TOOL_TIMEOUT; a per-server
  timeout field; stdio idle timeout 30 min.

## 5. Zed remote development (Zed v1.31.0, 2026-12-02)

- The host binary is ~/.zed_server/zed-remote-server-<channel>-<version>; the docs: the version must exactly
  match Zed's. The code only checks `<bin> version` exits 0 (crates/remote/src/transport/ssh.rs:1018-1080), so a
  self-built server of the same tag under that name is accepted; no further handshake found.
- upload_binary_over_ssh: the client downloads and uploads. ZED_BUILD_REMOTE_SERVER only in debug builds.
  No path setting.
- lsp.rust-analyzer.binary.path resolves on the host; the client forwards its user settings, the host's
  ~/.config/zed/settings.json is merged after and wins (settings_store.rs:1408); project .zed/settings.json
  applies subject to worktree trust.

## 6. Zed and agents

- ACP PR #2154 (lsp/servers, lsp/request): open draft RFD, last updated 2026-11-18, no reviews; its Zed patch
  only on a fork. #1292 closed 2026-10-12; Zed PR #45685 closed unmerged 2026-02-05.
- claude-agent-acp v0.114.0 (2026-12-01): no lsp/* calls. Claude Code in Zed cannot reach Zed's language servers.

## Not known yet

- How rust-analyzer 2026-11-23 treats unknown initializationOptions keys (the gopls map).
- A stdio MCP server's working directory under a plugin.
- Serena's process lifecycle.
- Whether .zed/settings.json can set binary.path on an untrusted worktree.
