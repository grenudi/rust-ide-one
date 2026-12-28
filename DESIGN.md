# rust-ide-one: the design

*For the author's review; nothing is built from it yet. Every line below is made from the rows of this repository's knowledge base by one named query (`tad q design`); to change the document, change the rows.*

**In short.** rust-ide-one is one composed Rust IDE: Zed as the author's window, rust-analyzer as the one engine, and a bridge so that agents rename, find references and read errors by asking rust-analyzer instead of searching text. Everything in it is declared once in grenudi/rust-ide-one and built by nix as an ordinary user. This design is the composition's parts, each answering the same questions - which one, what, where, who answers, how to ask, where from, why, still true and who ends it, who may change it, how we know - with every answer coming from its owner and the stage that knows it, every limit with an owner, every figure with its day and source. Where nobody can answer yet, it says not known yet, and that is the work.

**The world before our case.** Every programmer's editor today does two jobs: it shows text, and it asks a language server - a separate program that has read the whole project and knows which name is which - where a function is used, what type a value has, how to rename a thing safely. The language-server protocol made that a shared part: one server per language, any editor as its client. Coding agents arrived after that settlement and mostly did not join it. An agent sees a project as files and searches them as text, the way a person with only a text viewer would: it greps for a name and edits each hit. That is usually right, and wrong exactly where it matters - where two things share a name, where a word appears in a comment or a string, where a rename must reach every use and no other. The program that knows the difference is already running in the editor beside it.

**Our case.** Here, the author writes Rust in an editor and several agents write Rust on the same projects, on one shared lab machine. Measured on 2026-12-02: renaming a method by text found 20 hits in 6 files where rust-analyzer, Rust's language server, found the 4 real uses in 2. The agents were working around a model that already existed. And the first design draft of the fix had the same habits our three weeks of pains came from: versions and paths typed into prose, a process nobody ended, a figure with no day.

*For example.* A shop keeps its price list in one place: the till, the shelf label and the website all read the same list. When the price changes, it changes once and everyone sees it. If instead each clerk wrote prices on labels by hand, they would drift, and a customer would be charged one price and shown another. Our composition is that shop: the version of rust-analyzer, its settings and where it is installed are each written once and read by Zed and by every agent - never copied into a label of their own.

## The composition at a glance

Fourteen parts, each a row. The author works in Zed on his own machine; Zed runs rust-analyzer on the lab, where the code is. Each agent's session loads one plugin, which starts a bridge for that session's worktree and lets Claude Code's own LSP tool read through the same rust-analyzer. Every rust-analyzer started anywhere is the one the flake built and installed, reading one settings file.

```mermaid
flowchart LR
  rust_analyzer(["rust-analyzer, the engine"])
  ra_settings["rust-analyzer's settings"]
  flake["The flake (pins and builds)"]
  built_composition[("The built composition on a machine")]
  bridge(["The agent bridge"])
  plugin["The Claude Code plugin"]
  claude_lsp_tool(["Claude Code's LSP tool"])
  agent_session(("An agent's session"))
  target_dir[("A worktree's build folder")]
  toolchain["The Rust toolchain"]
  zed(["Zed, the author's window"])
  zed_remote_server(["Zed's remote server on the lab"])
  author(("The author"))
  pin_move["A pin move"]
  agent_session -- "asks over MCP; its end ends it" --> bridge
  agent_session -- "asks" --> claude_lsp_tool
  agent_session -- "loads" --> plugin
  author -- "works in" --> zed
  bridge -- "starts and speaks LSP to" --> rust_analyzer
  built_composition -- "holds the binary of" --> bridge
  built_composition -- "holds the binary of" --> rust_analyzer
  claude_lsp_tool -- "starts and speaks LSP to" --> rust_analyzer
  flake -- "is built into, by nix build into the gc root" --> built_composition
  pin_move -- "changes flake.lock of" --> flake
  plugin -- "starts, through its launcher, from the built composition" --> bridge
  plugin -- "declares rust-analyzer for, in lspServers" --> claude_lsp_tool
  rust_analyzer -- "reads" --> ra_settings
  rust_analyzer -- "builds checks into" --> target_dir
  rust_analyzer -- "runs cargo check and expands macros with" --> toolchain
  zed -- "opens the lab project through" --> zed_remote_server
  zed_remote_server -- "starts and speaks LSP to" --> rust_analyzer
```

*Round: a person or an agent. Rounded: a running process. Cylinder: a place. Box: a thing at rest or arriving.*

## The decisions

**A window a run opens is a new one, recorded under its run and closed by it: rust-ide-zed --close-mine, through the desktop adapter** (`2026-12-03-a-runs-window-is-its-own`)

<details><summary>the decision, why, and what was rejected</summary>

A window a run opens is its own and is closed by its own run. rust-ide-zed, when its caller has an owner (the session id the harness puts in CLAUDE_CODE_SESSION_ID), opens the window with Zed's --new (never the folder added to a window already open, never the author's window reused), and the desktop adapter reports the window that appears: owner, the path opened, the window's id. The adapter is the one behind the declared interface (settings/desktop.json: kwin-windows for KDE; the KWin script reports through the user's journal). The launcher keeps the record in ~/.local/state/rust-ide-one/windows.json. rust-ide-zed --close-mine closes the caller's windows through the adapter and no others, and says how many of other runs it left; rust-ide-zed --windows lists the windows runs left open, for the patrol. The author's own opening has no owner and is never recorded or closed. The rust-ide skill tells agents to close their windows when done and at the end of the run.

*Why.* The author: windows of agents must be closed by the run that opened them (practice 48: a run that starts a thing ends it or hands it on by name); the Top coordinator relayed it with the design (owner, record, --close-mine through the adapter, tests that close their own windows). Measured 2026-12-03 by hand on the lab: two runs opened two windows behind the author's, --windows listed each with its owner, a stranger's --close-mine closed none and said 2 were left alone, each run closed only its own. Found on the way: without --new, a second launch into a running Zed took over the first window (one window, caption of the second folder), so the first run's window was swallowed.

*Rejected.* One Zed instance per owner (its own data folder, ended by killing it): costs a Zed's memory for each run and a trust database that does not exist before an instance's first start, so --trust cannot precede it. Matching windows by pid: every window of one Zed instance has the same pid. Matching by window caption: two runs can open the same folder, and a caption is only a name. Keeping the record only in the journal: it rotates; the launcher merges what it reads into its own file at each call. Closing by Zed's own quit: ends the author's windows too.

</details>

**No trust-all: the author keeps Zed's popup; an agent records trust for the one folder it works in (rust-ide-zed --trust FOLDER)** (`2026-12-03-agent-trusts-only-its-folder`)

<details><summary>the decision, why, and what was rejected</summary>

The author's rule (2026-12-03, after hearing what trust_all_worktrees allows): no trust-all. His own opening of a folder keeps Zed's popup. An agent trusts only the folder it works in, itself, so no popup waits for it: `rust-ide-zed --trust FOLDER` records that one folder as a row in Zed's own database (trusted_worktrees, the row Zed writes when he clicks Trust), before Zed starts. Never a parent, never all folders; a folder already recorded is not recorded twice; his own rows stay. It cannot reach a Zed instance already running (Zed reads the table when it opens a project), and the first start in a data folder has no database yet, so that one folder asks.

*Why.* The author (2026-12-03): 'i think then a popup is better. i just dont want to see the popup when an agent spawns and uses ide, so the agent will trust it by themselves instead of being blocked by the user clicking'. Measured: research rust-ide-zed-trust-measured.

*Rejected.* session.trust_all_worktrees in the shipped settings: it trusts every folder, which is what he rejected. Trusting a parent folder (/home or the worktree home): it covers other agents' and his own unrelated folders. A bypass that edits Zed's settings per run: the table is Zed's own record and the same row his click writes.

</details>

**An agent's Zed window opens behind the window he works in: the focus guard raises his window after giving it the focus** (`2026-12-03-agent-window-behind`)

<details><summary>the decision, why, and what was rejected</summary>

The focus guard also keeps the new window behind the one he works in: after giving the focus back it raises that window (workspace.raiseWindow), so the new window stays visible and mapped but below it. Lowering the new window (keep-below toggled, or slotWindowLower while it is active) was tried and did not take. Same adapter, same FocusAdapter interface, the same one-shot script; nothing new is hardcoded in the launcher.

*Why.* The author's own look (2026-12-03): the window 'stayed top visible window on top of already opened one'. Measured by the stacking order (research rust-ide-window-behind-and-witness).

*Rejected.* keepBelow toggled on the new window and slotWindowLower on it: measured, the window stayed above. Minimizing the new window or putting it on another desktop: he wants it visible, only not in front.

</details>

**One broker owns every bridge on the machine: shared per project, one machine-wide memory budget, idle-longest ended first, measured for the patrol** (`2026-12-03-bridges-have-one-owner`)

<details><summary>the decision, why, and what was rejected</summary>

Every bridge on the machine has one owner: the broker (rust-ide-broker), one per user, started by the first front that needs it and in no session's group. Sessions' fronts no longer start bridges; they route a tool call (by file kind and project, from the language table) and ask the broker, which starts one bridge per (project, server) and shares it with every session that asks for the same. One machine-wide budget (RUST_IDE_BROKER_MEMORY_MIB, 8192 MiB by default - the lab keeper's number to set, with the author's word) is counted by what each bridge holds (proportional set size) and, while a bridge loads (120 s), at least its declared estimate; to start one that does not fit, the idle bridge idle longest is ended first, never one in use, and with nothing idle to end the asker is told in words that the budget is used. A bridge ends after 20 idle minutes (RUST_IDE_BROKER_IDLE_SECONDS); a bridge outlives the session that asked for it until then; the broker ends after 300 s with no bridge and nobody asking. The measure is the patrol's: the memory log (a line per start, stop and the 20 s mark, with the server) and bridges.json (the budget, what is used and each bridge, every 5 s) and `rust-ide-broker --status`. The front keeps no pool, no idle timer and no per-session cap.

*Why.* The author, 2026-12-03: 'linux terminated claude because of memmory shortage. that what we are working on right now really shows to be essensial.' Evidence: systemd-oomd killed the whole Claude app cgroup at RAM and swap both over 90 percent (research rust-ide-memory-kill-and-broker). Practice 48: every limit has an owner and an end. Before this, each session's front could start up to 4 bridges of about 2 GB, so the limit was per session and the sum across sessions was nobody's.

*Rejected.* A per-session cap (the front's own 4): a limit per session, so N sessions hold N times it. A shared rust-analyzer started by whichever session came first, owned by it: it would end with that session and take the others' answers with it. A systemd user service for the broker: a standing unit to install and keep, for what a socket and an on-demand start do; its lifetime is the work's. Killing idle bridges by a timer outside the owner: a measure acting for an owner nobody named. Counting bridges instead of memory: a rust-analyzer on lab-tools and a nil hold very different amounts.

</details>

**C, devicetree and Kconfig are kinds of the language table, served lazily by clangd, dts-lsp and kconfig-lsp; the compilation database comes from kbuild's records through rust-ide-compdb** (`2026-12-03-c-devicetree-kconfig-served`)

<details><summary>the decision, why, and what was rejected</summary>

settings/languages.json gains kinds c (.c .h, clangd, Zed built in), dts (.dts .dtsi .dtso, dts-lsp, Zed extension devicetree) and kconfig (names Kconfig and Kconfig.*, kconfig-lsp, Zed extension kconfig, agents only: Zed has no way to attach it). Each server is a wrapper the front starts only when a file of its kind is touched, one per project under the broker. A call that names a symbol and no file follows the last bridge of any kind. rust-ide-compdb --objtree O --write FILE writes the database from the .cmd records of the build in O (the kernel build tooling runs it after a build and puts the file in the source worktree's root). clangd declares 1000 MiB (measured 586 MiB peak on a 275-compile subset).

*Why.* The author (2026-12-03): agents' work often deals with C, and relying on grep and sed in kernel files would be silly. The kernel's own records of the build are the exact config built.

*Rejected.* bear around the kernel build: rebuilds everything under it. gen_compile_commands.py: Python (practice 21). dts-lsp from kylebonnici: not packaged, npm unpublished: follow-up. A Kconfig-in-Zed server: no extension registers one (rung 2/3 work, not needed).

</details>

**One owner per fact: flake.lock for versions, a declarer per place, build at install and run from it, one rust-analyzer.toml read as its user file, no client options** (`2026-12-03-every-answer-from-its-owner`)

<details><summary>the decision, why, and what was rejected</summary>

Every fact of the composition has one owner, is asked of it in the shape it declares, and is answered by the stage that knows it.



VERSIONS: flake.lock is the one owner of every version in the composition (rust-analyzer, the bridge, later Zed). It is asked - nix flake metadata --json for the pin, nix eval --json .#packages.SYSTEM.NAME.version for a part, the binary's own --version for what is running - and no row, README, brief, plugin.json or settings file writes a version down.



PLACES (one-research F4): every place has one declarer, and launchers and checks ask it. The built composition's gc root: the flake's install app declares it once. The worktree: Claude Code's CLAUDE_PROJECT_DIR. A worktree's build folder: ideal-agent's build home (AGENT_BUILD), per worktree. rust-analyzer's settings: a store path the flake builds. The lab's Zed host settings: written by the install app.



STAGES (one-research F7): the composition is built at install (the install app: nix build into the gc root) and only run from what is installed; a session's start never builds (Claude Code's MCP start timeout is 30 s). A check asks the stage it speaks of: what a session runs is asked of the binary in the gc root, not of flake.lock; whether the lab runs main's pin is asked by comparing the gc root's derivation with main's flake.



SETTINGS: one file, settings/rust-analyzer.toml, built into a directory the composition owns. The flake's rust-analyzer is a wrapper that sets XDG_CONFIG_HOME to that directory for rust-analyzer alone, so the file is rust-analyzer's user settings whoever starts it. Every client - Zed through lsp.rust-analyzer.binary.path, the bridge, Claude Code's LSP tool through lspServers - starts that wrapper and sends no options of its own (a client's global options would beat the file). A check refuses rust-analyzer options in Zed's settings and in lspServers. The proof asks behaviour, not a log: a setting with a visible effect (check.command = clippy) shows a clippy lint through each client (proof one-settings). An option the TOML file does not support yet is recorded as found (question ra-toml-options), and only for such options the flake renders client options from the same file.



DECLARED SHAPES (one-research F2): the bridge's tools are what MCP tools/list answers, never listed in our text; the composition gets a row in ideal-agent's tools table saying what it models (a Rust workspace's symbols, references and diagnostics, by rust-analyzer) and how to ask it (the plugin's MCP server rust; nix eval for versions) - a change ideal-agent's owner makes. What has a state (installed, which pin, how many bridges run) is read off the machine or the repository, never written as prose (F3).

*Why.* one-research's ways (ideal-agent 0.3.86) and F4; research rust-ide-design-after-ways: the bridge cannot be given settings, client options beat the user file, the start timeout is 30 s

*Rejected.* Options carried by each client (Zed's initialization_options, lspServers.initializationOptions): the bridge cannot carry any (mcp-language-server issue #41), and a client's global options beat the file - two owners that drift. A workspace rust-analyzer.toml in each project: every project would hold a copy of the IDE's settings. The user's own ~/.config/rust-analyzer: shared with whatever else the user runs and not pinned with the flake. Reading the effective configuration from RA_LOG: parsing text; rust-analyzer cannot be asked it, and that missing question is raised (backlog rust-ide-effective-config) instead of parsed around. nix run at a session's start (the set-aside code): builds at start and can exceed the 30 s start timeout. Static store paths in .mcp.json (the stand-in): stale at each pin move. Versions written into backlog titles and plugin.json (as the draft's rows did): copies without a mover.

</details>

**An agent's Zed window never takes the author's focus: a desktop adapter (KDE: a one-shot KWin script per launch) behind a declared interface, not a Zed setting** (`2026-12-03-focus-by-desktop-adapter`)

<details><summary>the decision, why, and what was rejected</summary>

An agent's Zed window must not take the author's keyboard focus (he does not mind that it opens). It is not a rung of the customization ladder: nothing in Zed - not its settings, an extension or a topic - decides it, since Zed never asks for activation and the compositor chooses; it is an ADAPTER to the desktop behind one declared interface (src/desktop.rs, FocusAdapter: hold the focus for the next window of a class). settings/desktop.json maps a desktop (XDG_CURRENT_DESKTOP) to an adapter and names Zed's window class; the launcher chooses the adapter from the desktop it detects, names no desktop in its own logic, and says on standard error when a desktop has none. KDE Plasma's adapter is a one-shot KWin script for one launch (remember the active window, give the focus back when a Zed window takes it, unload itself; a detached timer unloads it after 40 s otherwise), loaded by `rust-ide-zed --background`. A standing KWin window rule was tried and does not work at the default global level (research rust-ide-focus-measured), and the global level is his desktop's. The author's own opening takes focus as usual; an agent opens with `rust-ide-zed --trust --background FOLDER`.

*Why.* The author (2026-12-03): agents' windows should not steal his focus, 'all done properly in proper places, not makeshift. and where it interacts with some infrastructure like kde plasma its just an adapter and not hardcoded relation'; 'its alright that the windows spawns'. Measured: research rust-ide-focus-measured.

*Rejected.* A standing KWin window rule for Zed (fsplevel extreme): measured not to stop the window from taking the focus at the default level, and it would hit his own opens. Raising KWin's global focus-stealing level: changes every program on his desktop. A Zed setting or xdg-activation: Zed never requests activation on Linux and offers none to withhold. Calling kwin or qdbus inside the launcher's logic: a hardcoded relation to one desktop. Hiding the window (minimized, another desktop): he wants it visible.

</details>

**The interface keeps plain Iosevka, one font across everything; Iosevka Aile was tried and not chosen** (`2026-12-03-interface-font-same-iosevka`)

<details><summary>the decision, why, and what was rejected</summary>

The interface font stays plain Iosevka - the same font across everything, as the default already is. The author tried Iosevka Aile (the proportional sibling) for the interface beside it (`--ui-font iosevka-aile`) and did not choose it: "i like that one more, with the same font across everything, it less distracts attention". Iosevka Aile stays installed for anyone to try; nothing else changes.

*Why.* The author, 2026-12-03, after trying rust-ide-zed --ui-font iosevka-aile: 'i like that one more, with the same font across everything, it less distracts attention'.

*Rejected.* Iosevka Aile for the interface: tried by him, not chosen - a second face draws more attention. Removing Aile from the install: it costs little and stays an option.

</details>

**Iosevka for code, terminal and interface and 18 px (comfortable_css_px 20.39) are the default, by his try-out; --font, --ui-font and --size override** (`2026-12-03-iosevka-18-default`)

<details><summary>the decision, why, and what was rejected</summary>

The author's choice (2026-12-03, witnessed by trying 16, 17 and 18 px of the three fonts: "rust-ide-zed --font iosevka --size 18 ~/Projects/grenudi/ideal-agent seems to work best") is the default: Iosevka in settings/zed.json for the code text, the terminal and the interface, and 18 px for the buffer through the scale rule's one constant - comfortable_css_px 20.39 in settings/scale.json, the number `rust-ide-zed --explain --size 18` printed - so the automatic size is 18 on his monitor and the rule scales it on other screens (not a fixed 18). --font and --size still override for a try; --ui-font sets the interface alone (Iosevka Aile, the proportional sibling, is installed for him to compare; the default interface is the same Iosevka until he says otherwise). The interface is one pixel more than the buffer. Lilex and JetBrains Mono stay installed as alternatives.

*Why.* The author, 2026-12-03, after trying the three fonts at 16, 17 and 18 px: 'rust-ide-zed --font iosevka --size 18 ... seems to work best'. His question 'does fonts apply to the whole editor' showed --font set only the code text (research rust-ide-font-scope-measured).

*Rejected.* Fixing 18 px as a number: the rule gives 18 on his monitor by its constant and scales on others. Lilex or JetBrains Mono as the default: not his pick. Aile as the interface default now: untried by him; one command shows it.

</details>

**rust-ide-zed is a Rust program: font and size options, the size from the display's EDID and KDE's scale by the CSS reference pixel's angle, one declared constant** (`2026-12-03-launcher-is-rust-size-from-the-display`)

<details><summary>the decision, why, and what was rejected</summary>

The launcher is a Rust program (src/: display, scale, launch; rust-ide-zed), not shell, because it now has logic: options (--font, --size, --explain, a folder), the display read from the kernel and KDE, a rule, settings composed fresh at each start and the host GPU's libraries linked. Its invocation surface is declared once with argenv (practice 43); the flake builds it (rustPlatform, a fileset source) and wraps it with RUST_IDE_ZED_CONFIG, one JSON the flake writes (Zed's path, the composition's settings, the host GPU, the scale rule from settings/scale.json, the font names). The text size follows from the display by the CSS reference pixel's visual angle: the panel's millimetres (EDID) and pixels give the pixel pitch, the desktop's scale (kscreen-doctor) divides in, the display's class by diagonal gives a default viewing distance, and the one declared constant is how many reference pixels tall comfortable buffer text is (settings/scale.json; 18 to start, fitted by the author's try-out of 16, 17 and 18 px, recorded with his witness). The interface is one pixel more than the buffer. --size N overrides, --explain shows the derivation and the constant that would make N the default. Settings.json is a file written at each start (no symlink to the store), so Zed may rewrite it and the next start restores the composition's. The fonts of the try-out (Lilex, Iosevka, JetBrains Mono) are installed for the user by the install app, a link under ~/.local/share/fonts.

*Why.* The author (2026-12-03): 'isnt there a default comfortable size dynamically derived from the panel physical size, pixel density and default comfortable position of sitting in front of a panel?' and 'i need to see what works best for me'. Practice 21: logic is Rust; practice 43: the surface is declared with argenv. Measured: research rust-ide-scale-measured.

*Rejected.* A shell wrapper with option parsing and the rule: logic in shell. The author's chosen px as the default: right on one monitor only (his earlier rejection of a hand-picked number). GPUI_X11_SCALE_FACTOR or Xft.dpi: not the Wayland path. Reading the scale from KWin's own heuristic: it is integer steps from dpi, not a viewing-distance rule. A symlink to the store settings: Zed cannot write its own changes there.

</details>

**The composition is Zed's global settings layer: it writes global_settings.json and never the author's settings.json; his keys override per key** (`2026-12-03-one-owner-per-zed-setting`)

<details><summary>the decision, why, and what was rejected</summary>

rust-ide-zed writes the composition's settings (settings/zed.json, the language table, the size rule, the font asked for) to Zed's global layer, config/global_settings.json, with a header comment saying whose it is, at every start. The author's settings.json is wholly his: Zed merges his keys over ours per key, as VS Code's user settings over defaults. The launcher never writes it, except one move while the layer is new: the old whole-file write had copied every declared key into it, so copies equal to ours, nix store paths where ours is one too, and computed sizes are taken out (each said with the value it had; comments and his other keys untouched; skipped, and said, when settings.json is a link). The move runs before the layer file is written, so a failed start meets it again. rust-ide-zed --settings shows which of his keys override a composition setting and which are only his; --promote KEY --into FILE writes his value of a key into a declaration file (a key already declared is refused). A settings.json that is not JSON stops the start and is left as it is. A consequence: Zed's zoom writes buffer_font_size into his file, and from then on it wins over the display's size rule until he removes it. Rung 1 of the customization ladder; no rung 2 or 3. It amends where the launcher's start wrote 'settings composed fresh at each start' (2026-12-03-launcher-is-rust-size-from-the-display).

*Why.* The author chose B, one owner per setting on the proper rungs (his turn, 2026-12-03), and then asked for VS Code's shape: defaults written by us, his settings over them per present key. Zed has exactly that layer (research zed-settings-layers), so no merge into his file and no owner comments in it are needed. The whole-file write had dropped the claude-acp entry (research ide-threads-claude-agent-dropped).

*Rejected.* Merging declared keys into his file in place with owner comments (built first, dropped): two owners of one file, his comments mixed with ours, keys restored over his choices. A whole file the composition owns (A): his changes lost silently. A rhizcut topic adding a layer: Zed already has one. Per-key stale removal of keys the composition stops declaring: not needed, the global file is rewritten whole.

</details>

**A weekly user timer opens a pin-move branch; it lands only when the proofs pass on a staging install, then the real install follows** (`2026-12-03-pin-move-weekly`)

<details><summary>the decision, why, and what was rejected</summary>

A weekly user systemd timer on the lab moves the pins by itself, and the move lands only when the proofs pass. The composition keeps it: the flake builds the job (rust-ide-pin-move) and the two units (rust-ide-pin-move.service and .timer, Mondays 07:00 with a random delay up to 30 minutes, Persistent so a missed week runs at the next start); the install app links the units into ~/.config/systemd/user, and enabling the timer is one command, systemctl --user enable --now rust-ide-pin-move.timer. The job: a branch from main (the agent environment's branch), nix flake update, nothing more if flake.lock did not change; a staging install into a folder of its own (XDG_DATA_HOME, XDG_BIN_HOME and XDG_CONFIG_HOME pointed away, so neither the real install nor the author's links, fonts and units are touched); cargo test against that install; only if every proof passes, commit and land; then the real install is replaced from the landed main. A failing proof stops the job: the unit fails, its log is in the journal, nothing lands, and the branch's worktree is pruned in three days (limit pin-move-branch). Shell is used as glue only: commands in order, no parsing.

*Why.* The author (2026-12-03, '1 yes 2 yes'): yes, a weekly timer on the lab may open a pin-move branch by itself. The design: a pin moves only by nix flake update on a branch that lands when the proofs pass. Pattern: tad-update-pins and idealkb-update-pins are the same shape (a user timer running a job that lands through CI).

*Rejected.* Running the proofs against the real install: a bad pin would replace what sessions run before the proofs said so. Enabling the timer from the install app: the standing change is one visible command. A timer that lands without proofs: the design says it lands only when they pass. A weekly job as Rust: it only orders commands; no parsing or branching beyond a changed-lock test.

</details>

**Bridge: mcp-language-server with its open fixes carried (exit on EOF, fresh buffers), Claude Code's LSP tool for reading; rust-analyzer-mcp tried on the same proofs; ACP the end** (`2026-12-03-the-bridge-patched-then-tried`)

<details><summary>the decision, why, and what was rejected</summary>

The first build keeps mcp-language-server as the agent bridge, packaged by the flake with two patches carried from its open pull requests: exit when its input closes (#140) and rename against fresh buffers (#141). Each patch is a carried upstream item named beside it in the flake and dropped when upstream merges it (upstream is unmaintained since 2025-06, so we carry, and nothing is sent without the author's word). Claude Code's LSP tool, declared in the plugin's lspServers with the same rust-analyzer wrapper, serves reading: definition, references, hover, symbols, diagnostics after each edit.



The bridge's first research step is a trial of zeenix/rust-analyzer-mcp against the same proofs (backlog rust-ide-bridge-trial): if it passes ide-rename and the stale-buffer case and ends with its session, it replaces mcp-language-server - it is Rust, maintained, and answers readiness itself (it refuses while rust-analyzer loads). Its edits are returned, not applied: the trial measures what applying them costs an agent.



Until the bridge answers readiness itself, the agent's fallback - ask again on 'No references found' or 'content modified', then cargo check - is a workaround, marked so in the plugin's instructions with its item (rust-ide-bridge-gaps).



The end is ACP's LSP proxy: when agents in Zed can ask Zed's own rust-analyzer, the bridge and the plugin's MCP server are retired (backlog rust-ide-acp-lsp-upstream).



The vectors weighed (cost in agent-hours, read 2026-12-03): (1) mcp-language-server patched - measured passing ide-rename, 2-4 h, risk: carrying patches on a dead upstream; (2) rust-analyzer-mcp - Rust, maintained, readiness; not in nixpkgs, edits not applied, lifecycle unread; 4-8 h to trial; (3) our own Rust bridge - all gaps ours to close, 15-30 h; (4) Claude Code's LSP tool alone - no rename; (5) wait for ACP #2154 - an open draft, no reviews.

*Why.* research rust-ide-design-after-ways: mcp-language-server measured passing ide-rename but unmaintained, lingering and unsafe on stale buffers; rust-analyzer-mcp maintained and ready-aware but untried

*Rejected.* mcp-language-server as it is: it outlives its session (measured 2026-12-02) and can corrupt a file edited after it was opened (PR #141, read). Serena: Python (practice 21) and a GPL-3 application. Our own Rust bridge now: it rewrites what exists; it stays the way if both trials fail. Claude Code's LSP tool alone: no rename, which is the core. Waiting for ACP #2154 alone: an open draft RFD with no reviews and its Zed patch on a fork. Making rust-analyzer-mcp the first build untried: README-only knowledge, not packaged, edits not applied.

</details>

**Every finite thing the composition makes has an owner, an end and a measure: bridges end with their session, memory budgeted by who starts sessions, build folders end with worktrees** (`2026-12-03-the-composition-limits-have-owners`)

<details><summary>the decision, why, and what was rejected</summary>

Whatever the composition makes that is finite or temporary has an owner, an end and a measure, each a row of limits; the patrol's round reads the measures.

- A bridge and its rust-analyzer: owned by the agent session that started it, ended when that session's input closes (the carried exit patch); measured as bridges whose session is gone.

- Memory: the composition owns the per-bridge figure (a measured row with its day); the number running at once is owned by whoever starts sessions (orchestration), against a budget the lab's keeper sets - not set yet (question memory-budget).

- A worktree's build folder: one per worktree under the build home; it ends with its worktree, removed by whoever removes the worktree (question target-dir-ends names the step).

- The gc root: one per user, replaced by the install app at each pin move; the old closure is freed at the lab keeper's next garbage collection.

- Zed's remote servers on the lab: Zed adds one per client version and nobody removes the old ones - a limit nobody owns, recorded as such.

- A pin move's branch: lands when the proofs pass, or is closed within a week with the failing proof recorded.

- Claude Code's 30 s start timeout: Claude Code's limit; the composition keeps under it by never building at start.

*Why.* one-research F5 (6 of 47 pains were limits nobody owned); measured 2026-12-02: a bridge outlives its session, 1.6-1.7 GB each, two on one build folder fail

*Rejected.* The draft's 'one bridge per working worktree is the budget' with no owner and no measure. One shared bridge for every worktree: one build folder failed, and one session's rename would reach another's files. Killing bridges by a timer: a measure taken for an owner.

</details>

**The design is this base's rows - parts, answers, links, limits, proofs, questions, changes, decisions; DESIGN.md is rendered from them by tad q design, kept fresh by make verify** (`2026-12-03-the-design-as-rows`)

<details><summary>the decision, why, and what was rejected</summary>

The composition's design is the rows of this base: its parts (parts), how each answers the same questions (answers; what each touches is links), its limits and lifetimes (limits), the tests that prove it (proofs), its open questions (questions), what held and what changed from the first draft (changes), and these decisions. DESIGN.md at the repository's root is their rendering for people, made by one named query: tad q design --format json | jq -r '.[].md' > DESIGN.md. Nobody edits DESIGN.md; make render writes it with the other pages, and make verify (CI) fails when it is not fresh - its one mover. The first draft (2026-12-03-the-composition-design) is superseded whole; what held of it is restated in the decisions of 2026-12-03 and in changes, point by point.

*Why.* The author, 2026-12-03 (turn 2026-12-03-013001): the design goes into rust-ide-one's base, and a render into .md from it. one-research F3: state is a record, text a rendering of it.

*Rejected.* The design as one long decision, as the draft was: places, versions, states and figures in prose, which go stale unseen (one-research F3). A hand-written DESIGN.md: a second copy of the rows. tad render's one page per table alone: no summary first, no plain words, no diagrams. one-research's answers table referred to across bases: tad cannot refer into another base yet (one-research backlog tad-joins-another-owners-answer); the question ids are copied here and named a copy, with no mover until it can. DESIGN.md under knowledge-base/docs/: that folder is tad render's; the document is the repository's entry for people, at the root, like one-research's OVERVIEW.md.

</details>

**One table of file kinds (settings/languages.json) that Zed's settings, the lazy front and the plugin's .lsp.json all come from; every kind served lazily per project** (`2026-12-03-the-language-table`)

<details><summary>the decision, why, and what was rejected</summary>

The lazy front serves every file kind of the features table, from one table (settings/languages.json) that Zed and the agents both read. The table lists the kinds (rust, toml, nix, json, yaml, markdown, shell, make) with their files, the project each is worked in (a Cargo workspace for Rust, the repository for the others), and the server that answers or, for Make, the lint that stands in; each server is built from the pin and installed as one wrapper (rust-ide-ls-NAME) that runs it with its own arguments. The flake composes Zed's settings from the table (binary, language-server order, extension) and gives the front its resolved paths; the front has the table compiled in and starts a bridge for the (project, server) pair a tool call's file belongs to, under the same limits (idle stop, at most 4, ended with the session, memory logged with the server's name); Claude Code's LSP tool reads plugin/.lsp.json, rendered from the table and held equal by a proof, through the plugin's launcher. A third carried patch makes the bridge send `initialized` once (nil exits on two). Schemas stay with the format's owner: a TOML file pins its owner's with a #:schema line and Tombi reads it; the composition writes none. Make: checkmake's output as its diagnostics, no server; formatting (mbake) is not wired. Servers needing client settings for their schemas (JSON, YAML) answer syntax errors only through the front until the bridge can send settings.

*Why.* The author (2026-12-03): the setup that starts a project's rust-analyzer when an agent touches a file 'can work not only for rust ... especially for toml ... real time corrections from schemas, and for other files like make file'. Measured: research rust-ide-language-table-measured.

*Rejected.* A table per client (Zed's settings by hand, the front's own list, a hand-kept .lsp.json): three places that name the same servers and drift. One bridge per project for all kinds: a server per kind is what the bridge speaks. A Make language server: none exists (the research); the lint stands in. Schemas written here for others' files: the owners publish theirs. Skipping nil until the bridge is fixed: the fix is one line.

</details>

**The plugin's MCP server is a lazy front in Rust: it starts a bridge only for a Rust project a call works in, stops it when idle, records each bridge's memory** (`2026-12-03-the-lazy-front`)

<details><summary>the decision, why, and what was rejected</summary>

The plugin's MCP server is the lazy front (rust-ide-front, a Rust program in this repository), not the bridge: it answers at once and starts a bridge - mcp-language-server with its rust-analyzer, about 1.6-2 GB on a big workspace - only for the Rust project a tool call works in, so the plugin can be enabled in every session for the cost of a few MB outside Rust. Which project: the outermost Cargo workspace above the call's file path, else the nearest Cargo.toml, worktrees included; a call with only a symbol name goes to the project last worked in, else to the session's own folder if it is a Cargo project, else it is refused in words. One bridge per project (a project is as Cargo finds it: the nearest workspace root above the file, canonical paths), at most 4 at once per session (RUST_IDE_FRONT_MAX_BRIDGES; at the limit the one unused longest is stopped), each stopped after 20 idle minutes, all ended with the session (and with a killed front, through the bridge's own exit on input close); a bridge that answers an error stays loaded; each one's memory is recorded to ~/.local/state/rust-ide-one/bridge-memory.jsonl (at 20 s after start, at an idle stop, at the end) so the limit bridge-memory has data. The tool list is the bridge's own, kept in tests/fixtures/bridge-tools.json and held equal to the bridge's answer by a proof. The bridge stays the engine; the front is its owner's session-side half until ACP's LSP proxy replaces both.

*Why.* FEATURES.md (#19): the bridge is started per session with one fixed workspace and 1.6 GB, so it cannot be enabled everywhere; the author's go to enable it in his user settings after the front (2026-12-03, 'Yes, after the front'). Measured: research rust-ide-lazy-front-built. The programmer review found and I fixed: an error answer dropped a loaded bridge, a dead bridge failed the next call, Cargo's workspace rule, non-canonical paths, no cap, a double kill, JSON-RPC details.

*Rejected.* Starting the bridge at the session's start for the session's folder (what the plugin did): 1.6 GB in every session, none of it useful outside Rust, and the wrong project when an agent enters another repository's worktree. Making the front a shell script: it has routing and process management. Patching mcp-language-server to start rust-analyzer lazily: a second carried patch on an unmaintained upstream, and the bridge would still be one per session. Copying the tool list into prose: it is the bridge's answer, held by a proof.

</details>

**Zed is customized on the lowest rung that can do it: declared files, then our own extension, then a rhizcut topic naming why those were not enough** (`2026-12-03-zed-customization-ladder`)

<details><summary>the decision, why, and what was rejected</summary>

Customizing Zed is a ladder; each change goes on the lowest rung that can do it. RUNG 1: Zed's own declared files - settings, keymap, tasks, snippets and themes - as files in this composition (settings/zed.json today, composed with the size, font and the rust-analyzer path by rust-ide-zed). RUNG 2: our own Zed extension in rust-ide-one, through Zed's extension API (language servers such as tombi, nil and marksman, grammars, context servers, slash commands, themes, snippets, debug adapters). RUNG 3: a rhizcut topic in grenudi/zed - a change to Zed's source - only where the extension API cannot do it (as with the ACP LSP proxy), each topic declared in settings/zed-topics.json naming what it does, why settings were not enough, why an extension was not enough, and the upstream item it travels with. Where the composition stands today, checked against the ladder: rung 1 only - settings/zed.json (auto_update off, the fonts, the rust-analyzer wrapper path and no rust-analyzer option) written fresh by the launcher at each start; rung 2 empty (no extension of ours yet; the planned language servers will arrive as rung 2, not as topics); rung 3 empty (grenudi/zed is a plain fork of upstream, its branches upstream's; no topic carried, the list is empty); nothing sits on the wrong rung. The proof zed-topics-name-their-reason (tests/zed_topics.rs, src/topics.rs) fails for a topic that does not name both reasons, so a source change cannot be added without saying why the lower rungs were not enough.

*Why.* The author (2026-12-03): 'do we properly organize customizations to zed, as our own plugin or what? so that we touch its source with rhizcut topics only where established by zed proper way of customizing isnt enough and dont make a mess, is it already so?'. Checked: today only rung 1 is used; grenudi/zed carries no topic; the proof is new.

*Rejected.* Topics for what an extension can do (language servers, grammars): each would have to be carried across every Zed release, rejected upstream or not. Our own plugin for Zed as the only rung: Zed's extension API is rung 2, but rung 1 (declared files) needs no code at all. A topic list without reasons: the mess he asked to avoid.

</details>

**Zed local on the lab now (rust-ide-zed: nixpkgs zed-editor, own data folder, composition settings, the host's NVIDIA GPU); remote development kept, declared, not installed** (`2026-12-03-zed-local-now-remote-kept`)

<details><summary>the decision, why, and what was rejected</summary>

Zed is used two ways, both read from the same composition and settings, and only the first is installed now. LOCAL, today: Zed runs on the lab machine the author works on; the composition installs it as a user build (nix, no root): the flake's `rust-ide-zed` command, linked into ~/.local/bin by the install app, starts nixpkgs' zed-editor (an upstream stable release at the locked revision, until the rhizcut) with a data folder of its own (--user-data-dir ~/.local/share/rust-ide-one/zed) whose settings.json is the composition's zed-settings (rust-analyzer's wrapper path, no options; auto_update off, so Zed changes only with the pin). It draws with the host GPU: settings/host-gpu.json names the host's Vulkan driver manifest and its userspace folder (the host's, because they must match its kernel module), and the wrapper gives Zed a folder of symlinks to those libraries plus nix's libglvnd and X11 libraries; mesa's software Vulkan stays listed only as the fallback. REMOTE, kept as a supported way, unchanged by this decision (2026-12-03-zed-server-follows-the-client stands): his window on another machine, reached over SSH by whatever network he uses (a VPN too), with Zed's remote server on the lab starting the composition's rust-analyzer; the lab side is the same zed-settings, which Zed's host settings (the lab user's ~/.config/zed/settings.json) can be - a declared output of the flake, not installed now. The GPU declaration matters where the window draws: the author's own machine in that case, not the lab. Zed asks to trust a folder before it starts rust-analyzer there: the author trusts each project once.

*Why.* The author (2026-12-03): 'its the same lab machine that we are on', then 'remote development is still part of the design and can be used in future ? over network protocols through vpn and so on ?'. Measured (research rust-ide-zed-on-the-lab-measured, rust-ide-zed-gpu-measured): the cached nixpkgs zed-editor 1.30.2 opens on the GTX 1080 and starts the composition's rust-analyzer wrapper.

*Rejected.* Dropping remote development: the author keeps it. Software Vulkan as the default: awful performance, and the popup the author saw. ZED_ALLOW_EMULATED_GPU=1: hides the gap. nixGL with NVIDIA's installer for the version: a 300 MB hash-pinned download for what the host's own userspace already gives. LD_LIBRARY_PATH=/usr/lib: host libraries would beat nix's for everything. Writing the author's ~/.config/zed/settings.json: his own settings stay his. Trusting every worktree in the shipped settings: his choice per folder.

</details>

**Until the rhizcut, Zed's lab server is the one Zed fetches to match the author's client exactly; the composition owns only the lab's Zed settings (rust-analyzer's path, no options)** (`2026-12-03-zed-server-follows-the-client`)

<details><summary>the decision, why, and what was rejected</summary>

Until our rhizcut builds Zed (decision 2026-12-02-zed-through-our-rhizcut), the author's Zed is upstream's stable release on his own machine, and its remote server on the lab is the one Zed itself fetches to match it exactly. The owner of Zed's version is then the author's client; the composition owns only the lab's Zed host settings - lsp.rust-analyzer.binary.path pointing at the gc root's rust-analyzer wrapper, with no rust-analyzer options - written by the install app into the lab user's ~/.config/zed/settings.json, which Zed merges after the client's and lets win. With the rhizcut, client and remote server are built from one tag and the composition owns both.

*Why.* research rust-ide-design-after-ways: the remote server must match the client's exact version; the host's settings win; binary.path resolves on the host

*Rejected.* Building Zed's remote server ourselves now: it must match the author's client exactly, and his client's next update would break it. Pinning his client by nix: his machine is not ours to change, and what it runs is not known. A project .zed/settings.json: one copy per project, under worktree trust rules.

</details>

**Each of the five pieces is released from rust-ide-one as its own tag NAME-vPKGVER-PKGREL, never the latest release; [grenudi] takes each at its tag** (`2026-12-07-each-piece-its-own-release-tag`)

<details><summary>the decision, why, and what was rejected</summary>

The five pieces Arch lacks (nil, dts-lsp, kconfig-lsp, checkmake, mcp-language-server) each have packaging/arch/NAME/PKGBUILD here, every file it needs beside it (the bridge's three patches, fetched at the tag). CI (.github/workflows/arch-pieces.yml) builds each in a clean Arch container and installs it in another: a server must answer LSP initialize (packaging/test/lsp-answers.sh), a tool must start. On main, a piece whose pkgver-pkgrel has no release gets one, tag NAME-vPKGVER-PKGREL, PKGBUILD attached, --latest=false; every release without its arch-packages.sha256 is handed to the conveyor's arch-release.yml@v1 by a run of its own (arch-piece-release.yml, workflow_dispatch), so a failed attach is retried by the next run. grenudi/arch-repository takes each piece at its own tag (release = the tag); 'latest' stays rust-ide-one's own release; a piece's new version is a PR there moving its tag. checkmake and mcp-language-server build on the AUR's PKGBUILDs (credited); nil, dts-lsp and kconfig-lsp follow nixpkgs' builds at the versions the flake pins. Our mcp-language-server patch moves from patches/ to packaging/arch/mcp-language-server/ (the flake reads it there until it retires).

*Why.* The conveyor's arch-release.yml builds one PKGBUILD per release (the release's asset named PKGBUILD) and names its artifact without the tag, so one call per run; arch-repository's take reads 'latest' as the project's newest release, so one project releasing six packages needs one release per package and tags the take can name. Decision 2026-12-07-the-package-lives-in-the-project keeps the pieces' PKGBUILDs here until a second project needs one. The author: 'Build it now' (turn 2026-12-07-072700).

*Rejected.* One split PKGBUILD making all six: split packages share pkgver and pkgrel, so nil would carry rust-ide-one's version. A repository NAME-arch per piece now: the decision keeps them here until a second project needs one. Every piece at 'latest': GitHub's latest is one release, so all but one take would fail. A matrix of arch-release.yml calls in one run: its fixed artifact name collides (409). The PR patches fetched from github.com/.../commit/SHA.patch: generated on each request, so its checksum can drift. --version as the servers' smoke: kconfig-lsp ignores it and exits 0 on a closed input. Gaps raised to the Top for the conveyor, not bent around: a take by tag prefix (newest NAME-v*), and an artifact named per tag.

</details>

**On Arch, rust-ide-one is a pacman package in [grenudi]: Arch's own zed, rust-analyzer and servers as depends, our packages for the 5 Arch lacks; the flake retires when its proofs pass** (`2026-12-07-rust-ide-one-is-an-arch-package`)

<details><summary>the decision, why, and what was rejected</summary>

On Arch, rust-ide-one is delivered as a pacman package, rust-ide-one, built by the conveyor from a PKGBUILD in this repository, and installed with pacman from the shared signed repository [grenudi] (conveyor decision 2026-12-07-one-arch-repository-grenudi).

- Needs: every program the composition starts is a depends= of the package, taken from Arch's own packages where Arch has it (zed, rust-analyzer, tombi, vscode-json-languageserver, yaml-language-server, marksman, bash-language-server, shellcheck, clang, the four fonts); the five Arch lacks are packages of ours in the same repository (the patched mcp-language-server, nil, dts-lsp, kconfig-lsp, checkmake). The one language table (settings/languages.json) names each server's Arch package in a field `arch`, so the table stays the one owner and the PKGBUILD's depends are checked against it (proof arch-package-declares-its-needs).

- Build: our Rust programs (rust-ide-zed, rust-ide-front, rust-ide-broker) built by cargo in the PKGBUILD; the settings (Zed's, rust-analyzer.toml, the front's config) composed at build into /usr/share/rust-ide-one, naming /usr/bin paths. settings/host-gpu.json and the LD_LIBRARY_PATH workaround go: Arch's zed uses the system's Vulkan loader.

- Setup and teardown: an editor runs no service, so nothing system-wide is enabled; whatever is placed is under /usr and goes with pacman -R. What the launcher writes per user (Zed's data folder) stays the user's and is named in the README. The weekly pin move gives way to a weekly CI proof against current Arch in a clean container; a failure is reported and the package's pkgrel does not move.

- Versions: Arch's rolling versions, proved weekly; flake.lock stops being the owner of versions on Arch. The flake is retired once the package's proofs pass, unless a non-Arch host is named by then.

- Zed's rhizcut, when it is built, is its own package (zed-rhizcut, provides and conflicts zed) in the same repository: a PKGBUILD carries the topics as patches.

*Why.* The author (turn 2026-12-07-062454): packaged right for Arch, the way Lighthouse found, needs described and propagated, set up and taken down with .d files; why nix at all. Research arch-package-how-it-stands: the nix install meets none of the osctrl-arch marks (needs, setup, teardown, clean test), runs a second store beside pacman with zed and rust-analyzer installed twice, and costs a GPU workaround; Arch is at or ahead of every pin, so the pin buys exactness, not freshness; a PKGBUILD carries patches, so "no place for our topics" (2026-12-02-zed-through-our-rhizcut) does not hold for a package of ours. one-research #15: one owner per fact, and the distro package is that owner.

*Rejected.* Keep the nix install only: a second owner of programs beside pacman, no teardown, no declared needs - what the author asks to leave. Both, side by side on the same machine: two owners of zed and rust-analyzer, which one-research ruled out. An Arch package that carries the nix closure (/nix inside a .pkg): pacman would own files whose needs it cannot see, and nix stays a runtime need. Holding Arch's versions back (IgnorePkg, or our own builds of zed and rust-analyzer at pinned versions): it fights a rolling distro and duplicates Arch's maintainers' work for exactness the proofs already guard. cargo-aur, cargo-dist or cargo-deb as the packager: cargo-aur writes a binary-release PKGBUILD with needs by hand, cargo-dist installs needs on CI only, cargo-deb makes .deb; none declares needs better than a PKGBUILD (one-research #15). Publishing to the AUR instead of a binary repository: every user builds Zed's dependencies' worth from source, and the AUR does not sign.

</details>

**The flake is retired: the Arch package is the one install, and leaving the nix install is the README's five commands, run by the author** (`2026-12-07-the-flake-is-retired-the-arch-package-is-the-one`)

<details><summary>the decision, why, and what was rejected</summary>

flake.nix, flake.lock, plugin/install-root and settings/host-gpu.json go; the plugin's launchers start only the package's front (/usr/lib/rust-ide-one) and say so when it is missing; the proofs run against the package alone (RUST_IDE_ONE_INSTALLED for another place); the language table drops its nixpkgs names (the wrapper of rust-analyzer is told by its binary, rust-ide-analyzer); the launcher's nix GPU workaround goes (Arch's zed uses the system's Vulkan loader). The README's 'Moving off the nix install' gives the commands: disable the pin-move timer, remove its units, the links and the gc root, nix-collect-garbage.

*Why.* The brief (2026-12-07): retire the flake only after the package is proved from [grenudi]; root steps and the removal of the old gc root are the author's, given as commands. No non-Arch host is named, so nothing keeps the flake.

*Rejected.* A removal job that names every link and stops on a stranger (the backlog item's first plan): the removal is the author's, once per machine, and five plain commands he reads are clearer than a program he must trust; keeping the flake beside the package for other distributions: no host asks for it, and two installs of one thing drift.

</details>

**The package composes its settings and wrappers at build with rust-ide-compose into /usr/lib/rust-ide-one; the programs find it by a root built in; /usr/bin/rust-ide-zed is the one command** (`2026-12-07-the-package-composes-in-rust`)

<details><summary>the decision, why, and what was rejected</summary>

packaging/arch/PKGBUILD builds the Rust programs with RUST_IDE_ONE_ROOT=/usr/lib/rust-ide-one (compose::built_for: the installed programs find rust-ide-zed.json and rust-ide-front.json there with no environment), and runs rust-ide-compose (src/compose.rs, the flake's composition logic in Rust) to write into that place what the flake wrote into its gc root: bin/ (rust-ide-analyzer, rust-ide-bridge, one rust-ide-ls-NAME wrapper per server, the programs), zed-settings.json, the launcher's and the front's declarations, config/rust-analyzer/. Same shape as the gc root, so the proofs ask one place (tests/common: RUST_IDE_ONE_INSTALLED, else the package's place when installed, else the gc root). /usr/bin gets only rust-ide-zed and rust-ide-compdb, the commands a person runs. The launcher's GPU fields become optional (nix_gpu): the package declares none, Arch's zed uses the system's Vulkan loader. The source is the release tag (git); CI builds a pull request's commit by RUST_IDE_ONE_SOURCE. The README's install lines are one file, packaging/test/install.sh, which the proof runs and a test holds the README to. The weekly pin move's successor is the weekly proof of the served package (arch-package.yml schedule); the pin-timer proof checks it on Arch.

*Why.* One owner per fact: the composition was nix code, and a PKGBUILD composing JSON with jq would be logic in shell (practice 21); in Rust it is tested (compose's unit proofs) and the same file serves both installs until the flake retires. A root built in keeps every client (Zed, the plugin's launchers, agents) starting the same binary with nothing set. /usr/lib/PACKAGE is Arch's place for a package's own programs.

*Rejected.* jq or a shell script in the PKGBUILD composing the settings: logic in shell, untested. Shell wrappers in /usr/bin setting RUST_IDE_ZED_CONFIG (the flake's wrapProgram): a second program per command, for a path known at build. Every rust-ide-ls-NAME in /usr/bin: ten names on every PATH that only the composition starts. /usr/share/rust-ide-one for the whole: share holds no programs. The tarball of the tag as source: a pull request's commit has no tarball; git's tag is the release's.

</details>

**rust-ide-one's PKGBUILD lives in this repository (packaging/arch/, packaging/conveyor.toml), as osctrl-arch's does; a separate repository only for a program that is not ours** (`2026-12-07-the-package-lives-in-the-project`)

<details><summary>the decision, why, and what was rejected</summary>

The package of a project of ours is declared in that project: packaging/arch/PKGBUILD and .SRCINFO, packaging/conveyor.toml, packaging/test/ - changed in the same change as the code it packages, released by the project's own tags. The five pieces Arch lacks get their PKGBUILDs under packaging/arch/NAME/ here, the project that needs them, until a second project needs one; then it moves to a repository of its own named NAME-arch, as osctrl-arch is. The shared repository [grenudi] holds no PKGBUILD: it takes built packages, signs and serves them.

*Why.* The author (turn 2026-12-07-062454) asked whether another repository should distribute it. osctrl-arch is separate because osctrl is jmpsec's program and the packaging is ours; rust-ide-one is ours, so its package changes with its code, and one owner per fact puts its declaration beside what it declares.

*Rejected.* A separate rust-ide-one-arch repository: a second place that must follow every change of settings and programs, and a release in two repositories for one change. PKGBUILDs collected in the shared repository (as archlinux/packaging or chaotic-aur do): it makes the repository the owner of every project's declaration, against the author's own shape (prepared in the project, taken by the repository).

</details>

**The rust-ide-* command names stay as the 2026-12-03 design named them; they are not folded into one command with subcommands** (`2026-12-08-rust-ide-command-names-stay`)

<details><summary>the decision, why, and what was rejected</summary>

rust-ide-one ships 16 commands named rust-ide-* (rust-ide-zed, rust-ide-front, rust-ide-compdb and the rest), named in the 2026-12-03 design with no naming decision recorded until now. They keep those names, rust-ide-zed included.

*Why.* The author, 2026-12-08, asked why the command is rust-ide-zed and, told it is one of 16 named in the design: 'i just didnt know the established structure. let it stay as is' (turn of that day, relayed by the Top).

*Rejected.* Folding them into one rust-ide-one command with subcommands: the author did not ask for it once he knew the structure; each command is its own program with its own declared invocation surface (argenv), started by name by hooks, units and other sessions.

</details>

**rust-ide-one's checks are one land-check (the data verify); the Arch package builds are release steps on main, not pull-request checks** (`2026-12-09-arch-builds-are-release-steps`)

<details><summary>the decision, why, and what was rejected</summary>

The Makefile's land-check runs tad engine and make verify, with tad pinned under the cache; the tad workflow runs only make land-check. arch-package.yml, arch-pieces.yml and arch-zed.yml no longer run on pull requests: they build and prove each package on a push to main (arch-zed only when its PKGBUILD changes), on request, and arch-package weekly; their release jobs follow.

*Why.* one-research's backlog item checks-declared-once, the author's go of 2026-12-09, asked by b-ia-cdo; GitHub is a mirror, land's local route is the gate (decision 2026-12-09-land-merges-locally-github-a-mirror). A package build is minutes (pieces, 2 to 17) to an hour (Zed) and needs Docker and the network: it belongs with the release, not in the merge gate.

*Rejected.* Running the package builds inside land-check: Docker and an hour of Zed on the lab host before every landing. Keeping the workflows on pull requests beside land-check: a second list of checks, what checks-declared refuses. Making the package proof the only pre-merge proof of src/ changes: the cargo tests run against the installed package (packaging/test/prove.sh) and stay in the release proof on main; a src/ change is therefore proved after it merges - to be revisited if a bad one reaches main.

</details>

**Each workspace has a build folder of its own, begun with its repository's last used one's third-party builds and nothing else** (`2026-12-24-a-build-folder-begins-from-a-siblings`)

<details><summary>the decision, why, and what was rejected</summary>

src/builds.rs: a new folder copies (cp --reflink=auto) from the last used sibling no cargo is writing to, held by cargo's own locks, the builds of third-party crates: those cargo metadata gives a source, that need no crate built from a path, share their name with none, and whose recorded sources (rustc's .d files) are the very ones this worktree has the crate from, so that a sibling's fork by path is not taken for the crate of its name. A macro with a build script is left out: it may keep a path into the sibling's folder. Only the layout known here is read (PROFILE/build/CRATE, or TRIPLE/PROFILE/build/CRATE); anything else is left out. The folder is both cargo's target and build directory (CARGO_TARGET_DIR, CARGO_BUILD_BUILD_DIR), whatever the repository or machine sets. It is made under a name of its own and renamed whole. A gone workspace's folder is removed at the next start, but the last used one stays to begin from; a repository's folders go after 14 days unused. Known limit: a third-party build script that reads an environment variable without telling cargo (rerun-if-env-changed) keeps the sibling's value when the two worktrees' [env] differ; cargo does the same within one folder when that setting changes.

*Why.* Shared folders gave false verdicts (research shared-build-folder-lies); empty ones cost up to 109 s before the first answer.

*Rejected.* One shared folder with the checks alone kept apart (a cargo wrapper by the variable CARGO): a build script's output still crosses. Copying all and taking the repository's own crates out: the first draft; its review reproduced three ways in which something of ours was not foreseen and crossed (a set build.target, build.build-dir, an optional path crate the other worktree does not use). No copy at all: sound, as 0.1.3 is, and up to 109 s before the first answer, when agents go back to grep. Hard links: cargo writes some files in place.

</details>

**A call by name asks every Cargo workspace of the caller's repository that holds the name, at the folder of that moment, and never calls a missing answer none** (`2026-12-24-a-call-by-name-asks-the-callers-repository`)

<details><summary>the decision, why, and what was rejected</summary>

The plugin's PreToolUse hook (hooks/hooks.json, rust-ide-front --caller-folder) adds the caller's folder to references and definition; both also take `path`, a place the agent names. The front (src/by_name.rs) finds the repository, the Rust files that hold the name as a word (git grep) and their workspaces, asks at most four, the caller's and the defining ones first, and makes one answer that names what was asked, not asked, gave no answer, and is read by no server. The project last worked in is asked only from a folder with no Rust, and only while it exists; the broker ends the bridge of a deleted project. The bridge waits until rust-analyzer has read the workspace (150 s at most, then the error "not ready yet"); symbols are searched among all, not types alone.

*Why.* The author's agents lost their references daily (research references-none-causes); an empty answer that is not one is worse than none, since it is believed.

*Rejected.* One rust-analyzer over all workspaces (linkedProjects): it loads every tool crate of a lab for one name, and is a client option, which no client sends. Asking all workspaces: walleye has about twenty, the budget holds four servers; the text search finds the few that can matter. Keeping the last project first: the cause of the deleted worktree. The hook deciding permission (allow): it would approve calls the person did not. Making manifests for scripts: files of ours in another's repository; a later item if it costs enough. A session's folder read from /proc: it is not the shell's.

</details>

**One server holds four worktrees; one more takes the place of the one nobody asked about for five minutes** (`2026-12-24-a-server-holds-four-worktrees`)

<details><summary>the decision, why, and what was rejected</summary>

src/shared.rs MOST_JOINED = 4. When a fifth is asked about, the worktree unasked longest leaves, if nobody asked about it for five minutes. One whose call is still under way never makes room, however long it waits. When all are in use the fifth joins all the same. One that left comes back when it is asked about, from its files as they are then. Every answer is given only when the server held the worktree from the question to the answer; else it is 'not ready, ask again'.

*Why.* rust-analyzer reads every workspace anew at each join or leave. Four fresh worktrees of lab-tools on one server took 71, 17, 30 and 36 s to their first answer, 83, 19, 31 and 38 s the second time, 2026-12-24: the join grows with what is held, memory hardly does (2.0 to 2.1 GB). The third review the same day saw a worktree taken out while its own first load of 75 s ran, and its agent told that a function there does not exist: the rest was a minute, counted from the question's beginning.

*Rejected.* No limit: each join slows the next. A hard limit: refuses an agent, or takes the server's knowledge from one at work. A second server for the fifth: 2 GB more on the author's desk. A minute's rest: agents at work ask further apart than that and would push each other out in turn.

</details>

**Agents' rust-analyzer runs no cargo check at load or save; the bridge's diagnostics asks for the check of the file's own crate and waits for its end** (`2026-12-24-agents-servers-check-only-when-asked`)

<details><summary>the decision, why, and what was rejected</summary>

rust-ide-compose lays settings/rust-analyzer-agents.toml (checkOnSave = false, check.workspace = false) over the one rust-analyzer.toml into config-agents/, read through the wrapper rust-ide-analyzer-agents; Zed reads rust-analyzer.toml alone. The bridge sends rust-analyzer/runFlycheck before it answers diagnostics, waits up to 120 s for the progress of that check to end, and says NOT COMPLETE when it did not. An idle bridge ends after 10 minutes, not 20.

*Why.* With checkOnSave rust-analyzer checks the whole workspace once at its load (crates/rust-analyzer/src/main_loop.rs), so every worktree an agent opened compiled on the author's desk. Where the scheduler is scx_lavd in its power-save mode, nice and cgroup weights do nothing (measured by lab-machine, #360): only less work spares him. Diagnostics said none found before any check had run.

*Rejected.* One server per repository, not per worktree (asked by the Top): a rust-analyzer answers from one worktree's files, and each agent's worktree differs; a shared one would answer for another's branch. check.workspace = true on demand: compiles the crates that use the file's one too, for a question about one file. The same for Zed: a person at an editor wants errors as they save. The LSP tool loses the compiler's errors after an edit and keeps rust-analyzer's own; the bridge's diagnostics gives both.

</details>

**Every language server started for an agent runs at the lowest CPU priority and idle I/O, and its cargo builds with two jobs** (`2026-12-24-agents-servers-run-below-the-desk`)

<details><summary>the decision, why, and what was rejected</summary>

The broker and rust-ide-front --run-server start a server through nice -n 40 ionice -c 3 with CARGO_BUILD_JOBS=2; all it starts inherits both.

*Why.* The lab machine is also the author's desk. Loading one Rust file starts cargo check on the whole workspace with a job per core, at the -8 ananicy gives the desktop app's processes: ahead of his own programs, though no agent chose it (measured 2026-12-24 at load 66). ananicy has no rule named rust-analyzer that would raise it again.

*Rejected.* The jobs in settings/rust-analyzer.toml (as proposed): that one file also sets the author's own Zed, whose checks would slow down. nice -n 19: from -8 it gives 11, level with our builds. An ananicy rule: a file of the system's, which the package would have to own and other desks do not run. A cgroup CPU weight by systemd-run: works too, but needs a unit per server and a user manager, which a container has not. check.workspace = false: hides errors in the crates that use the changed one.

</details>

**Diagnostics say clean only when the check ran to its end, failed nowhere, and no worktree moved meanwhile** (`2026-12-24-clean-only-when-the-compiler-came-to-it`)

<details><summary>the decision, why, and what was rejected</summary>

The shared server's cargo (rust-ide-cargo) runs the check as a child and leaves its exit code and first errors in the workspace's build folder. The diagnostics tool reads them after the check: a check that failed with no error in the asked file is NOT COMPLETE with cargo's words; so is one that left no note. Findings read while any workspace joined, left or was read anew are thrown away and the check runs again, within 120 s. A rename whose edits are not at the old name changes nothing. A relative filePath is refused.

*Why.* The second review, 2026-12-24, showed each with a failing case: rust-analyzer clears all compiler findings when a workspace joins or leaves (main_loop.rs); it passes on no failure of a build script or of another crate, so the file read as clean, in the installed 0.1.5 too; a crate beside the workspace, edited since, was renamed at stale places; the session's folder is not the worktree an agent works in.

*Rejected.* Reading the failure from the server's progress messages: they say the check ended, not how. Resolving a relative path in the front: it cannot know which worktree is meant. Resolving it in the hook: changing an edit's input can make the app refuse the call.

</details>

**The broker's LSP client is built on lsp-server (framing) and gen-lsp-types (types), rust-analyzer's own crates; ours is only the sharing: joining worktrees and keeping callers apart** (`2026-12-24-lsp-from-rust-analyzers-own-crates`)

<details><summary>the decision, why, and what was rejected</summary>

Ours to write: which worktrees a server holds, when one joins and leaves, readiness after a join, whose answer is whose, and the six tools. Not ours: messages, framing, types.

Proofs added at the Top's word: when the server crashes or hangs, every agent waiting on it is told "not ready" and none "none", and the next call starts a new one; a worktree whose manifest or sources are broken changes no answer in another. mcp-language-server's way stays reachable by one setting (RUST_IDE_BROKER_SHARED=false) until the new one has served a day of work.

*Why.* The Top asked whether others had been looked at; the earlier decision set lspmux aside unread. Read now, its reason holds, and the crates take the protocol off our hands.

*Rejected.* lspmux: one root per server, by its key; and EUPL-1.2 code cannot go into a 0BSD work. mcpls: roots fixed at the start (its issue 986); giving it joining and per-caller answers is a change through 180,000 lines and its security model, yet it is the one to offer our findings to, and to look at again when 986 is closed. agent-lsp: joins folders, but for one session, in Go, and says nothing of whose worktree an answer is from. async-lsp: an older types crate and an async runtime for one child process. lsp-types: dormant.

</details>

**No release goes out before a review of its change, and none is handed to the author before the core proofs passed on the released package's own files** (`2026-12-24-review-and-packaged-proof-before-a-release`)

<details><summary>the decision, why, and what was rejected</summary>

Before a version bump lands: a review by the programmer role of the whole change, every finding fixed or answered. After the release, before the author is given a line: tests/by_name.rs run against the package's own files. Its core is a_sound_and_a_broken_worktree_are_each_told_their_own_truth_in_every_order. A release found wrong is marked a pre-release, which grenudi/arch-repository does not take, and the repository is run again; it then serves the newest sound one.

*Why.* The Top, 2026-12-24: twice the author was given a line and twice it was taken back; the third shall hold. 0.1.3 and 0.1.4 were released with every proof passing; trying the first on a real lab, and the review after the second, found what the proofs had not asked.

*Rejected.* Deleting a wrong release: whoever has it could no longer see what it was and why it was withdrawn.

</details>

**One rust-analyzer per repository serves its worktrees, driven by an LSP client of our own in the broker, not by mcp-language-server** (`2026-12-24-the-broker-speaks-lsp-itself`)

<details><summary>the decision, why, and what was rejected</summary>

The broker keys a rust-analyzer by the repository's common git folder. A call's worktree is joined with workspace/didChangeWorkspaceFolders when first asked for, and left when it is deleted or unasked for ten minutes; the server ends when none is left. Requests of several agents go at once, told apart by id; each answer keeps only places inside the caller's worktree (a path dependency outside it is kept and named). rust-analyzer watches the files itself (files.watcher = server, agents' settings). The six tools keep their names, arguments and words, so the proofs of 0.1.4 (tests/by_name.rs, front, rename_after_edit, bridge_ends, one_settings) hold it to today's behaviour; new ones: two worktrees with different text each answered from its own, a slow diagnostics that holds up nobody, a rename that touches one worktree only. mcp-language-server stays for the other kinds until they are moved, then its package goes.

*Why.* Memory: 21 GB of swap on the author's machine was mostly one rust-analyzer per worktree; three in one server cost what one does. Time: joining takes 4 to 11 s. The bridge would have to be rewritten to be shared (one message at a time, one folder), it is unmaintained since 2025-06, and we carry five patches on it, about 900 lines.

*Rejected.* A sixth patch that gives mcp-language-server several folders and concurrency: the larger half of a program nobody maintains, in Go. rust-analyzer-mcp (zeenix): one workspace per process too, and returns edits the agent must apply. lspmux: shares one server among editors, by the same root; it does not join worktrees. One server per machine for all repositories: one crash or reload for everybody, and nothing saved, since repositories share few crates at one version.

</details>

**Which worktrees the shared server holds changes only while nobody asks, and nobody asks until it is settled again** (`2026-12-25-questions-hold-the-server-still`)

<details><summary>the decision, why, and what was rejected</summary>

One lock with a time limit and fair turns (parking_lot's RwLock) keeps the rule: who asks holds it for reading, who changes what is held has it alone and goes over into its own question without letting go. The server is settled when it has read all it holds and sorted their files; only a settled one is asked. All who wait to join come in with one change. A change that fails halfway ends the server. Only a compiler's check runs beside the lock, and its findings count only when the server read nothing anew meanwhile. The states and who may change them are one page, src/shared-states.md: a change to the design changes the page first.

*Why.* Four reviews in a row each found a real fault, each time an order of joining, leaving, checking and asking that nobody had thought of; the last: a worktree that left and came back after another joined was told that a function there does not exist. The Top asked for the states on one page, and for the design to become simple if the page did not. It did not: whether an answer was good hung on seven facts kept apart (calls under way, how often let go, what is held, sorted, left, given up, unsettled). With the rule, four of them are gone, and joining, leaving and being half read are states nobody who asks can meet.

*Rejected.* Going on with a proof and a flag for each order found: the next one is found by an agent. A server that nobody leaves, ended when all its worktrees are unused: worktrees are deleted every hour, and a missing one keeps later ones out. The standard library's lock: no time limit, so a hung server would hold up everybody for ever. Holding the lock during a check too: a new worktree would wait minutes for another's compiler.

</details>

**Rust has one server per repository and no other way: the bridge per workspace and its switch (--share off) are taken out** (`2026-12-28-no-bridge-per-workspace-for-rust`)

<details><summary>the decision, why, and what was rejected</summary>

The broker always answers Rust itself, from one rust-analyzer per repository. The switch rust-ide-broker --share, the variable RUST_IDE_BROKER_SHARED, the mark in the state folder and the field shared of the status are gone. The bridge stays for the other languages. edit_file sent to the broker by fronts from before 0.2.0 stays answered while such sessions live.

*Why.* A day of real use held (research one-server-day-of-use): quicker than the bridge, no wrong answer found, and the waits left over a minute come from first starts on a full machine and from the front's one call at a time, neither of which the old way does better. Two ways cost every proof twice.

*Rejected.* Keeping the switch until the waits are gone: the old way waits longer. Taking the bridge out as a whole: TOML, Nix, JSON, YAML, Markdown and shell are answered through it.

</details>

## What holds and what changes from the first draft

The first draft (2026-12-03, superseded) had the right parts and most of the right choices. What the ways changed is where facts live and who answers for them: versions, places and figures written into prose became questions asked of their owners; a build that ran at a session's start moved to install; settings the draft hoped one file could hold turned out, read from source, to need one file and no client options; and every process, folder and branch it makes got an owner and an end.

| | Moved by | The first draft | Now |
|---|---|---|---|
| kept | none | Zed as the author's window, rust-analyzer as the engine, a bridge beside them for agents until ACP's LSP proxy lands | The same three parts and the same end: when agents can ask Zed's own rust-analyzer, the bridge goes |
| changed | state-is-a-record | The whole design in one long decision, in prose | Rows: parts, their answers and links, limits, proofs, questions, these changes, five decisions; DESIGN.md rendered from them by tad q design and kept fresh by make verify |
| added | eleven-questions | - | Each of 14 parts answers the same questions (which, what, where, who answers, how to ask, where from, why, what it touches, still true and who ends it, who may change it, how known); a cell nobody can answer says so |
| changed | one-owner | A flake pins nixpkgs (kept), but the draft's text and rows named versions (478c831, rust-analyzer 2026-11-23, mcp-language-server 0.1.1) and plugin.json carried one | flake.lock is the only owner of a version; it is asked (nix flake metadata, nix eval, the binary's --version), and no row, README, brief or plugin.json writes one |
| added | place-declared | Places typed in prose (~/.local/share/rust-ide-one/, the user's ~/.config/nix) | Each place has one declarer that launchers and checks ask: the install app for the gc root, Claude Code for the plugin and the worktree, ideal-agent's build home for build folders |
| changed | from-the-thing | The launcher runs nix run at each start (the set-aside code); a one-time build was 'the likely cure' | Built at install into the gc root, only run from it: a session's start builds nothing (Claude Code's start timeout is 30 s); what runs is asked of the installed binary |
| changed | one-owner | One rust-analyzer.toml both read, found through 'the user config path the flake sets' - untested; else render both clients' options | Read from source: the bridge cannot carry options and a client's global options beat the user file. So: one file as rust-analyzer's user settings through a wrapper setting XDG_CONFIG_HOME, and no client sends options - checked |
| changed | from-the-thing | A test asks rust-analyzer, started as each client would, for its effective configuration and compares | rust-analyzer cannot be asked its configuration; the proof asks behaviour instead (a clippy lint through each client), and the missing question goes up as an item (rust-ide-effective-config) |
| changed | from-the-thing | mcp-language-server as it is; its gaps for upstream | mcp-language-server with its open fixes carried (exit on EOF, fresh buffers - it can corrupt a file edited after it was opened); rust-analyzer-mcp tried on the same proofs, for readiness asked of the thing |
| changed | from-the-thing | Ask again a few times, then cargo check and grep on a qualified name | The same, named a workaround with its item until the bridge answers readiness itself; the trial bridge refuses while rust-analyzer loads |
| changed | limits-owned | The launcher runs the bridge so that it ends with its session | Owner: its session; end: its input closes (carried patch); measure: bridges whose session is gone |
| changed | limits-owned | One bridge per working worktree is the budget | The per-bridge figure is the composition's, with its day; the count at once is orchestration's, against a budget the lab's keeper sets - asked of the author (question memory-budget) |
| changed | limits-owned | Each bridge its own CARGO_TARGET_DIR | Kept, placed in ideal-agent's build home per worktree, and ended with its worktree (whose step: question target-dir-ends) |
| changed | age-and-source | Figures inline: 1.6-1.7 GB, 2.8 GB, 6.6 s | Each figure is a row with its day and its source; the document shows them with their age |
| kept | none | tests/ide_rename.rs stays in ideal-agent, run with RUST_IDE at a checkout | Kept: it is the proof agents meet; the composition's own proofs live in its tests/, in Rust |
| changed | one-owner | The lab side of Zed is the composition's own build, installed by the lab's keeper | Local Zed on the lab now (rust-ide-zed, composition settings, the host's GPU); the remote server stays declared (the same zed-settings as host settings) and is not installed |
| kept | none | Pins move only by nix flake update on a branch that lands when the proofs pass; a timer can open it weekly | Kept; the branch has an owner and an end (limit pin-move-branch); the timer waits on the author (question pin-move-timer) |
| kept | declared-shape | A row in ideal-agent's tools table: what it models and how to ask it | Kept, with the answer's shape named (MCP tools/list) and no version in the row; made by ideal-agent's owner (backlog rust-ide-tools-table-row) |
| kept | none | A flake, built as a user; flakes turned on by a user-level setting or a flag; nothing system-wide, no root | Kept |

## Each part, and what it answers

Every part is asked the same eleven questions (one-research's, for every new thing). A cell says how the answer is had: asked of its owner in a shape it declares, declared once as data, only as text, nobody, or not known yet. A mark in italics is what this design makes it; a plain one was read from a source or tried on the lab. What a part touches is drawn from the links, never typed twice. Open a part below for its answers, the stage each comes from and how it was checked.

| Part | which | what | where | whose | ask | whence | why | until | may | proof |
|---|---|---|---|---|---|---|---|---|---|---|
| rust-analyzer, the engine | *asked* | asked | *declared* | *declared* | asked | *asked* | declared | *asked* | *declared* | asked |
| rust-analyzer's settings | *declared* | declared | *declared* | *declared* | ? | *declared* | *declared* | *declared* | *declared* | *?* |
| The flake (pins and builds) | *declared* | *asked* | *declared* | *declared* | *asked* | *asked* | *declared* | *asked* | *declared* | *?* |
| The built composition on a machine | *asked* | *asked* | *declared* | *declared* | *asked* | *asked* | *declared* | *asked* | *declared* | *?* |
| The agent bridge | *asked* | asked | *declared* | declared | asked | *declared* | declared | text | *declared* | asked |
| The Claude Code plugin | declared | declared | asked | *declared* | asked | declared | declared | asked | *declared* | *?* |
| Claude Code's LSP tool | asked | declared | declared | declared | asked | *declared* | declared | declared | declared | ? |
| An agent's session | asked | declared | asked | declared | asked | declared | declared | asked | declared | asked |
| A worktree's build folder | *declared* | asked | *declared* | *declared* | asked | asked | declared | *?* | *declared* | *?* |
| The Rust toolchain | asked | asked | asked | declared | asked | asked | *declared* | asked | declared | *?* |
| Zed, the author's window | asked | declared | asked | declared | text | asked | declared | declared | declared | ? |
| Zed's remote server on the lab | asked | declared | declared | declared | asked | declared | declared | NOBODY | *declared* | *?* |
| The author | declared | declared | ? | declared | declared | declared | declared | declared | declared | declared |
| A pin move | *asked* | *asked* | *declared* | *declared* | *asked* | *declared* | *declared* | *declared* | *declared* | *?* |

*asked: asked of its owner in a declared shape. declared: written once as data its owner reads. text: only as text to read or parse. NOBODY: nobody answers. ?: not known yet.*

### rust-analyzer, the engine

The language server that knows Rust's names, types and references in a workspace; the one engine the author's window and every agent ask

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | The binary in the gc root: rust-analyzer --version, run from there - the release the clients actually start | asked | the live process | designed 2026-12-03 |
| What are you? | A language server speaking LSP: its capabilities are what it answers to initialize | asked | the live process | read 2026-12-03 (rust-ide-design-after-ways) |
| Where are you? | In the built composition (the gc root); one process per client per workspace on the machine where the workspace is | declared | in place on the machine | designed 2026-12-03 |
| Who answers for you? | rust-lang/rust-analyzer makes it; flake.lock decides which build we run | declared | the pin | designed 2026-12-03 |
| How do I ask you? | Over LSP, by a client: the bridge, Claude Code's LSP tool, Zed. Its effective settings cannot be asked (only read from its log as text): the gap, backlog rust-ide-effective-config | asked | the live process | read 2026-12-03 (rust-ide-design-after-ways) |
| Where did you come from? | nixpkgs' build of a rust-analyzer weekly tag, at the locked revision: nix eval .#packages.SYSTEM.rust-analyzer.src | asked | the pin | designed 2026-12-03 |
| Why are you here? | It knows which name is which: decision 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server | declared | what is written | read 2026-12-03 |
| What do you touch? | It reads rust-analyzer's settings; builds checks into A worktree's build folder; runs cargo check and expands macros with The Rust toolchain. Touched by: The built composition on a machine holds the binary of; The agent bridge starts and speaks LSP to; Claude Code's LSP tool starts and speaks LSP to; Zed's remote server on the lab starts and speaks LSP to. | links | - | - |
| Are you still true, and who ends you? | A process lives as long as the client that started it; the bridge's ends with its session (limit bridge-lifetime). A build is current until a pin move lands | asked | the live process | designed 2026-12-03 |
| Who may change you? | Changed only by a pin move; never installed by hand or system-wide | declared | the pin | designed 2026-12-03 |
| How do we know? | Proof ide-rename: renamed the 4 real uses of a name with 20 text hits, cargo check clean (2026-12-02, against the stand-in) | asked | the live process | run 2026-12-02 (rust-ide-rename-measured) |

</details>

### rust-analyzer's settings

The one set of rust-analyzer settings (check command, features, cargo options) every client's rust-analyzer runs with

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | settings/rust-analyzer.toml in grenudi/rust-ide-one at a commit | declared | what is written | designed 2026-12-03 |
| What are you? | rust-analyzer's user configuration file (TOML); which options it supports is work in progress upstream (question ra-toml-options) | declared | what is written | read 2026-12-03 (rust-analyzer-config-rs) |
| Where are you? | Built into a store directory the flake owns; the rust-analyzer wrapper points XDG_CONFIG_HOME there for rust-analyzer alone | declared | what was built | designed 2026-12-03 |
| Who answers for you? | rust-ide-one-builder; the one owner of rust-analyzer's settings for every client - no client carries options | declared | what is written | designed 2026-12-03 |
| How do I ask you? | What rust-analyzer took from it cannot be asked; its effect can: a setting's visible behaviour through each client (proof one-settings) | unknown | the live process | read 2026-12-03 (rust-analyzer-config-rs) |
| Where did you come from? | Written by the builder from what the author and agents need (clippy as the check, to start) | declared | what is written | designed 2026-12-03 |
| Why are you here? | Decision 2026-12-03-every-answer-from-its-owner: the author's Zed and every agent see the same diagnostics | declared | what is written | designed 2026-12-03 |
| What do you touch? | - Touched by: rust-analyzer, the engine reads. | links | - | - |
| Are you still true, and who ends you? | Current as on main; a rust-analyzer started before a change keeps the old settings until restarted (it watches the file - not checked) | declared | what is written | designed 2026-12-03 |
| Who may change you? | rust-ide-one-builder, by a branch landed with land | declared | what is written | designed 2026-12-03 |
| How do we know? | Not yet: proof one-settings and check no-client-options | unknown | - | designed 2026-12-03 |

</details>

### The flake (pins and builds)

flake.nix and flake.lock in grenudi/rust-ide-one: which nixpkgs, hence which rust-analyzer, bridge and Zed, and how each is built; the one owner of every version in the composition

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | The flake of grenudi/rust-ide-one at a commit of main; the commit is its identity | declared | what is written | designed 2026-12-03 |
| What are you? | A nix flake; its outputs (the packages rust-analyzer, bridge, zed-settings, later zed, and an install app) are its declared shape: nix flake show --json | asked | what is written | designed 2026-12-03 |
| Where are you? | flake.nix and flake.lock at the root of grenudi/rust-ide-one | declared | what is written | designed 2026-12-03 |
| Who answers for you? | rust-ide-one-builder keeps it; flake.lock is the one owner of every version in the composition - no row, README, brief or settings file names one | declared | the pin | designed 2026-12-03 |
| How do I ask you? | nix flake metadata --json (the locked nixpkgs revision and its date); nix eval --json .#packages.SYSTEM.NAME.version for one part | asked | the pin | designed 2026-12-03 |
| Where did you come from? | NixOS/nixpkgs at the locked revision; the builder writes flake.nix from this design | asked | the pin | designed 2026-12-03 |
| Why are you here? | Decision 2026-12-03-every-answer-from-its-owner: one place for every version and every build, so Zed and the agents cannot run two different rust-analyzers | declared | what is written | designed 2026-12-03 |
| What do you touch? | It is built into, by nix build into the gc root The built composition on a machine. Touched by: A pin move changes flake.lock of. | links | - | - |
| Are you still true, and who ends you? | True until a pin move lands a new flake.lock on main (git log -- flake.lock); nothing ends it, a later lock replaces it | asked | the pin | designed 2026-12-03 |
| Who may change you? | rust-ide-one-builder, by a branch landed with land; a pin only by a pin move | declared | what is written | designed 2026-12-03 |
| How do we know? | Not yet: the proofs run on its built outputs once they exist (proofs ide-rename, one-settings) | unknown | - | designed 2026-12-03 |

</details>

### The built composition on a machine

The composition built by nix and held by a gc root at one declared place per user: the binaries every session and the author's window start, never built at a session's start

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | The nix store path the gc root points at: one per build, its hash is its identity (readlink of the gc root) | asked | in place on the machine | designed 2026-12-03 |
| What are you? | The flake's packages, built: nix path-info --json of the gc root lists what it holds | asked | in place on the machine | designed 2026-12-03 |
| Where are you? | One gc root per user, at the place the flake's install app declares once (under the user's XDG data home); every launcher asks the flake for it, none types it | declared | what is written | designed 2026-12-03 |
| Who answers for you? | On the lab: the lab's keeper installs it (decision 2026-12-02-composition-is-rust-ide-one); on another machine, its user | declared | in place on the machine | designed 2026-12-03 |
| How do I ask you? | nix path-info --json and the binaries' own --version, run from the gc root - the stage that is actually started | asked | in place on the machine | designed 2026-12-03 |
| Where did you come from? | nix build of the flake at a commit, by the install app; nix-store --query --deriver names the derivation it came from | asked | what was built | designed 2026-12-03 |
| Why are you here? | So nothing is built when a session starts: a session's start only execs what is installed (decision 2026-12-03-every-answer-from-its-owner) | declared | what is written | designed 2026-12-03 |
| What do you touch? | It holds the binary of rust-analyzer, the engine; holds the binary of The agent bridge. Touched by: The flake (pins and builds) is built into, by nix build into the gc root. | links | - | - |
| Are you still true, and who ends you? | Current while the gc root points at the build of main's flake.lock; the install app replaces the root on a pin move, and the old closure goes at the lab keeper's next garbage collection (limit gc-root) | asked | in place on the machine | designed 2026-12-03 |
| Who may change you? | The install app run by the machine's keeper; never by hand, never system-wide, never with root | declared | in place on the machine | designed 2026-12-03 |
| How do we know? | Not yet: proof installed-is-main compares the gc root's derivation with main's flake | unknown | - | designed 2026-12-03 |

</details>

### The agent bridge

mcp-language-server started with the built rust-analyzer for one worktree: rename, references, definition, hover, diagnostics as MCP tools for one agent session

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | One process per agent session and worktree: its parent is the session's Claude Code, its workspace CLAUDE_PROJECT_DIR | asked | an agent's session | designed 2026-12-03 |
| What are you? | An MCP server over stdio; its tools are what MCP tools/list answers (today rename_symbol, references, definition, hover, diagnostics, edit_file) | asked | the live process | read 2026-12-03 (rust-ide-design-after-ways) |
| Where are you? | Its binary in the gc root; it runs on the machine of the session, in the session's worktree | declared | in place on the machine | designed 2026-12-03 |
| Who answers for you? | isaacphi/mcp-language-server makes it (unmaintained since 2025-06); our flake carries two patches on it (decision 2026-12-03-the-bridge-patched-then-tried) | declared | the pin | read 2026-12-03 (rust-ide-design-after-ways) |
| How do I ask you? | MCP over stdio: tools/list, then tools/call | asked | an agent's session | run 2026-12-02 (rust-ide-rename-measured) |
| Where did you come from? | nixpkgs' build at the locked revision, with the carried patches applied by the flake | declared | the pin | designed 2026-12-03 |
| Why are you here? | Agents rename and navigate by rust-analyzer instead of grep until Zed's ACP LSP proxy lets them use Zed's own | declared | what is written | read 2026-12-03 |
| What do you touch? | It starts and speaks LSP to rust-analyzer, the engine. Touched by: The built composition on a machine holds the binary of; The Claude Code plugin starts, through its launcher, from the built composition; An agent's session asks over MCP; its end ends it. | links | - | - |
| Are you still true, and who ends you? | Should end when its session's input closes; today it does not (seen 2026-12-02; PR #140 carried as the fix) | text | the live process | run 2026-12-02 (rust-ide-rename-measured,mcp-language-server-pr-140) |
| Who may change you? | Its session alone asks it; it edits only that worktree's files | declared | an agent's session | designed 2026-12-03 |
| How do we know? | Proof ide-rename passed through it (stand-in, 2026-12-02); the stale-buffer case and its exit not yet (proofs rename-after-edit, bridge-ends) | asked | an agent's session | run 2026-12-02 (rust-ide-rename-measured) |

</details>

### The Claude Code plugin

What an agent installs once: its .mcp.json starts the bridge for the session's project through one launcher, and lspServers gives Claude Code's LSP tool the same rust-analyzer

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | rust-ide-one in the marketplace of grenudi/rust-ide-one, at a commit | declared | what is written | read 2026-12-03 (claude-code-plugins-reference) |
| What are you? | A Claude Code plugin: plugin.json (with lspServers), .mcp.json (server rust), one launcher | declared | what is written | read 2026-12-03 (claude-code-plugins-reference) |
| Where are you? | Claude Code's plugin folder, given to it as CLAUDE_PLUGIN_ROOT | asked | in place on the machine | read 2026-12-03 (claude-code-plugins-reference) |
| Who answers for you? | rust-ide-one-builder | declared | what is written | designed 2026-12-03 |
| How do I ask you? | Claude Code's plugin list; its servers by MCP | asked | an agent's session | read 2026-12-03 (claude-code-plugins-reference) |
| Where did you come from? | Installed once per user: /plugin marketplace add grenudi/rust-ide-one, then install | declared | what is written | read 2026-12-03 |
| Why are you here? | So every agent gets the bridge and the LSP tool, for its own worktree, without setup | declared | what is written | read 2026-12-03 |
| What do you touch? | It starts, through its launcher, from the built composition The agent bridge; declares rust-analyzer for, in lspServers Claude Code's LSP tool. Touched by: An agent's session loads. | links | - | - |
| Are you still true, and who ends you? | Until uninstalled or updated by Claude Code's plugin update | asked | in place on the machine | read 2026-12-03 |
| Who may change you? | rust-ide-one-builder changes it; each user installs it | declared | what is written | designed 2026-12-03 |
| How do we know? | Not yet: proof plugin-starts (its launcher answers initialize within the start timeout, from the installed build) | unknown | - | designed 2026-12-03 |

</details>

### Claude Code's LSP tool

Claude Code's own language-server client: definition, references, hover, symbols and diagnostics after each edit, read-only - no rename

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | The rust-analyzer process Claude Code starts for the session from the plugin's lspServers | asked | an agent's session | read 2026-12-03 (claude-code-plugins-reference) |
| What are you? | Claude Code's LSP client: definition, references, hover, symbols, implementations, call hierarchy, diagnostics after edits - no rename | declared | an agent's session | read 2026-12-03 (claude-code-plugins-reference) |
| Where are you? | Inside the agent's Claude Code, on the session's machine | declared | an agent's session | read 2026-12-03 |
| Who answers for you? | Anthropic's Claude Code; we declare only which server it starts | declared | an agent's session | read 2026-12-03 |
| How do I ask you? | The agent's LSP tool | asked | an agent's session | read 2026-12-03 |
| Where did you come from? | The plugin's lspServers: the rust-analyzer wrapper, no initializationOptions, no settings | declared | what is written | designed 2026-12-03 |
| Why are you here? | Reading and diagnostics after every edit, without a cargo run | declared | what is written | read 2026-12-03 |
| What do you touch? | It starts and speaks LSP to rust-analyzer, the engine. Touched by: The Claude Code plugin declares rust-analyzer for, in lspServers; An agent's session asks. | links | - | - |
| Are you still true, and who ends you? | Ends with the session (Claude Code's shutdownTimeout) | declared | an agent's session | read 2026-12-03 |
| Who may change you? | The session | declared | an agent's session | read 2026-12-03 |
| How do we know? | Never run against this composition (question lsp-tool-run) | unknown | - | read 2026-12-03 |

</details>

### An agent's session

A Claude Code session working in one worktree: it starts the bridge, asks it, and its end is the bridge's end

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | A Claude Code session id; its worktree is the project directory Claude Code gives the plugin | asked | an agent's session | read 2026-12-03 (claude-code-code-intelligence) |
| What are you? | A Claude Code session with a role from ideal-agent; it asks the bridge and the LSP tool, edits, runs cargo | declared | an agent's session | read 2026-12-03 |
| Where are you? | Its worktree, from ideal-agent's branch (the worktree home); Claude Code hands it to the plugin as the project directory | asked | an agent's session | read 2026-12-03 |
| Who answers for you? | The session that started it (the Top, an orchestrator), by ideal-agent's roles | declared | an agent's session | read 2026-12-03 |
| How do I ask you? | Through the Claude Code app: list_sessions and its messages; nothing of the IDE asks it | asked | an agent's session | read 2026-12-03 |
| Where did you come from? | Started with a brief by another session or the author | declared | an agent's session | read 2026-12-03 |
| Why are you here? | Its brief | declared | an agent's session | read 2026-12-03 |
| What do you touch? | It asks over MCP; its end ends it The agent bridge; loads The Claude Code plugin; asks Claude Code's LSP tool. | links | - | - |
| Are you still true, and who ends you? | Ends when it is archived or stopped; its end closes the bridge's input, which must end the bridge (limit bridge-lifetime) | asked | an agent's session | read 2026-12-03 |
| Who may change you? | The author and the session that started it | declared | an agent's session | read 2026-12-03 |
| How do we know? | Its transcript and what it landed | asked | an agent's session | read 2026-12-03 |

</details>

### A worktree's build folder

The cargo target directory rust-analyzer's checks build into for one worktree; two bridges on one failed, so one per worktree

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | Named by the worktree it serves: one per worktree | declared | what is written | designed 2026-12-03 |
| What are you? | A cargo target directory; cargo metadata --format-version 1 reports target_directory, the one answer of where cargo builds | asked | what was built | read 2026-12-03 |
| Where are you? | Under the build home ideal-agent's homes declare (AGENT_BUILD), per worktree; the launcher sets CARGO_TARGET_DIR from that declaration, and cargo metadata confirms it | declared | an agent's session | designed 2026-12-03 |
| Who answers for you? | The worktree's session | declared | an agent's session | designed 2026-12-03 |
| How do I ask you? | cargo metadata (target_directory); its size by du in the patrol's round | asked | what was built | read 2026-12-03 |
| Where did you come from? | Made by cargo at the first check rust-analyzer runs | asked | what was built | read 2026-12-03 |
| Why are you here? | Two bridges on one target dir failed (measured 2026-12-02): each worktree builds alone | declared | what is written | run 2026-12-02 (rust-ide-rename-measured) |
| What do you touch? | - Touched by: rust-analyzer, the engine builds checks into. | links | - | - |
| Are you still true, and who ends you? | It should end with its worktree; who removes it when the worktree is removed is not settled (question target-dir-ends) | unknown | - | designed 2026-12-03 |
| Who may change you? | cargo and rust-analyzer run by the session; nobody else writes there | declared | an agent's session | designed 2026-12-03 |
| How do we know? | Not yet: the bridge proof reads cargo metadata's target_directory under the bridge | unknown | - | designed 2026-12-03 |

</details>

### The Rust toolchain

cargo, rustc and rust-src that rust-analyzer runs checks and expands macros with: the project's own (rust-toolchain.toml or the host's rustup), not the composition's

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | rustc -vV (its release and commit hash), run in the workspace - the toolchain rustup picks there | asked | in place on the machine | read 2026-12-03 |
| What are you? | cargo, rustc, rust-src; rustc --print sysroot names the sysroot rust-analyzer reads std from | asked | in place on the machine | read 2026-12-03 |
| Where are you? | The project's rust-toolchain.toml if it has one, else the host's rustup default; rustup show active-toolchain answers | asked | in place on the machine | read 2026-12-03 |
| Who answers for you? | The project (its rust-toolchain.toml), not the composition: the composition pins rust-analyzer only | declared | what is written | read 2026-12-03 |
| How do I ask you? | rustup show active-toolchain, rustc -vV, in the workspace | asked | in place on the machine | read 2026-12-03 |
| Where did you come from? | rustup, from the Rust project's releases | asked | in place on the machine | read 2026-12-03 |
| Why are you here? | Decision 2026-12-03-every-answer-from-its-owner: the project owns which Rust it builds with; the composition does not override it | declared | what is written | designed 2026-12-03 |
| What do you touch? | - Touched by: rust-analyzer, the engine runs cargo check and expands macros with. | links | - | - |
| Are you still true, and who ends you? | Until rustup or the project's file changes it | asked | in place on the machine | read 2026-12-03 |
| Who may change you? | The project's keeper, and the user's rustup | declared | in place on the machine | read 2026-12-03 |
| How do we know? | Whether the pinned rust-analyzer works with every project's toolchain is not known yet (question toolchain-skew) | unknown | - | designed 2026-12-03 |

</details>

### Zed, the author's window

The editor the author reads, edits and watches agents' work in: on the lab machine itself today (installed by the composition, rust-ide-zed), or as a window on another machine over SSH with Zed's remote server on the lab; either way it starts the composition's rust-analyzer

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | Zed's version, from Zed itself (About Zed, zed --version) | asked | the live process | read 2026-12-03 (rust-ide-design-after-ways) |
| What are you? | An editor; local on the lab machine today (the composition's rust-ide-zed command, its own data folder, the composition's settings), or a window elsewhere with remote development | declared | in place on the machine | read 2026-12-03 |
| Where are you? | Local: the lab machine the author works on, ~/.local/bin/rust-ide-zed linked to the gc root's command by the install app. Remote: his own machine, not installed (question author-machine answered: the lab itself for now) | asked | in place on the machine | read 2026-12-03 |
| Who answers for you? | Zed Industries makes it; the install app installs it from the composition; the author runs it (decisions 2026-12-03-zed-local-now-remote-kept, 2026-12-03-zed-server-follows-the-client) | declared | in place on the machine | read 2026-12-03 |
| How do I ask you? | Through its window; nothing asks it in a declared shape | text | the live process | read 2026-12-03 |
| Where did you come from? | nixpkgs' zed-editor at the locked revision - an upstream stable release until the rhizcut: nix eval --raw .#packages.SYSTEM.zed.version | asked | the pin | read 2026-12-03 |
| Why are you here? | The author's window (decision 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server) | declared | what is written | read 2026-12-03 |
| What do you touch? | It opens the lab project through Zed's remote server on the lab. Touched by: The author works in. | links | - | - |
| Are you still true, and who ends you? | Local: until a pin move lands (auto_update is off). Remote: until its own update, which changes the lab server it needs | declared | in place on the machine | read 2026-12-03 |
| Who may change you? | The author | declared | in place on the machine | read 2026-12-03 |
| How do we know? | Local, 2026-12-03: opened on the GTX 1080 and started the composition's rust-analyzer wrapper (research rust-ide-zed-on-the-lab-measured); whether he sees agents' edits live is not measured (proof author-sees-edit) | unknown | the live process | read 2026-12-03 |

</details>

### Zed's remote server on the lab

The headless half of Zed that runs on the lab for a remote project: it starts rust-analyzer, terminals and tasks there

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | ~/.zed_server/zed-remote-server-CHANNEL-VERSION on the lab: its name is its version, and it must equal the client's | asked | in place on the machine | read 2026-12-03 (rust-ide-design-after-ways) |
| What are you? | Zed's headless half: language servers, terminals and tasks of a remote project run in it | declared | the live process | read 2026-12-03 (rust-ide-design-after-ways) |
| Where are you? | ~/.zed_server of the lab user, where Zed puts it | declared | in place on the machine | read 2026-12-03 (rust-ide-design-after-ways) |
| Who answers for you? | Zed: it fetches the server matching the client (decision 2026-12-03-zed-server-follows-the-client) | declared | in place on the machine | read 2026-12-03 (rust-ide-design-after-ways) |
| How do I ask you? | zed-remote-server-... version | asked | in place on the machine | read 2026-12-03 (rust-ide-design-after-ways) |
| Where did you come from? | Downloaded by Zed on the lab, or uploaded from the client (upload_binary_over_ssh) | declared | in place on the machine | read 2026-12-03 (rust-ide-design-after-ways) |
| Why are you here? | rust-analyzer runs where the code is: on the lab | declared | what is written | read 2026-12-03 |
| What do you touch? | It starts and speaks LSP to rust-analyzer, the engine. Touched by: Zed, the author's window opens the lab project through. | links | - | - |
| Are you still true, and who ends you? | One stays per client version; nobody removes the old ones (limit zed-servers) | nobody | in place on the machine | read 2026-12-03 |
| Who may change you? | Zed; its settings on the lab are the composition's (rust-analyzer's path only), written by the install app | declared | in place on the machine | designed 2026-12-03 |
| How do we know? | Not yet: proof author-sees-edit | unknown | - | designed 2026-12-03 |

</details>

### The author

The person the IDE is for: he works in Zed and reviews what agents did

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | grenudi | declared | - | read 2026-12-03 |
| What are you? | The person who owns the projects and decides | declared | - | read 2026-12-03 |
| Where are you? | At his own machine; which machine and system his Zed runs on is not recorded (question author-machine) | unknown | - | read 2026-12-03 |
| Who answers for you? | Himself | declared | - | read 2026-12-03 |
| How do I ask you? | Through the Top Coordinator, in the Claude app | declared | - | read 2026-12-03 |
| Where did you come from? | - | declared | - | read 2026-12-03 |
| Why are you here? | His words, as turns in this base | declared | - | read 2026-12-03 |
| What do you touch? | It works in Zed, the author's window. | links | - | - |
| Are you still true, and who ends you? | - | declared | - | read 2026-12-03 |
| Who may change you? | Everything; nothing upstream, system-wide or with root without his word | declared | - | read 2026-12-03 |
| How do we know? | His turns, recorded verbatim with the moment | declared | - | read 2026-12-03 |

</details>

### A pin move

A new nixpkgs (and so rust-analyzer, bridge, Zed) arriving: a branch from nix flake update that lands only when the proofs pass on it

<details><summary>its answers</summary>

| Question | Answer | Form | Stage | Checked |
|---|---|---|---|---|
| Which one are you? | Its branch, and the nixpkgs revision its flake.lock names | asked | what is written | designed 2026-12-03 |
| What are you? | A changed flake.lock: git diff of it, and nix flake metadata --json on the branch | asked | the pin | designed 2026-12-03 |
| Where are you? | A branch of grenudi/rust-ide-one named for the role and the move (builder/pin-YYYY-MM-DD) | declared | what is written | designed 2026-12-03 |
| Who answers for you? | rust-ide-one-builder | declared | what is written | designed 2026-12-03 |
| How do I ask you? | gh pr list for its pull request and gh pr checks for the proofs | asked | what is written | designed 2026-12-03 |
| Where did you come from? | nix flake update, run on a branch - by the builder, later by a weekly timer (question pin-move-timer) | declared | what is written | designed 2026-12-03 |
| Why are you here? | rust-analyzer moves weekly; the composition follows it only when the proofs pass | declared | what is written | designed 2026-12-03 |
| What do you touch? | It changes flake.lock of The flake (pins and builds). | links | - | - |
| Are you still true, and who ends you? | Ends when it lands (the proofs pass) or is closed with the failing proof recorded (limit pin-move-branch) | declared | what is written | designed 2026-12-03 |
| Who may change you? | rust-ide-one-builder lands it with land | declared | what is written | designed 2026-12-03 |
| How do we know? | Proofs ide-rename and one-settings, run on the branch's build | unknown | - | designed 2026-12-03 |

</details>

## Limits and lifetimes

Anything the composition makes that is finite or temporary - a process, memory, a folder, a branch, the store - has an owner, an end and a measure. A known value always carries the day it was seen and where; where nothing has been measured, it says not known yet.

| What is finite | Part | Owner | Ends | Measured by | Known |
|---|---|---|---|---|---|
| Nix store space held by the gc root; each pin move adds a closure | The built composition on a machine | The install app on that machine (one gc root per user) | Replaced at each pin move; the old closure freed at the lab keeper's next garbage collection | nix path-info -S of the gc root's closure | not known yet |
| Cargo build folders of the bridges, one per project, under ~/.cache/rust-ide-one/bridges | The agent bridge | the broker | not decided yet: backlog rust-ide-bridge-build-folders-end | du on the folder; not measured yet | not known yet |
| A bridge process and its rust-analyzer, one per working session | The agent bridge | The agent session that started it | When the session's input to it closes - the carried patch (PR #140) makes it exit then | Bridges whose parent session is gone, counted from the process table | A bridge stayed after its input closed (2026-12-02, rust-ide-rename-measured) |
| Memory: every bridge with its server, on the lab's 31 GB (and 31 GB of zram) shared with the lanes' builds; systemd-oomd ends the whole app's cgroup past 90 percent | The agent bridge | The bridge broker (src/broker.rs): one machine-wide budget, RUST_IDE_BROKER_MEMORY_MIB (8192 MiB by default; the lab keeper's number to set, with the author's word) | Each bridge: after 20 idle minutes, or when the budget needs its room (the idle longest first), or with the broker; the broker after 5 minutes of holding nothing | bridges.json (budget, used, each bridge's memory, idle and age, every 5 s) and rust-ide-broker --status; the memory log, a line per start, stop and the 20 s mark, with the server's name | lab-tools: rust-analyzer 1.85 GB peak, the family 1.9-2.0 GB steady and 2.9 GB proportional with clippy running; one-crate fixture 0.6 GB; the declared estimates for a bridge about to start: rust-analyzer 2000 MiB, the others 150-300 (2026-12-03, rust-ide-memory-kill-and-broker) |
| Time: Claude Code waits 30 s by default (MCP_TIMEOUT) for an MCP server to start | The Claude Code plugin | Claude Code owns the limit; the composition keeps under it by never building at start | - | Proof plugin-starts: time from launch to the bridge's answer to initialize, from the installed build | 6.6 s for the whole rename test, warm (2026-12-02, rust-ide-composition-looked-around) |
| Disk: one cargo build folder per worktree | A worktree's build folder | The worktree's session; the place is the build home ideal-agent declares | With its worktree - by whoever removes the worktree (question target-dir-ends) | Size of the build home per worktree, and folders whose worktree is gone | not known yet |
| Zed's auto_install_extensions takes extension ids only (true or false), never a version: an extension is whatever Zed's store gives at install | Zed, the author's window | rust-ide-one builder (Zed upstream decides what the setting takes) | when Zed's setting takes a version, or the composition ships the extensions itself (a rung-2 step, not needed now) | the extension versions in the data folder's extensions/installed/*/extension.toml, read by hand; no check watches them yet | not known yet |
| Zed windows open on the author's screen: one per run that opened one and did not close it | Zed, the author's window | the run that opened it (recorded in ~/.local/state/rust-ide-one/windows.json) | its run's rust-ide-zed --close-mine, at the latest at the end of the run; the patrol shows what an ended run left (rust-ide-zed --windows) | rust-ide-zed --windows: each open window with owner, path and age | not known yet |
| Disk: one Zed remote server per client version, in the lab user's ~/.zed_server | Zed's remote server on the lab | Nobody yet: Zed adds them and removes none | Not known yet - a limit nobody owns | Size and count of ~/.zed_server's servers | not known yet |
| A branch from nix flake update | A pin move | rust-ide-one-builder | Lands when the proofs pass on it; else closed within a week, its failing proof recorded | Open pin-move branches older than a week (gh pr list) | not known yet |

## The proofs

The design counts as done only where a test shows it. Each proof asks the stage it speaks of - the running bridge, the installed build, the files the flake writes - and lives in its owner's repository, in Rust. One passes today against the research's stand-in; the rest are the builder's first work, written to fail first.

| Proof | It shows | Asks | Lives in | Stands | Proves done |
|---|---|---|---|---|---|
| `ide-rename` | Renaming one of two functions named read through the composition changes exactly its uses, and cargo check passes | what was built | grenudi/ideal-agent tests/ide_rename.rs (ignored; passes with RUST_IDE at the stand-in) | ignored (2026-12-02) | `rust-ide-agent-bridge` |
| `no-client-options` | No client carries rust-analyzer options: Zed's settings and the plugin's lspServers name only the wrapper | what is written | grenudi/rust-ide-one tests/, Rust, reading the files the flake builds | passing (2026-12-03) | `rust-ide-repository` |
| `one-settings` | A setting with a visible effect (check.command = clippy) shows a clippy lint through each client that starts the wrapper: the bridge, Claude Code's lspServers, Zed's binary.path | the live process | grenudi/rust-ide-one tests/, Rust | passing (2026-12-03) | `rust-ide-repository` |
| `pin-timer` | The composition keeps a weekly user timer for the pin move: valid units, a service that runs the installed job, linked by the install app | in place on the machine | grenudi/rust-ide-one tests/pin_timer.rs, Rust | passing (2026-12-03) | `rust-ide-pin-timer` |
| `zed-topics-name-their-reason` | Every topic grenudi/zed carries for us names why settings and an extension were not enough, and the upstream item it travels with | what is written | grenudi/rust-ide-one tests/zed_topics.rs and src/topics.rs, Rust | passing (2026-12-03) | - |
| `arch-package-declares-its-needs` | Every server and lint of the language table names its Arch package, the package's .SRCINFO depends on each, and conveyor.toml builds packaging/arch/PKGBUILD | what is written | grenudi/rust-ide-one tests/arch_package.rs | failing (2026-12-07) | `rust-ide-arch-package` |
| `installed-is-main` | The gc root holds the build of main's flake.lock: its derivation equals what nix evaluates from main | in place on the machine | grenudi/rust-ide-one tests/, Rust | passing (2026-12-03) | `rust-ide-repository` |
| `bridge-ends` | When its input closes the bridge and its rust-analyzer exit within seconds, leaving no process | the live process | grenudi/rust-ide-one tests/, Rust | passing (2026-12-03) | `rust-ide-agent-bridge` |
| `bridge-memory` | A running bridge's memory is read from the process table (peak resident and proportional, per process and in all) so the limit row has data with its day | the live process | grenudi/rust-ide-one tests/bridge_memory.rs, Rust (fixture; BRIDGE_MEMORY_WORKSPACE for a real workspace) | passing (2026-12-03) | `rust-ide-composition-limits` |
| `broker-budget` | The machine-wide budget ends the bridge idle longest to start another, never one in use | the live process | grenudi/rust-ide-one tests/front.rs and src/broker.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-budget` |
| `broker-measure` | The broker records each bridge's memory by server and keeps its status (budget, used, bridges) for the patrol | the live process | grenudi/rust-ide-one tests/front.rs and src/broker.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-budget` |
| `broker-one-socket-owner` | Two brokers started together leave one owner of the socket; a stale socket file is replaced; a silent client blocks nobody and is closed; the status answers while a bridge starts; a killed broker leaves no bridge | the live process | grenudi/rust-ide-one tests/front.rs | passing (2026-12-03) | - |
| `broker-shares-per-project` | Two sessions asking for one project share one bridge (the broker owns it), and a bridge outlives the session that asked until it is idle | the live process | grenudi/rust-ide-one tests/front.rs and src/broker.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-budget` |
| `front-ends-with-the-session` | The session's end ends every bridge and records what each held; an idle bridge is stopped | the live process | grenudi/rust-ide-one tests/front.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `front-serves-a-project` | A tool call that works in a project elsewhere starts a bridge for it and renames; a call by name goes to the project last worked in | the live process | grenudi/rust-ide-one tests/front.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `front-starts-nothing` | A session in a folder with no Rust project starts no bridge and no rust-analyzer; the front answers at once | the live process | grenudi/rust-ide-one tests/front.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `front-tools-are-the-bridges` | The front's tool list is the bridge's own answer | the live process | grenudi/rust-ide-one tests/front.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `kernel-checks-table-declares` | the table declares checkpatch with a diff scope and its library returns only the new problem, numbered in the new file | what is written | grenudi/rust-ide-one tests/kernel_checks.rs | not-written (2026-12-03) | `kernel-checks-in-the-table` |
| `kernel-front-answers-checkpatch` | the front's diagnostics for a kernel file returns clangd's and checkpatch's findings, each named by its tool | what is written | grenudi/rust-ide-one tests/kernel_checks.rs | not-written (2026-12-03) | `kernel-checkpatch-on-the-diff` |
| `kinds-served-lazily` | Markdown, shell, JSON, YAML and Make are served (Make linted) through the front, each kind starting its own server for its project only when touched | the live process | grenudi/rust-ide-one tests/languages.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `language-table-one-owner` | Zed's settings and the plugin's .lsp.json come from the one language table: every server's installed wrapper in Zed, the .lsp.json equal to its rendering | the live process | grenudi/rust-ide-one tests/languages.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `nix-diagnostics` | A Nix file gets nil's diagnostics through the front | the live process | grenudi/rust-ide-one tests/languages.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `one-server-per-repository` | Worktrees of one repository in one rust-analyzer: each answered from its own files, an edit just made included; a broken manifest or source changes nothing for another and keeps none out; a killed server is not ready for who waits, and the next question starts another; a worktree that is gone leaves | the live process | grenudi/rust-ide-one tests/shared_server.rs | passing (2026-12-24) | `one-server-per-repository` |
| `references-in-fresh-worktrees` | The first call by name in a fresh worktree of a repository with no Cargo.toml at its root is answered from every workspace that holds the name; a call follows its caller out of a deleted worktree; one made while the workspace loads waits | in place on the machine | grenudi/rust-ide-one tests/by_name.rs | passing (2026-12-24) | `references-in-fresh-worktrees` |
| `rename-after-edit` | A file edited on disk after the bridge opened it is renamed from its new text, never corrupted (mcp-language-server PR #141) | the live process | grenudi/rust-ide-one tests/, Rust | passing (2026-12-03) | `rust-ide-agent-bridge` |
| `servers-below-the-desk` | A program started below the desk, and all it starts, has nice 19, idle I/O and two cargo jobs, and its pid is the child's; so has every process of a bridge | in place on the machine | grenudi/rust-ide-one src/proc.rs, tests/front.rs the_brokers_end_ends_every_bridge | passing (2026-12-24) | `servers-below-the-desk` |
| `toml-schema-error` | A TOML part of osfact with a misspelled key gets the owner's schema error through the front, in real time | the live process | grenudi/rust-ide-one tests/languages.rs, Rust | passing (2026-12-03) | `rust-ide-bridge-lazy-per-call` |
| `plugin-starts` | The plugin's launcher starts the bridge from the installed build and it answers initialize well within the start timeout, building nothing | in place on the machine | grenudi/rust-ide-one tests/, Rust | passing (2026-12-03) | `rust-ide-repository` |
| `build-folder-begins-from-siblings` | With real cargo, a broken worktree whose build folder begins from a sound one's is told its own error, with a target set, a machine-wide build-dir, a path crate only the sibling uses, a fork by path in the sibling and eight starts at once; a macro that keeps its build script's path is built anew; no third-party crate is compiled again | the live process | grenudi/rust-ide-one tests/builds.rs | passing (2026-12-24) | `references-in-fresh-worktrees` |
| `agent-trust` | An agent trusts only its folder: one row for it in Zed's trusted_worktrees, once, his rows kept, no parent | in place on the machine | grenudi/rust-ide-one tests/agent_trust.rs, Rust | passing (2026-12-03) | `rust-ide-agent-trust` |
| `author-sees-edit` | An agent's rename on the lab appears in the author's open Zed buffer as it is made | the live process | the author's eyes: he runs rust-ide-zed on a project here (or remote development later) and an agent renames in it; a witnessed step, recorded as a turn | passing (2026-12-03) | `rust-ide-on-the-lab` |
| `compdb-from-kbuild-records` | A compile record of kbuild (captured from a walleye build) becomes an entry with the command and the source; archives and links are not; what kbuild chains after the compile is cut | what is written | grenudi/rust-ide-one src/compdb.rs (unit) | passing (2026-12-03) | `rust-ide-c-kernel` |
| `kernel-c-references-rename` | On a walleye kernel worktree built for drivers/soc/qcom and drivers/clk/qcom: references of qcom_cc_really_probe through the front find all 100 files that use it, a rename across them lands in all, and the renamed tree builds; nothing starts in a session that touches no C | an agent's session | grenudi/rust-ide-one tests/kernel.rs (ignored: needs RUST_IDE_KERNEL_WORKTREE and RUST_IDE_KERNEL_OBJTREE) | passing (2026-12-03) | `rust-ide-c-kernel` |
| `kernel-dts-kconfig` | A devicetree label resolves to its node (a rename from &label changes the node's label in the included file); a Kconfig symbol resolves to its definition; each by the front, one server of the kind touched, none before | in place on the machine | grenudi/rust-ide-one tests/kernel.rs | passing (2026-12-03) | `rust-ide-c-kernel` |
| `settings-one-owner` | The composition writes only Zed's global layer (with a header that says whose it is); a launch leaves his settings.json byte for byte; the old whole-file copies are moved out once, his keys and comments kept; --settings shows his overrides and own keys; --promote refuses a declared key | in place on the machine | grenudi/rust-ide-one tests/settings_owner.rs, src/author_settings.rs (unit) | passing (2026-12-03) | `rust-ide-settings-one-owner` |
| `window-owners` | Two runs open two windows (--new), each is listed with its owner, a stranger's --close-mine closes none, each run closes only its own (by hand on the lab 2026-12-03; the scripts, parsing, record and arguments by unit proofs) | an agent's session | grenudi/rust-ide-one src/desktop.rs, src/owners.rs, src/launch.rs (unit); the live sequence by hand, backlog rust-ide-live-zed-under-cargo-test | passing (2026-12-03) | `rust-ide-windows-owned` |
| `zed-installs-grammar-extensions` | Every kind of the language table names a Zed extension or is built into Zed, and the installed settings have Zed install each extension, so it suggests none | in place on the machine | grenudi/rust-ide-one tests/languages.rs, src/languages.rs (unit) | passing (2026-12-03) | `rust-ide-zed-extensions-declared` |

## Where the research is thin

Plainly: the parts that were measured (rust-analyzer's rename against text search, one bridge's cost) rest on one rename in one crate on one day. The rest was read from sources, not run: whether one settings file reaches every client, how the bridge behaves with its patches, Claude Code's LSP tool against this composition, several bridges at once, and whether the author can watch an agent's edit land live. Each is a question with the cheapest way to settle it, and most are settled by the build's first proofs.

### For the build to measure first

- **Does rust-analyzer ignore the gopls codelens options mcp-language-server sends it?** Same one-time look at initialize through the bridge; proof one-settings shows whether settings still hold. (`gopls-keys`)
- **Does Claude Code's LSP tool work against the composition, and does it take an MCP-less reading load off the bridge?** Run it once in an agent session with the plugin installed: references and diagnostics after an edit. (`lsp-tool-run`)
- **What do several bridges at once cost - memory and the lanes' build times?** Start four bridges on four worktrees, measure their sum and one lane build beside them; record as the limits row's known value with its day. (`memory-at-n`)
- **Does the pinned rust-analyzer work with each project's own toolchain (proc-macro server, std sources)?** Run proof ide-rename on lab-tools, osfact and ideal-agent, each with its own toolchain. (`toolchain-skew`)
- **Does Zed send rust-analyzer options of its own that would beat the user file?** Start Zed against the wrapper with RA_LOG=info once and read what initialize carried - a one-time look, not a check. (`zed-sends-options`)

### For research to read

- **Whose step removes a worktree's build folder when the worktree goes?** Ask ideal-agent's owner whether its worktree removal (after land) can remove the folder the build home declares for that worktree. (`target-dir-ends`)

## The build, in order

One item at a time, each landed and read back before the next; each is done when its proofs pass. Nothing here starts before the author has reviewed this design.

```mermaid
flowchart TD
  references_in_fresh_worktrees["references-in-fresh-worktrees"]
  first_check_is_slow["first-check-is-slow"]
  servers_below_the_desk["servers-below-the-desk"]
  front_asks_side_by_side["front-asks-side-by-side"]
  lsp_tool_shares_bridges["lsp-tool-shares-bridges"]
  seed_survives_a_bump["seed-survives-a-bump"]
  outside_files_name_schemas["outside-files-name-schemas"]
  rust_ide_effective_config["rust-ide-effective-config"]
  rust_ide_acp_lsp_upstream["rust-ide-acp-lsp-upstream"]
  rust_ide_agent_bridge["rust-ide-agent-bridge"]
  rust_ide_bridge_gaps["rust-ide-bridge-gaps"]
  rust_ide_bridge_trial["rust-ide-bridge-trial"]
  rust_ide_composition_limits["rust-ide-composition-limits"]
  rust_ide_presence_later["rust-ide-presence-later"]
  rust_ide_zed_rhizcut["rust-ide-zed-rhizcut"]
  rust_ide_adapter_lsp_topic["rust-ide-adapter-lsp-topic"]
  rust_ide_clangd_full_tree_memory["rust-ide-clangd-full-tree-memory"]
  rust_ide_compdb_in_kernel_builds["rust-ide-compdb-in-kernel-builds"]
  rust_ide_dts_lsp_kylebonnici["rust-ide-dts-lsp-kylebonnici"]
  rust_ide_live_zed_under_cargo_test["rust-ide-live-zed-under-cargo-test"]
  rust_ide_zed_lsp_topic["rust-ide-zed-lsp-topic"]
  rust_ide_zed_trust_upstream["rust-ide-zed-trust-upstream"]
  clippy_bridge_flake["clippy-bridge-flake"]
  bridge_misses_edits_outside_workspace["bridge-misses-edits-outside-workspace"]
  data_schema_editor_probe["data-schema-editor-probe"]
  definition_by_name_reaches_dependencies["definition-by-name-reaches-dependencies"]
  rust_ide_skill_names_load_step["rust-ide-skill-names-load-step"]
  rust_ide_zed_arch_package["rust-ide-zed-arch-package"]
  rust_ide_zed_lsp_topic --> rust_ide_adapter_lsp_topic
  rust_ide_zed_rhizcut --> rust_ide_zed_arch_package
```

1. **references-in-fresh-worktrees** - The language server answers references in a fresh worktree and sees every crate of a lab, procedures/*.rs included
   *Proof:* references-in-fresh-worktrees
2. **first-check-is-slow** - The first diagnostics in a fresh worktree come within a minute
   *Proof:* build-folder-begins-from-siblings
3. **servers-below-the-desk** - Agents' language servers run below every program of the machine's person, with two cargo jobs each
   *Proof:* servers-below-the-desk
4. **front-asks-side-by-side** - The front hands on calls side by side, so a compiler check holds up no other question of the same session
5. **lsp-tool-shares-bridges** - Claude Code's LSP tool uses the broker's rust-analyzer instead of starting one per session
   *Proof:* not written: two sessions' LSP tools on one project hold one rust-analyzer
6. **seed-survives-a-bump** - A sibling that once built an older version of a crate still gives its build of the version both use
   *Proof:* not written: tests/builds.rs, a sibling with third 1.0.0 and 1.0.1 built gives its 1.0.1
7. **outside-files-name-schemas** - plugin/hooks/hooks.json and the rust-analyzer settings name the schema of the program that reads them
   *Proof:* not written: every key of settings/rust-analyzer*.toml is in rust-analyzer --print-config-schema, and a misspelt one fails
8. **rust-ide-effective-config** - rust-analyzer cannot be asked its effective settings, only read from its log: the missing question, prepared as an upstream item for rust-lang/rust-analyzer
   *Proof:* an upstream item recorded with the request; sent only on the author's word
9. **rust-ide-acp-lsp-upstream** - Agents work through Zed's own rust-analyzer: ACP's LSP proxy (PR #2154, lsp/servers and lsp/request) in Zed and claude-agent-acp - review, test and support upstream; then the beside-bridge goes
10. **rust-ide-agent-bridge** - Agents rename, find references and read diagnostics through the composition: the patched bridge and Claude Code's LSP tool from the plugin, the indexing fallback marked a workaround
   *Proof:* ide-rename (ideal-agent tests/ide_rename.rs with RUST_IDE), rename-after-edit, bridge-ends
11. **rust-ide-bridge-gaps** - mcp-language-server's gaps: carried as patches until upstream merges (exit on EOF #140, fresh buffers #141), and open (no readiness, every file opened, no settings #41)
12. **rust-ide-bridge-trial** - Try zeenix/rust-analyzer-mcp as the bridge against the same proofs: packaged by the flake, ide-rename, rename-after-edit, bridge-ends, and what applying its returned edits costs an agent
   *Proof:* the same proofs, run with the trial bridge; a decision that keeps or replaces mcp-language-server
13. **rust-ide-composition-limits** - Each limit of the composition measured where the design says: bridges whose session is gone, memory per bridge and in all, build folders, the gc root's closure, Zed's old servers - for the patrol
   *Proof:* every limits row has a measure that runs and gives a value with its day (tad q design, Limits and lifetimes)
14. **rust-ide-presence-later** - Later: the author and agents see each other's work live and avoid colliding - following an agent in Zed, shared sessions (Zed's collab is not self-hostable; Open Collaboration Tools is VS Code's), presence of several agents
15. **rust-ide-zed-rhizcut** - Zed through our rhizcut: grenudi/zed as an integration cutting, topics assembled onto each stable release, built by nix on the lab, followed by a timer
   *Proof:* a Zed stable release followed with no hand: assembled, built, tests/ide_rename.rs passing, installed on the lab
   *Waits on:* rust-ide-repository
16. **rust-ide-adapter-lsp-topic** - Topic 2: a fork of claude-agent-acp carries a tool pair (lsp servers, lsp request) that forwards to the client's _zed.dev/lsp methods when the client offers them
   *Proof:* an agent thread in the author's Zed renames a Rust symbol through Zed's own rust-analyzer, and the edit is visible in his window
   *Waits on:* rust-ide-zed-lsp-topic
17. **rust-ide-clangd-full-tree-memory** - Measure clangd on a whole walleye kernel tree (4500 compiles) and set its declared memory from it
18. **rust-ide-compdb-in-kernel-builds** - The kernel build tooling runs rust-ide-compdb after a build, into the source worktree's root
19. **rust-ide-dts-lsp-kylebonnici** - Package kylebonnici/dts-lsp (workspace symbols, bindings, diagnostics) for the devicetree kind
20. **rust-ide-live-zed-under-cargo-test** - A test that opens real Zed windows must start Zed under cargo test
   *Proof:* window-owners
21. **rust-ide-zed-lsp-topic** - Topic 1 on grenudi/zed: the Zed side of ACP's LSP proxy (_zed.dev/lsp/servers and /request), rebased from ojkelly's patch onto the stable tag the cutting builds
   *Proof:* a test in Zed's tree that an ACP client lists the language servers and gets rust-analyzer's definition through the extension; the assembled tag builds
22. **rust-ide-zed-trust-upstream** - Zed has no supported way to trust a path from outside: ask for one (a flag or a settings list of trusted paths), and drop the database-row workaround when it exists
   *Proof:* an upstream item recorded; sent only on the author's word
23. **clippy-bridge-flake** - tests/one_settings.rs: clippy's lint through the bridge failed twice in CI; asked through the broker now: watch for it
   *Proof:* the test waits on clippy's own diagnostic, not a time; ten runs in a row pass
24. **bridge-misses-edits-outside-workspace** - The bridge does not see an on-disk edit to a file outside its workspace folder
   *Proof:* a test that edits a path-dependency file outside the workspace and sees the diagnostic through the bridge
25. **data-schema-editor-probe** - Probe: do Tombi and Zed's JSON server take a schema named by a ./ relative path, and do they fall back to the committed local copy when offline, with a raw GitHub URL at a tag as the primary?
   *Proof:* a probe of each editor offline and online, recorded as research, with a test of the answer where the editor can be driven
26. **definition-by-name-reaches-dependencies** - definition by name reaches dependencies, not only the workspace
   *Proof:* a test whose by-name definition of a dependency function answers its registry source file
27. **rust-ide-skill-names-load-step** - the rust-ide skill names its load step, outline and dependency definition
   *Proof:* the skill text names the ToolSearch load step, documentSymbol and goToDefinition, checked by a test on the file
28. **rust-ide-zed-arch-package** - Our Zed as an Arch package from the cutting's assembled tag, built by CI and served by [grenudi]
   *Proof:* the Arch zed run on a PR passes: zeditor --version from the installed package
   *Waits on:* rust-ide-zed-rhizcut

## Sources

- [ACP PR #2154: propose LSP proxy methods](https://github.com/agentclientprotocol/agent-client-protocol/pull/2154)
- [ArchWiki: Unofficial user repositories](https://wiki.archlinux.org/title/Unofficial_user_repositories)
- [AUR RPC v5 info for the pieces Arch lacks](https://aur.archlinux.org/rpc/v5/info)
- [claude-agent-acp](https://github.com/agentclientprotocol/claude-agent-acp)
- [agentclientprotocol/claude-agent-acp (Apache-2.0, 0.114.0)](https://github.com/agentclientprotocol/claude-agent-acp)
- [Claude Code: agent teams](https://code.claude.com/docs/en/agent-teams)
- [Claude Code: code intelligence plugins and the LSP tool](https://code.claude.com/docs/en/plugins/code-intelligence.md)
- [Claude Code: MCP and its environment variables](https://code.claude.com/docs/en/mcp)
- [Claude Code: plugins reference](https://code.claude.com/docs/en/plugins-reference)
- [Claude Code: VS Code extension](https://code.claude.com/docs/en/vs-code.md)
- [41 coding fonts tested (favtutor)](https://favtutor.com/best-coding-fonts)
- [14 best fonts for programming in 2026](https://draculatheme.com/blog/best-fonts-for-programming-2026)
- [kmscon: where a readable console size belongs (DESIGN.md)](https://github.com/linux-phone-oco/docs/blob/main/upstream/kmscon/kmscon-auto-size-from-physical-size/DESIGN.md)
- [Lilex](https://lilex.myrt.co)
- [mcp_agent_mail](https://github.com/Dicklesworthstone/mcp_agent_mail)
- [mcp-language-server](https://github.com/isaacphi/mcp-language-server)
- [mcp-language-server issue #41: how to configure the language server (rust-analyzer)](https://github.com/isaacphi/mcp-language-server/issues/41)
- [mcp-language-server PR #140: exit on stdin EOF, reliable child teardown](https://github.com/isaacphi/mcp-language-server/pull/140)
- [mcp-language-server PR #141: rename on stale buffers corrupts files](https://github.com/isaacphi/mcp-language-server/pull/141)
- [one-research docs/needs.md: how a program's needs are made true](https://github.com/grenudi/one-research/blob/main/docs/composed/needs.md)
- [Open Collaboration Tools](https://github.com/eclipse-oct/open-collaboration-tools)
- [osctrl-arch: PKGBUILD, units, sysusers, tmpfiles, osctrl.target, conveyor.toml](https://github.com/grenudi/osctrl-arch)
- [lab-tools osfact README (schema/)](https://github.com/linux-phone-oco/lab-tools/blob/main/osfact/README.md)
- [git-rhizoid.github.io backlog: zed-integration-cutting and ranks 1-7](https://github.com/git-rhizoid/git-rhizoid.github.io)
- [rust-analyzer book: configuration](https://rust-analyzer.github.io/book/configuration.html)
- [rust-analyzer config.rs at tag 2026-11-23](https://github.com/rust-lang/rust-analyzer/blob/2026-11-23/crates/rust-analyzer/src/config.rs)
- [zeenix/rust-analyzer-mcp](https://github.com/zeenix/rust-analyzer-mcp)
- [Serena](https://github.com/oraios/serena)
- [b4 end-user docs: prep, preparing your patch series](https://b4.docs.kernel.org/en/latest/contributor/prep.html)
- [Bootlin Elixir cross referencer](https://github.com/bootlin/elixir)
- [How kernel developers set up clangd (bobankh 2025, donaldh 2025, linux-kernel-labs)](https://bobankh.com/posts/kernel-dev-lsp/)
- [Linux v7.3: Documentation/dev-tools/coccinelle.rst](https://docs.kernel.org/dev-tools/coccinelle.html)
- [Linux v7.3: Documentation/process/coding-assistants.rst](https://docs.kernel.org/process/coding-assistants.html)
- [Linux v7.3: Documentation/process/maintainer-soc-clean-dts.rst](https://docs.kernel.org/process/maintainer-soc-clean-dts.html)
- [Linux v7.3: Documentation/dev-tools/sparse.rst and scripts/Makefile.build](https://docs.kernel.org/dev-tools/sparse.html)
- [Sashiko: agentic code review for the Linux kernel](https://github.com/sashiko-dev/sashiko)
- [Profiles in Visual Studio Code](https://code.visualstudio.com/docs/configure/profiles)
- [zed-industries/zed #64012 (now discussion 64026): extensions can only ship tasks for languages they define](https://github.com/zed-industries/zed/issues/64012)
- [Zed docs: Tasks](https://zed.dev/docs/tasks)
- [Taplo: directives](https://taplo.tamasfe.dev/configuration/directives.html)
- [Tombi: JSON Schema](https://tombi-toml.github.io/tombi/docs/json-schema/)
- [Visual Studio Code Server license](https://code.visualstudio.com/license/server)
- [Agent Client Protocol: overview](https://agentclientprotocol.com/protocol/overview)
- [Zed docs: agent panel](https://zed.dev/docs/ai/agent-panel)
- [Zed PR #47959: initial prompt via zed://agent URL](https://github.com/zed-industries/zed/pull/47959)
- [zeditor --help (the composition's Zed 1.30.2, run locally)](https://zed.dev/docs/cli)
- [Zed collab crate README](https://github.com/zed-industries/zed/blob/main/crates/collab/README.md)
- [Zed docs: configuring Zed](https://zed.dev/docs/configuring-zed)
- [Zed PR #50936: safeguards for deep link prompt injections](https://github.com/zed-industries/zed/pull/50936)
- [Zed default settings.json](https://raw.githubusercontent.com/zed-industries/zed/main/assets/settings/default.json)
- [Zed docs: external agents](https://zed.dev/docs/ai/external-agents)
- [zed-industries/zed-fonts README](https://github.com/zed-industries/zed-fonts)
- [Zed on Linux (docs)](https://zed.dev/docs/linux)
- [ojkelly/zed 2dc1c62: agent_servers: Add the _zed.dev/lsp ACP extension](https://github.com/ojkelly/zed/commit/2dc1c62334e70cb8f563f0508ce6ed689c520050)
- [Zed docs: Makefile](https://zed.dev/docs/languages/makefile)
- [Zed docs: Markdown](https://zed.dev/docs/languages/markdown)
- [Zed docs: remote development](https://zed.dev/docs/remote-development)
- [Zed v1.30.2 crates/settings settings_store.rs (recompute_values) and crates/paths paths.rs (global_settings_file)](https://github.com/zed-industries/zed/blob/v1.30.2/crates/settings/src/settings_store.rs)
- [Zed discussion #66184: open an existing agent thread from a URL](https://github.com/zed-industries/zed/discussions/66184)
- [Zed docs: TOML](https://zed.dev/docs/languages/toml)
- [Zed docs: YAML](https://zed.dev/docs/languages/yaml)

*Research rows behind this design: `rust-ide-landscape`, `rust-ide-rename-measured`, `c-kernel-dts-kconfig-servers`, `rust-ide-agent-bridge-built`, `rust-ide-bridge-memory-measured`, `rust-ide-bridge-trial-measured`, `rust-ide-design-after-ways`, `rust-ide-focus-measured`, `rust-ide-font-scope-measured`, `rust-ide-language-table-measured`, `rust-ide-lazy-front-built`, `rust-ide-memory-kill-and-broker`, `rust-ide-plugin-env-checked`, `rust-ide-repository-built`, `rust-ide-size-rule-built`, `rust-ide-window-behind-and-witness`, `rust-ide-zed-gpu-measured`, `rust-ide-zed-on-the-lab-measured`, `rust-ide-zed-trust-measured`, `zed-settings-layers`, `arch-package-how-it-stands`, `first-answer-measured`, `lsp-clients-surveyed`, `one-server-measured`, `references-none-causes`, `shared-build-folder-lies`, `one-server-day-of-use` (`tad q row --id ID`).*

