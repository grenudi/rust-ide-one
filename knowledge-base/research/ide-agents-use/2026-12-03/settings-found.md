# Where the plugin is enabled, 2026-12-03

- `~/.claude/settings.json`: enabledPlugins = ideal-agent@ideal-agent only.
- `~/.claude/plugins/cache`: ideal-agent only; installed_plugins.json lists ideal-agent only (scope user).
- `.claude/settings.json` naming rust-ide-one: grenudi/ideal-agent, grenudi/rust-ide-one, linux-phone-oco/lab-tools (find under ~/Projects to depth 4; other repositories have none).
- Decision 2026-12-03-plugin-enabled-per-rust-repository asked five more owners by message: ideal-knowledge-base, git-rhizoid, tad-engine are not yet in the list.
- This research session started in /home/mll (primary working directory) and has no `rust` MCP server and no rust-analyzer LSP lines.
- `rust-ide-zed --help` (Zed 1.30.2): -n/--new, -a/--add, -e/--existing, -w/--wait, path:line:column.
- ACP PR 2154 (agentclientprotocol): 'docs(rfd): propose LSP proxy methods', OPEN, 1 comment, updated 2026-11-18.
