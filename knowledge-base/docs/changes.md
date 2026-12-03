<!-- Generated from data/ by tad. Do not edit by hand. -->

# Changes

<a id="window-engine-bridge"></a>
### window-engine-bridge

Pos
: 1

Verdict
: kept

Way
: none

Draft
: Zed as the author's window, rust-analyzer as the engine, a bridge beside them for agents until ACP's LSP proxy lands

Now
: The same three parts and the same end: when agents can ask Zed's own rust-analyzer, the bridge goes

Decision
: 2026-12-03-the-bridge-patched-then-tried


<a id="design-as-rows"></a>
### design-as-rows

Pos
: 2

Verdict
: changed

Way
: state-is-a-record

Draft
: The whole design in one long decision, in prose

Now
: Rows: parts, their answers and links, limits, proofs, questions, these changes, five decisions; DESIGN.md rendered from them by tad q design and kept fresh by make verify

Decision
: 2026-12-03-the-design-as-rows


<a id="versions-one-owner"></a>
### versions-one-owner

Pos
: 4

Verdict
: changed

Way
: one-owner

Draft
: A flake pins nixpkgs (kept), but the draft's text and rows named versions (478c831, rust-analyzer 2026-11-23, mcp-language-server 0.1.1) and plugin.json carried one

Now
: flake.lock is the only owner of a version; it is asked (nix flake metadata, nix eval, the binary's --version), and no row, README, brief or plugin.json writes one

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="places-declared"></a>
### places-declared

Pos
: 5

Verdict
: added

Way
: place-declared

Draft
: Places typed in prose (~/.local/share/rust-ide-one/, the user's ~/.config/nix)

Now
: Each place has one declarer that launchers and checks ask: the install app for the gc root, Claude Code for the plugin and the worktree, ideal-agent's build home for build folders

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="build-at-install"></a>
### build-at-install

Pos
: 6

Verdict
: changed

Way
: from-the-thing

Draft
: The launcher runs nix run at each start (the set-aside code); a one-time build was 'the likely cure'

Now
: Built at install into the gc root, only run from it: a session's start builds nothing (Claude Code's start timeout is 30 s); what runs is asked of the installed binary

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="settings-one-file"></a>
### settings-one-file

Pos
: 7

Verdict
: changed

Way
: one-owner

Draft
: One rust-analyzer.toml both read, found through 'the user config path the flake sets' - untested; else render both clients' options

Now
: Read from source: the bridge cannot carry options and a client's global options beat the user file. So: one file as rust-analyzer's user settings through a wrapper setting XDG_CONFIG_HOME, and no client sends options - checked

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="settings-proof"></a>
### settings-proof

Pos
: 8

Verdict
: changed

Way
: from-the-thing

Draft
: A test asks rust-analyzer, started as each client would, for its effective configuration and compares

Now
: rust-analyzer cannot be asked its configuration; the proof asks behaviour instead (a clippy lint through each client), and the missing question goes up as an item (rust-ide-effective-config)

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="bridge-choice"></a>
### bridge-choice

Pos
: 9

Verdict
: changed

Way
: from-the-thing

Draft
: mcp-language-server as it is; its gaps for upstream

Now
: mcp-language-server with its open fixes carried (exit on EOF, fresh buffers - it can corrupt a file edited after it was opened); rust-analyzer-mcp tried on the same proofs, for readiness asked of the thing

Decision
: 2026-12-03-the-bridge-patched-then-tried


<a id="fallback"></a>
### fallback

Pos
: 10

Verdict
: changed

Way
: from-the-thing

Draft
: Ask again a few times, then cargo check and grep on a qualified name

Now
: The same, named a workaround with its item until the bridge answers readiness itself; the trial bridge refuses while rust-analyzer loads

Decision
: 2026-12-03-the-bridge-patched-then-tried


<a id="bridge-lifetime"></a>
### bridge-lifetime

Pos
: 11

Verdict
: changed

Way
: limits-owned

Draft
: The launcher runs the bridge so that it ends with its session

Now
: Owner: its session; end: its input closes (carried patch); measure: bridges whose session is gone

Decision
: 2026-12-03-the-composition-limits-have-owners


<a id="memory-budget"></a>
### memory-budget

Pos
: 12

Verdict
: changed

Way
: limits-owned

Draft
: One bridge per working worktree is the budget

Now
: The per-bridge figure is the composition's, with its day; the count at once is orchestration's, against a budget the lab's keeper sets - asked of the author (question memory-budget)

Decision
: 2026-12-03-the-composition-limits-have-owners


<a id="build-folders"></a>
### build-folders

Pos
: 13

Verdict
: changed

Way
: limits-owned

Draft
: Each bridge its own CARGO_TARGET_DIR

Now
: Kept, placed in ideal-agent's build home per worktree, and ended with its worktree (whose step: question target-dir-ends)

Decision
: 2026-12-03-the-composition-limits-have-owners


<a id="figures-dated"></a>
### figures-dated

Pos
: 14

Verdict
: changed

Way
: age-and-source

Draft
: Figures inline: 1.6-1.7 GB, 2.8 GB, 6.6 s

Now
: Each figure is a row with its day and its source; the document shows them with their age

Decision
: 2026-12-03-the-design-as-rows


<a id="proof-stays"></a>
### proof-stays

Pos
: 15

Verdict
: kept

Way
: none

Draft
: tests/ide_rename.rs stays in ideal-agent, run with RUST_IDE at a checkout

Now
: Kept: it is the proof agents meet; the composition's own proofs live in its tests/, in Rust

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="zed-on-the-lab"></a>
### zed-on-the-lab

Pos
: 16

Verdict
: changed

Way
: one-owner

Draft
: The lab side of Zed is the composition's own build, installed by the lab's keeper

Now
: The remote server must match the author's client exactly, so until the rhizcut Zed fetches its own; the composition owns only the lab's Zed settings (rust-analyzer's path, no options)

Decision
: 2026-12-03-zed-server-follows-the-client


<a id="updates"></a>
### updates

Pos
: 17

Verdict
: kept

Way
: none

Draft
: Pins move only by nix flake update on a branch that lands when the proofs pass; a timer can open it weekly

Now
: Kept; the branch has an owner and an end (limit pin-move-branch); the timer waits on the author (question pin-move-timer)

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="tools-row"></a>
### tools-row

Pos
: 18

Verdict
: kept

Way
: declared-shape

Draft
: A row in ideal-agent's tools table: what it models and how to ask it

Now
: Kept, with the answer's shape named (MCP tools/list) and no version in the row; made by ideal-agent's owner (backlog rust-ide-tools-table-row)

Decision
: 2026-12-03-every-answer-from-its-owner


<a id="flakes-user-setting"></a>
### flakes-user-setting

Pos
: 19

Verdict
: kept

Way
: none

Draft
: A flake, built as a user; flakes turned on by a user-level setting or a flag; nothing system-wide, no root

Now
: Kept


<a id="every-part-answers"></a>
### every-part-answers

Pos
: 3

Verdict
: added

Way
: eleven-questions

Draft
: -

Now
: Each of 14 parts answers the same questions (which, what, where, who answers, how to ask, where from, why, what it touches, still true and who ends it, who may change it, how known); a cell nobody can answer says so

Decision
: 2026-12-03-the-design-as-rows
