<!-- Generated from data/ by tad. Do not edit by hand. -->

# Questions

<a id="author-machine"></a>
### author-machine

Asks
: Which machine and system will your Zed run on, and may it auto-update?

About
: zed

For
: author

Settle
: One line from you; an auto-updating client fetches a new lab server at each update (decision 2026-12-03-zed-server-follows-the-client), which is fine until the rhizcut.

State
: answered

Answer
: The same lab machine this work runs on: he uses Zed here directly today (his turn 2026-12-03). Remote development stays part of the design over SSH, a VPN or any network (his next turn): his window on another machine, not installed now. Auto-update: local Zed updates only with the pin.

Opened
: 2026-12-03


<a id="memory-budget"></a>
### memory-budget

Asks
: How many agents may hold a bridge at once on the lab?

About
: bridge

For
: author

Settle
: At 1.6-1.7 GB each (2026-12-02), eight would take about 14 GB of the lab's 31 GB beside the lanes' builds; a number from you, or from the lab's keeper with your word, becomes the budget orchestration counts against.

State
: answered

Answer
: No fixed cap: 'about bridges we'll see on practise' (his turn 2026-12-03). The composition records each bridge's memory when it runs (limit bridge-memory, proof bridge-memory) so a budget can come from data.

Opened
: 2026-12-03


<a id="pin-move-timer"></a>
### pin-move-timer

Asks
: May a weekly timer on the lab open a pin-move branch by itself?

About
: pin-move

For
: author

Settle
: Yes or no; without it the builder moves the pin by hand when a proof or a release asks.

State
: open

Opened
: 2026-12-03


<a id="ra-toml-options"></a>
### ra-toml-options

Asks
: Which of the settings we want does rust-analyzer.toml support, at the pinned rust-analyzer?

About
: ra-settings

For
: build

Settle
: The first proof (one-settings) per option: each that shows no effect through the file is recorded, and only those are rendered as client options.

State
: answered

Answer
: check.command is read from the user file and takes effect (clippy lints through three clients, 2026-12-03, research rust-ide-repository-built); rust-analyzer still warns 'invalid config value: check/command: unexpected field' at start. Other options: asked as each is needed.

Opened
: 2026-12-03


<a id="zed-sends-options"></a>
### zed-sends-options

Asks
: Does Zed send rust-analyzer options of its own that would beat the user file?

About
: zed

For
: build

Settle
: Start Zed against the wrapper with RA_LOG=info once and read what initialize carried - a one-time look, not a check.

State
: open

Opened
: 2026-12-03


<a id="gopls-keys"></a>
### gopls-keys

Asks
: Does rust-analyzer ignore the gopls codelens options mcp-language-server sends it?

About
: bridge

For
: build

Settle
: Same one-time look at initialize through the bridge; proof one-settings shows whether settings still hold.

State
: open

Opened
: 2026-12-03


<a id="lsp-tool-run"></a>
### lsp-tool-run

Asks
: Does Claude Code's LSP tool work against the composition, and does it take an MCP-less reading load off the bridge?

About
: claude-lsp-tool

For
: build

Settle
: Run it once in an agent session with the plugin installed: references and diagnostics after an edit.

State
: open

Opened
: 2026-12-03


<a id="toolchain-skew"></a>
### toolchain-skew

Asks
: Does the pinned rust-analyzer work with each project's own toolchain (proc-macro server, std sources)?

About
: toolchain

For
: build

Settle
: Run proof ide-rename on lab-tools, osfact and ideal-agent, each with its own toolchain.

State
: open

Opened
: 2026-12-03


<a id="memory-at-n"></a>
### memory-at-n

Asks
: What do several bridges at once cost - memory and the lanes' build times?

About
: bridge

For
: build

Settle
: Start four bridges on four worktrees, measure their sum and one lane build beside them; record as the limits row's known value with its day.

State
: open

Opened
: 2026-12-03


<a id="target-dir-ends"></a>
### target-dir-ends

Asks
: Whose step removes a worktree's build folder when the worktree goes?

About
: target-dir

For
: research

Settle
: Ask ideal-agent's owner whether its worktree removal (after land) can remove the folder the build home declares for that worktree.

State
: open

Opened
: 2026-12-03


<a id="live-view"></a>
### live-view

Asks
: Can the author watch an agent's edits appear live in Zed when the agent writes files on the lab?

About
: author

For
: research

Settle
: Measured with the lab install: proof author-sees-edit. If Zed shows changed files only on focus, the gap goes to rust-ide-presence-later.

State
: open

Opened
: 2026-12-03


<a id="zed-trust"></a>
### zed-trust

Asks
: Does the author want folders trusted without asking (session.trust_all_worktrees)?

About
: zed

For
: author

Settle
: Zed waits for trust before starting rust-analyzer in a folder; one yes or no from him

State
: open

Opened
: 2026-12-03


<a id="zed-gpu"></a>
### zed-gpu

Asks
: Can Zed use the lab's NVIDIA GPU instead of software Vulkan?

About
: zed

For
: build

Settle
: Yes: the host's userspace through a folder of symlinks plus nix's libglvnd and X11 libs (research rust-ide-zed-gpu-measured)

State
: answered

Answer
: Yes, 2026-12-03: Zed selects the GTX 1080 (its own log); LD_LIBRARY_PATH reaches what Zed starts - terminals and cargo are not checked

Opened
: 2026-12-03
