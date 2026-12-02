<!-- Generated from data/ by tad. Do not edit by hand. -->

# Session Log

<a id="2026-12-02-rust-ide-research"></a>
### Research: one Rust IDE for agents and the author

Entry date
: 2026-12-02

Done
: Counted how agents write Rust (400 transcripts), read the landscape (Zed, ACP, Claude Code's LSP tool, bridges, VS Code, presence), fetched rust-analyzer without root from lab-tools' nix pin, measured one osfact rename by text and through rust-analyzer with the same model, decided Zed as the base with agents through a declared bridge, landed tests/ide_rename.rs (ignored until the composition) and eight backlog rows; the author's words in marshall-oco/conversation #11.

Considered
: Running the pair as headless claude -p with an MCP config: refused, the app's CLI has no login of its own, so two subagents ran it with a one-off command over the bridge.

Rejected
: Landing the measurement glue (shell logic, practice 21); a Zed install by an agent (needs the Top).

About
: composition
