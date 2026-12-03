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
: answered

Answer
: Yes (his turn, 2026-12-03: '1 yes 2 yes'): a weekly user systemd timer on the lab may open a pin-move branch by itself; it lands only when the proofs pass. Item rust-ide-pin-timer.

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
: answered

Answer
: He sees an agent's edit after it happens, marked by Zed's own git gutter (a yellow strip on the changed lines showing what was there before; witness 2026-12-03, research rust-ide-window-behind-and-witness); the rename of 4 occurrences in src/scale.rs was too fast to catch the moment. Zed reloads files changed on disk. Whether he can catch an edit live is not asked: he said it is ok.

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
: answered

Answer
: Changed by him after hearing what trust_all_worktrees allows (2026-12-03): no trust-all; his own opening keeps Zed's popup, and an agent trusts only the one folder it works in, itself, so no popup blocks it. Item rust-ide-agent-trust.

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


<a id="which-sizes-are-right"></a>
### which-sizes-are-right

Asks
: Which text size is right for the author on the lab monitor, and from what distance does he work?

About
: ide-scale

For
: author

Settle
: Try buffer 16, 17, 18 px and UI 17, 18 px once on the lab monitor with rust-ide-zed; say which; the rule is then fitted (item rust-ide-scale-rule)

State
: open

Opened
: 2026-12-03


<a id="which-font"></a>
### which-font

Asks
: Lilex, Iosevka or JetBrains Mono?

About
: ide-fonts

For
: author

Settle
: A side-by-side of Lilex, Iosevka and JetBrains Mono in his Zed; he picks (item rust-ide-font-default)

State
: open

Opened
: 2026-12-03


<a id="enable-plugin-for-all"></a>
### enable-plugin-for-all

Asks
: May the plugin be enabled in his own settings for every session once an unused bridge costs almost nothing?

About
: ide-agents-use

For
: author

Settle
: After the lazy front is built and its memory measured: his word on enabling the plugin in ~/.claude/settings.json (item rust-ide-enable-for-every-session)

State
: open

Opened
: 2026-12-03


<a id="window-on-request"></a>
### window-on-request

Asks
: Should agents open Zed windows by default, or only when he asks?

About
: ide-agents-use

For
: author

Settle
: Agree that agents open a file in his existing window only when he asks to see it; one witnessed try of rust-ide-zed -e path:line from an agent's shell (item rust-ide-show-in-the-ide)

State
: open

Opened
: 2026-12-03


<a id="sql-duckdb-server"></a>
### sql-duckdb-server

Asks
: Does any free server understand the DuckDB dialect of our records/ and queries/?

About
: ide-languages

For
: research

Settle
: Run sqruff (and postgres-language-server) on three of the base's queries/ files in a scratch folder; record what each marks wrongly

State
: open

Opened
: 2026-12-03


<a id="zed-extension-ids"></a>
### zed-extension-ids

Asks
: What are the exact Zed extension ids and do they run the pinned servers without downloading their own?

About
: ide-languages

For
: build

Settle
: Read the extension ids (toml, tombi, make, nix, ...) from Zed's registry when writing auto_install_extensions

State
: open

Opened
: 2026-12-03


<a id="ide-threads-in-his-zed"></a>
### ide-threads-in-his-zed

Asks
: Should agents' project windows and threads live in your own Zed (one process: they appear in your window list and threads sidebar), rather than a second Zed of their own?

About
: ide-threads

For
: author

Settle
: Your word. The design assumes yes ('one home'); a second Zed would cost a Zed and a rust-analyzer per project again.

State
: answered

Answer
: Default until he says otherwise (decision 2026-12-03-threads-design-accepted-with-defaults): yes, his own Zed; agents' windows never take his focus.

Opened
: 2026-12-03


<a id="ide-threads-idle-limit"></a>
### ide-threads-idle-limit

Asks
: How long should a project's warm window stay after its last hold ends - 20 minutes, as for bridges?

About
: ide-threads

For
: author

Settle
: Your word; the broker's setting, measured by the patrol afterwards.

State
: answered

Answer
: Default until he says otherwise (decision 2026-12-03-threads-design-accepted-with-defaults): 20 minutes.

Opened
: 2026-12-03


<a id="ide-threads-who-is-a-thread"></a>
### ide-threads-who-is-a-thread

Asks
: Builders, programmers and code keepers become threads; the Top, coordinators, research, patrol, stewards and hardware keepers stay desktop sessions - is that the line you want?

About
: ide-threads

For
: author

Settle
: Your word.

State
: answered

Answer
: Default until he says otherwise (decision 2026-12-03-threads-design-accepted-with-defaults): builders, programmers and code keepers are threads; the rest stay desktop sessions.

Opened
: 2026-12-03


<a id="ide-threads-adapter-settings"></a>
### ide-threads-adapter-settings

Asks
: Does claude-agent-acp load the user's settings, plugins and hooks (ideal-agent's start and guard), skills and subagents, and what permission modes and session id does a thread have?

About
: ide-threads

For
: build

Settle
: One thread in stock Zed 1.30.2 in a throwaway folder (backlog ide-threads-adapter-loads-our-start).

State
: answered

Answer
: Yes (research ide-threads-signed-in-checks): user, project and local settings load - both plugins, skills, ideal-agent's start and guard; modes default, acceptEdits, plan, auto, bypassPermissions; CLAUDE_CODE_SESSION_ID is the thread's own id in its commands.

Opened
: 2026-12-03


<a id="ide-threads-resume"></a>
### ide-threads-resume

Asks
: Can a thread be continued after a usage limit, and loaded again after Zed restarts?

About
: ide-threads

For
: build

Settle
: In the same try: stop a thread, restart Zed, reopen it from history and send 'continue'.

State
: answered

Answer
: Yes at the agent (research ide-threads-signed-in-checks): a fresh adapter process loads the session, replays it and continues; Zed's own reopening after a restart not watched.

Opened
: 2026-12-03


<a id="ide-threads-memory"></a>
### ide-threads-memory

Asks
: What does a warm project hold in memory - Zed's window, its rust-analyzer and each thread's adapter and Claude process - with one, two and four threads?

About
: ide-threads

For
: build

Settle
: The pilot, read by the broker's status (backlog ide-threads-pilot).

State
: open

Opened
: 2026-12-03


<a id="ide-threads-waking"></a>
### ide-threads-waking

Asks
: Is there a lighter way than the waker's round for a desktop coordinator to learn that a thread finished - a command Zed runs when a thread stops?

About
: ide-threads

For
: research

Settle
: Read Zed's notify_when_agent_waiting code path; if none, a hook in topic 3.

State
: answered

Answer
: A thread messages its starter (decision 2026-12-03-threads-are-peers-and-run-unasked); the waker's round over --threads is only the fallback.

Opened
: 2026-12-03


<a id="ide-threads-messaging"></a>
### ide-threads-messaging

Asks
: A thread appears in the desktop sessions' peer list: can a coordinator message a thread, and can a thread send its report back with SendMessage, instead of a report file?

About
: ide-threads

For
: build

Settle
: Once a thread is signed in: one message each way between a throwaway thread and a throwaway desktop session.

State
: answered

Answer
: Yes both ways when the permission modes match (research ide-threads-signed-in-checks); held and expired when they differ. Decision 2026-12-03-threads-are-peers-and-run-unasked.

Opened
: 2026-12-03


<a id="ide-threads-author-settings-lost"></a>
### ide-threads-author-settings-lost

Asks
: rust-ide-zed rewrites Zed's settings at each launch, so a change you make inside Zed (a theme, a font, an agent) is lost at the next launch unless it is declared in the composition - should the launcher warn you of what it drops, or keep your own changes in a layer of their own?

About
: ide-threads

For
: author

Settle
: Your word; either is a small launcher change for the builder.

State
: answered

Answer
: B, then VS Code's shape (the author's words, 2026-12-03): the composition writes Zed's global layer, his settings.json is his and overrides per key (decision 2026-12-03-one-owner-per-zed-setting).

Opened
: 2026-12-03


<a id="kernel-extension-shipping"></a>
### kernel-extension-shipping

Asks
: How does the composition ship a Zed extension of its own with no store entry (extensions are installed by id)? Is a dev extension placed in Zed's data folder read at start?

About
: ide-kernel-tools

For
: build

Settle
: the spike that opens item kernel-zed-adapter: place a one-line extension, start Zed, see the server named

State
: open

Opened
: 2026-12-03


<a id="kernel-unbuilt-files"></a>
### kernel-unbuilt-files

Asks
: How many of the files the walleye topics change have no compile entry, so clangd guesses their flags? Is a ctags fallback worth it?

About
: ide-kernel-tools

For
: research

Settle
: item kernel-unbuilt-files-count: git diff --name-only over each topic against the database's files

State
: open

Opened
: 2026-12-03


<a id="kernel-sparse-llvm"></a>
### kernel-sparse-llvm

Asks
: Does sparse 0.6.4 run on this tree's LLVM=1 flags without drowning in unknown-option noise, and does make C=2 FILE.o check without recompiling?

About
: ide-kernel-tools

For
: research

Settle
: item kernel-sparse-measured: one file of drivers/clk/qcom on the built tree

State
: open

Opened
: 2026-12-03


<a id="kernel-trailers"></a>
### kernel-trailers

Asks
: On kernel topics that go upstream, may the gate require 'Assisted-by: Claude tools-that-ran' in place of our Co-Authored-By trailer, and no Signed-off-by from an agent?

About
: ide-kernel-tools

For
: author

Settle
: his yes or no

State
: answered

Answer
: Yes (the author, 2026-12-03: 'yes, obviously'): follow the kernel's coding-assistants rule. Carried by decision 2026-12-03-kernel-trailers-assisted-by.

Opened
: 2026-12-03


<a id="kernel-sashiko"></a>
### kernel-sashiko

Asks
: Should Sashiko be an optional step of the gate?

About
: ide-kernel-tools

For
: author

Settle
: his choice

State
: answered

Answer
: A trial, if it is free (the author, 2026-12-03). The tool is free (Apache-2.0, cargo install); its model calls are not, and the code goes to the provider named in its settings (Gemini by default = Google). One trial step filed: kernel-sashiko-trial; research sashiko-free-and-where-it-sends.

Opened
: 2026-12-03


<a id="kernel-pack-name"></a>
### kernel-pack-name

Asks
: What is the kernel pack called? Recommended: 'kernel' (the kernel pack). Alternatives kernel-one, linux-kernel-ide-one, kdev

About
: ide-kernel-tools

For
: author

Settle
: The author's call, with the words weighed (research kernel-pack-prior-art). THE KIND OF THING: 'pack' - VS Code's extension pack and profile, Emacs' layer and module: a declared, switchable bundle of one domain's tools; free in this base. Rejected: layer (Zed's settings layers, lab-tools' layer), profile (Zed's and VS Code's saved settings), module (kernel and Rust), plugin and extension (the Claude plugin and Zed's extension, which a pack is not), console (the lab's serial console), bundle, kit, perspective (vague or jargon). THE KERNEL ONE: recommended 'kernel' - the kernel pack, `packs/kernel/`, `rust-ide-check list --pack kernel`: the plain word, one meaning, names what it serves. Alternatives: 'kernel-one' (follows the '-one' family but says 'a whole composition', which it is not); 'linux-kernel-ide-one' (the author's first try: three words that repeat the composition's own, and 'linux-kernel' names a project); 'kdev' (a made-up word). Say which, or another.

State
: open

Opened
: 2026-12-03


<a id="composition-name-later"></a>
### composition-name-later

Asks
: rust-ide-one now serves Rust, Nix, TOML, C, devicetree and Kconfig: should the composition be renamed, and to what - later, once packs exist?

About
: ide-kernel-tools

For
: author

Settle
: Not now: the binaries (rust-ide-zed, rust-ide-compdb, rust-ide-check ...), the plugin id (rust-ide-one:rust, the tool names agents see), the repository, the flake and every record carry the name, and a rename is one mechanical change worth doing once, after the pack layout exists. When it is done, recommended 'dev-one' (the one composed developer environment; short; no domain in it). Alternatives: 'bench-one' (a workbench), 'kernel-ide-one' (rejected: a domain in the name of a whole that serves Rust, Nix, TOML and C), 'ide-one' (rejected: one letter from 'idea-one', his new direction, and easy to mistype), 'code-one' (Microsoft's word). He decides when; until then 'rust-ide-one' stays, and the pack lives in it.

State
: open

Opened
: 2026-12-03
