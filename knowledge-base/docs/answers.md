<!-- Generated from data/ by tad. Do not edit by hand. -->

# Answers

### Row 1

Part
: flake

Question
: which

Answer
: The flake of grenudi/rust-ide-one at a commit of main; the commit is its identity

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 2

Part
: flake

Question
: what

Answer
: A nix flake; its outputs (the packages rust-analyzer, bridge, zed-settings, later zed, and an install app) are its declared shape: nix flake show --json

Form
: asked

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 3

Part
: flake

Question
: where

Answer
: flake.nix and flake.lock at the root of grenudi/rust-ide-one

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 4

Part
: flake

Question
: whose

Answer
: rust-ide-one-builder keeps it; flake.lock is the one owner of every version in the composition - no row, README, brief or settings file names one

Form
: declared

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 5

Part
: flake

Question
: ask

Answer
: nix flake metadata --json (the locked nixpkgs revision and its date); nix eval --json .#packages.SYSTEM.NAME.version for one part

Form
: asked

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 6

Part
: flake

Question
: whence

Answer
: NixOS/nixpkgs at the locked revision; the builder writes flake.nix from this design

Form
: asked

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 7

Part
: flake

Question
: why

Answer
: Decision 2026-12-03-every-answer-from-its-owner: one place for every version and every build, so Zed and the agents cannot run two different rust-analyzers

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 8

Part
: flake

Question
: until

Answer
: True until a pin move lands a new flake.lock on main (git log -- flake.lock); nothing ends it, a later lock replaces it

Form
: asked

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 9

Part
: flake

Question
: may

Answer
: rust-ide-one-builder, by a branch landed with land; a pin only by a pin move

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 10

Part
: flake

Question
: proof

Answer
: Not yet: the proofs run on its built outputs once they exist (proofs ide-rename, one-settings)

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 11

Part
: built-composition

Question
: which

Answer
: The nix store path the gc root points at: one per build, its hash is its identity (readlink of the gc root)

Form
: asked

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 12

Part
: built-composition

Question
: what

Answer
: The flake's packages, built: nix path-info --json of the gc root lists what it holds

Form
: asked

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 13

Part
: built-composition

Question
: where

Answer
: One gc root per user, at the place the flake's install app declares once (under the user's XDG data home); every launcher asks the flake for it, none types it

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 14

Part
: built-composition

Question
: whose

Answer
: On the lab: the lab's keeper installs it (decision 2026-12-02-composition-is-rust-ide-one); on another machine, its user

Form
: declared

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 15

Part
: built-composition

Question
: ask

Answer
: nix path-info --json and the binaries' own --version, run from the gc root - the stage that is actually started

Form
: asked

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 16

Part
: built-composition

Question
: whence

Answer
: nix build of the flake at a commit, by the install app; nix-store --query --deriver names the derivation it came from

Form
: asked

Stage
: build

Checked
: designed

Day
: 2026-12-03


### Row 17

Part
: built-composition

Question
: why

Answer
: So nothing is built when a session starts: a session's start only execs what is installed (decision 2026-12-03-every-answer-from-its-owner)

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 18

Part
: built-composition

Question
: until

Answer
: Current while the gc root points at the build of main's flake.lock; the install app replaces the root on a pin move, and the old closure goes at the lab keeper's next garbage collection (limit gc-root)

Form
: asked

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 19

Part
: built-composition

Question
: may

Answer
: The install app run by the machine's keeper; never by hand, never system-wide, never with root

Form
: declared

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 20

Part
: built-composition

Question
: proof

Answer
: Not yet: proof installed-is-main compares the gc root's derivation with main's flake

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 21

Part
: agent-session

Question
: which

Answer
: A Claude Code session id; its worktree is the project directory Claude Code gives the plugin

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03

Source
: claude-code-code-intelligence


### Row 22

Part
: agent-session

Question
: what

Answer
: A Claude Code session with a role from ideal-agent; it asks the bridge and the LSP tool, edits, runs cargo

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 23

Part
: agent-session

Question
: where

Answer
: Its worktree, from ideal-agent's branch (the worktree home); Claude Code hands it to the plugin as the project directory

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 24

Part
: agent-session

Question
: whose

Answer
: The session that started it (the Top, an orchestrator), by ideal-agent's roles

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 25

Part
: agent-session

Question
: ask

Answer
: Through the Claude Code app: list_sessions and its messages; nothing of the IDE asks it

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 26

Part
: agent-session

Question
: whence

Answer
: Started with a brief by another session or the author

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 27

Part
: agent-session

Question
: why

Answer
: Its brief

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 28

Part
: agent-session

Question
: until

Answer
: Ends when it is archived or stopped; its end closes the bridge's input, which must end the bridge (limit bridge-lifetime)

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 29

Part
: agent-session

Question
: may

Answer
: The author and the session that started it

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 30

Part
: agent-session

Question
: proof

Answer
: Its transcript and what it landed

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 31

Part
: target-dir

Question
: which

Answer
: Named by the worktree it serves: one per worktree

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 32

Part
: target-dir

Question
: what

Answer
: A cargo target directory; cargo metadata --format-version 1 reports target_directory, the one answer of where cargo builds

Form
: asked

Stage
: build

Checked
: read

Day
: 2026-12-03


### Row 33

Part
: target-dir

Question
: where

Answer
: Under the build home ideal-agent's homes declare (AGENT_BUILD), per worktree; the launcher sets CARGO_TARGET_DIR from that declaration, and cargo metadata confirms it

Form
: declared

Stage
: session

Checked
: designed

Day
: 2026-12-03


### Row 34

Part
: target-dir

Question
: whose

Answer
: The worktree's session

Form
: declared

Stage
: session

Checked
: designed

Day
: 2026-12-03


### Row 35

Part
: target-dir

Question
: ask

Answer
: cargo metadata (target_directory); its size by du in the patrol's round

Form
: asked

Stage
: build

Checked
: read

Day
: 2026-12-03


### Row 36

Part
: target-dir

Question
: whence

Answer
: Made by cargo at the first check rust-analyzer runs

Form
: asked

Stage
: build

Checked
: read

Day
: 2026-12-03


### Row 37

Part
: target-dir

Question
: why

Answer
: Two bridges on one target dir failed (measured 2026-12-02): each worktree builds alone

Form
: declared

Stage
: source

Checked
: run

Day
: 2026-12-02

Source
: rust-ide-rename-measured


### Row 38

Part
: target-dir

Question
: until

Answer
: It should end with its worktree; who removes it when the worktree is removed is not settled (question target-dir-ends)

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 39

Part
: target-dir

Question
: may

Answer
: cargo and rust-analyzer run by the session; nobody else writes there

Form
: declared

Stage
: session

Checked
: designed

Day
: 2026-12-03


### Row 40

Part
: target-dir

Question
: proof

Answer
: Not yet: the bridge proof reads cargo metadata's target_directory under the bridge

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 41

Part
: toolchain

Question
: which

Answer
: rustc -vV (its release and commit hash), run in the workspace - the toolchain rustup picks there

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 42

Part
: toolchain

Question
: what

Answer
: cargo, rustc, rust-src; rustc --print sysroot names the sysroot rust-analyzer reads std from

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 43

Part
: toolchain

Question
: where

Answer
: The project's rust-toolchain.toml if it has one, else the host's rustup default; rustup show active-toolchain answers

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 44

Part
: toolchain

Question
: whose

Answer
: The project (its rust-toolchain.toml), not the composition: the composition pins rust-analyzer only

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 45

Part
: toolchain

Question
: ask

Answer
: rustup show active-toolchain, rustc -vV, in the workspace

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 46

Part
: toolchain

Question
: whence

Answer
: rustup, from the Rust project's releases

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 47

Part
: toolchain

Question
: why

Answer
: Decision 2026-12-03-every-answer-from-its-owner: the project owns which Rust it builds with; the composition does not override it

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 48

Part
: toolchain

Question
: until

Answer
: Until rustup or the project's file changes it

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 49

Part
: toolchain

Question
: may

Answer
: The project's keeper, and the user's rustup

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 50

Part
: toolchain

Question
: proof

Answer
: Whether the pinned rust-analyzer works with every project's toolchain is not known yet (question toolchain-skew)

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 51

Part
: author

Question
: which

Answer
: grenudi

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 52

Part
: author

Question
: what

Answer
: The person who owns the projects and decides

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 53

Part
: author

Question
: where

Answer
: At his own machine; which machine and system his Zed runs on is not recorded (question author-machine)

Form
: unknown

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 54

Part
: author

Question
: whose

Answer
: Himself

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 55

Part
: author

Question
: ask

Answer
: Through the Top Coordinator, in the Claude app

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 56

Part
: author

Question
: whence

Answer
: -

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 57

Part
: author

Question
: why

Answer
: His words, as turns in this base

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 58

Part
: author

Question
: until

Answer
: -

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 59

Part
: author

Question
: may

Answer
: Everything; nothing upstream, system-wide or with root without his word

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 60

Part
: author

Question
: proof

Answer
: His turns, recorded verbatim with the moment

Form
: declared

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 61

Part
: pin-move

Question
: which

Answer
: Its branch, and the nixpkgs revision its flake.lock names

Form
: asked

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 62

Part
: pin-move

Question
: what

Answer
: A changed flake.lock: git diff of it, and nix flake metadata --json on the branch

Form
: asked

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 63

Part
: pin-move

Question
: where

Answer
: A branch of grenudi/rust-ide-one named for the role and the move (builder/pin-YYYY-MM-DD)

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 64

Part
: pin-move

Question
: whose

Answer
: rust-ide-one-builder

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 65

Part
: pin-move

Question
: ask

Answer
: gh pr list for its pull request and gh pr checks for the proofs

Form
: asked

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 66

Part
: pin-move

Question
: whence

Answer
: nix flake update, run on a branch - by the builder, later by a weekly timer (question pin-move-timer)

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 67

Part
: pin-move

Question
: why

Answer
: rust-analyzer moves weekly; the composition follows it only when the proofs pass

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 68

Part
: pin-move

Question
: until

Answer
: Ends when it lands (the proofs pass) or is closed with the failing proof recorded (limit pin-move-branch)

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 69

Part
: pin-move

Question
: may

Answer
: rust-ide-one-builder lands it with land

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 70

Part
: pin-move

Question
: proof

Answer
: Proofs ide-rename and one-settings, run on the branch's build

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 71

Part
: rust-analyzer

Question
: which

Answer
: The binary in the gc root: rust-analyzer --version, run from there - the release the clients actually start

Form
: asked

Stage
: running

Checked
: designed

Day
: 2026-12-03


### Row 72

Part
: rust-analyzer

Question
: what

Answer
: A language server speaking LSP: its capabilities are what it answers to initialize

Form
: asked

Stage
: running

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 73

Part
: rust-analyzer

Question
: where

Answer
: In the built composition (the gc root); one process per client per workspace on the machine where the workspace is

Form
: declared

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 74

Part
: rust-analyzer

Question
: whose

Answer
: rust-lang/rust-analyzer makes it; flake.lock decides which build we run

Form
: declared

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 75

Part
: rust-analyzer

Question
: ask

Answer
: Over LSP, by a client: the bridge, Claude Code's LSP tool, Zed. Its effective settings cannot be asked (only read from its log as text): the gap, backlog rust-ide-effective-config

Form
: asked

Stage
: running

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 76

Part
: rust-analyzer

Question
: whence

Answer
: nixpkgs' build of a rust-analyzer weekly tag, at the locked revision: nix eval .#packages.SYSTEM.rust-analyzer.src

Form
: asked

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 77

Part
: rust-analyzer

Question
: why

Answer
: It knows which name is which: decision 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 78

Part
: rust-analyzer

Question
: until

Answer
: A process lives as long as the client that started it; the bridge's ends with its session (limit bridge-lifetime). A build is current until a pin move lands

Form
: asked

Stage
: running

Checked
: designed

Day
: 2026-12-03


### Row 79

Part
: rust-analyzer

Question
: may

Answer
: Changed only by a pin move; never installed by hand or system-wide

Form
: declared

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 80

Part
: rust-analyzer

Question
: proof

Answer
: Proof ide-rename: renamed the 4 real uses of a name with 20 text hits, cargo check clean (2026-12-02, against the stand-in)

Form
: asked

Stage
: running

Checked
: run

Day
: 2026-12-02

Source
: rust-ide-rename-measured


### Row 81

Part
: ra-settings

Question
: which

Answer
: settings/rust-analyzer.toml in grenudi/rust-ide-one at a commit

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 82

Part
: ra-settings

Question
: what

Answer
: rust-analyzer's user configuration file (TOML); which options it supports is work in progress upstream (question ra-toml-options)

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03

Source
: rust-analyzer-config-rs


### Row 83

Part
: ra-settings

Question
: where

Answer
: Built into a store directory the flake owns; the rust-analyzer wrapper points XDG_CONFIG_HOME there for rust-analyzer alone

Form
: declared

Stage
: build

Checked
: designed

Day
: 2026-12-03


### Row 84

Part
: ra-settings

Question
: whose

Answer
: rust-ide-one-builder; the one owner of rust-analyzer's settings for every client - no client carries options

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 85

Part
: ra-settings

Question
: ask

Answer
: What rust-analyzer took from it cannot be asked; its effect can: a setting's visible behaviour through each client (proof one-settings)

Form
: unknown

Stage
: running

Checked
: read

Day
: 2026-12-03

Source
: rust-analyzer-config-rs


### Row 86

Part
: ra-settings

Question
: whence

Answer
: Written by the builder from what the author and agents need (clippy as the check, to start)

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 87

Part
: ra-settings

Question
: why

Answer
: Decision 2026-12-03-every-answer-from-its-owner: the author's Zed and every agent see the same diagnostics

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 88

Part
: ra-settings

Question
: until

Answer
: Current as on main; a rust-analyzer started before a change keeps the old settings until restarted (it watches the file - not checked)

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 89

Part
: ra-settings

Question
: may

Answer
: rust-ide-one-builder, by a branch landed with land

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 90

Part
: ra-settings

Question
: proof

Answer
: Not yet: proof one-settings and check no-client-options

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 91

Part
: bridge

Question
: which

Answer
: One process per agent session and worktree: its parent is the session's Claude Code, its workspace CLAUDE_PROJECT_DIR

Form
: asked

Stage
: session

Checked
: designed

Day
: 2026-12-03


### Row 92

Part
: bridge

Question
: what

Answer
: An MCP server over stdio; its tools are what MCP tools/list answers (today rename_symbol, references, definition, hover, diagnostics, edit_file)

Form
: asked

Stage
: running

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 93

Part
: bridge

Question
: where

Answer
: Its binary in the gc root; it runs on the machine of the session, in the session's worktree

Form
: declared

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 94

Part
: bridge

Question
: whose

Answer
: isaacphi/mcp-language-server makes it (unmaintained since 2025-06); our flake carries two patches on it (decision 2026-12-03-the-bridge-patched-then-tried)

Form
: declared

Stage
: lock

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 95

Part
: bridge

Question
: ask

Answer
: MCP over stdio: tools/list, then tools/call

Form
: asked

Stage
: session

Checked
: run

Day
: 2026-12-02

Source
: rust-ide-rename-measured


### Row 96

Part
: bridge

Question
: whence

Answer
: nixpkgs' build at the locked revision, with the carried patches applied by the flake

Form
: declared

Stage
: lock

Checked
: designed

Day
: 2026-12-03


### Row 97

Part
: bridge

Question
: why

Answer
: Agents rename and navigate by rust-analyzer instead of grep until Zed's ACP LSP proxy lets them use Zed's own

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 98

Part
: bridge

Question
: until

Answer
: Should end when its session's input closes; today it does not (seen 2026-12-02; PR #140 carried as the fix)

Form
: text

Stage
: running

Checked
: run

Day
: 2026-12-02

Source
: rust-ide-rename-measured,mcp-language-server-pr-140


### Row 99

Part
: bridge

Question
: may

Answer
: Its session alone asks it; it edits only that worktree's files

Form
: declared

Stage
: session

Checked
: designed

Day
: 2026-12-03


### Row 100

Part
: bridge

Question
: proof

Answer
: Proof ide-rename passed through it (stand-in, 2026-12-02); the stale-buffer case and its exit not yet (proofs rename-after-edit, bridge-ends)

Form
: asked

Stage
: session

Checked
: run

Day
: 2026-12-02

Source
: rust-ide-rename-measured


### Row 101

Part
: plugin

Question
: which

Answer
: rust-ide-one in the marketplace of grenudi/rust-ide-one, at a commit

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03

Source
: claude-code-plugins-reference


### Row 102

Part
: plugin

Question
: what

Answer
: A Claude Code plugin: plugin.json (with lspServers), .mcp.json (server rust), one launcher

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03

Source
: claude-code-plugins-reference


### Row 103

Part
: plugin

Question
: where

Answer
: Claude Code's plugin folder, given to it as CLAUDE_PLUGIN_ROOT

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03

Source
: claude-code-plugins-reference


### Row 104

Part
: plugin

Question
: whose

Answer
: rust-ide-one-builder

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 105

Part
: plugin

Question
: ask

Answer
: Claude Code's plugin list; its servers by MCP

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03

Source
: claude-code-plugins-reference


### Row 106

Part
: plugin

Question
: whence

Answer
: Installed once per user: /plugin marketplace add grenudi/rust-ide-one, then install

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 107

Part
: plugin

Question
: why

Answer
: So every agent gets the bridge and the LSP tool, for its own worktree, without setup

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 108

Part
: plugin

Question
: until

Answer
: Until uninstalled or updated by Claude Code's plugin update

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 109

Part
: plugin

Question
: may

Answer
: rust-ide-one-builder changes it; each user installs it

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 110

Part
: plugin

Question
: proof

Answer
: Not yet: proof plugin-starts (its launcher answers initialize within the start timeout, from the installed build)

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 111

Part
: claude-lsp-tool

Question
: which

Answer
: The rust-analyzer process Claude Code starts for the session from the plugin's lspServers

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03

Source
: claude-code-plugins-reference


### Row 112

Part
: claude-lsp-tool

Question
: what

Answer
: Claude Code's LSP client: definition, references, hover, symbols, implementations, call hierarchy, diagnostics after edits - no rename

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03

Source
: claude-code-plugins-reference


### Row 113

Part
: claude-lsp-tool

Question
: where

Answer
: Inside the agent's Claude Code, on the session's machine

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 114

Part
: claude-lsp-tool

Question
: whose

Answer
: Anthropic's Claude Code; we declare only which server it starts

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 115

Part
: claude-lsp-tool

Question
: ask

Answer
: The agent's LSP tool

Form
: asked

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 116

Part
: claude-lsp-tool

Question
: whence

Answer
: The plugin's lspServers: the rust-analyzer wrapper, no initializationOptions, no settings

Form
: declared

Stage
: source

Checked
: designed

Day
: 2026-12-03


### Row 117

Part
: claude-lsp-tool

Question
: why

Answer
: Reading and diagnostics after every edit, without a cargo run

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 118

Part
: claude-lsp-tool

Question
: until

Answer
: Ends with the session (Claude Code's shutdownTimeout)

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 119

Part
: claude-lsp-tool

Question
: may

Answer
: The session

Form
: declared

Stage
: session

Checked
: read

Day
: 2026-12-03


### Row 120

Part
: claude-lsp-tool

Question
: proof

Answer
: Never run against this composition (question lsp-tool-run)

Form
: unknown

Stage
: none

Checked
: read

Day
: 2026-12-03


### Row 121

Part
: zed

Question
: which

Answer
: Zed's version, from Zed itself (About Zed, zed --version)

Form
: asked

Stage
: running

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 122

Part
: zed

Question
: ask

Answer
: Through its window; nothing asks it in a declared shape

Form
: text

Stage
: running

Checked
: read

Day
: 2026-12-03


### Row 123

Part
: zed

Question
: why

Answer
: The author's window (decision 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server)

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 124

Part
: zed

Question
: may

Answer
: The author

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 125

Part
: zed-remote-server

Question
: which

Answer
: ~/.zed_server/zed-remote-server-CHANNEL-VERSION on the lab: its name is its version, and it must equal the client's

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 126

Part
: zed-remote-server

Question
: what

Answer
: Zed's headless half: language servers, terminals and tasks of a remote project run in it

Form
: declared

Stage
: running

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 127

Part
: zed-remote-server

Question
: where

Answer
: ~/.zed_server of the lab user, where Zed puts it

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 128

Part
: zed-remote-server

Question
: whose

Answer
: Zed: it fetches the server matching the client (decision 2026-12-03-zed-server-follows-the-client)

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 129

Part
: zed-remote-server

Question
: ask

Answer
: zed-remote-server-... version

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 130

Part
: zed-remote-server

Question
: whence

Answer
: Downloaded by Zed on the lab, or uploaded from the client (upload_binary_over_ssh)

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03

Source
: rust-ide-design-after-ways


### Row 131

Part
: zed-remote-server

Question
: why

Answer
: rust-analyzer runs where the code is: on the lab

Form
: declared

Stage
: source

Checked
: read

Day
: 2026-12-03


### Row 132

Part
: zed-remote-server

Question
: until

Answer
: One stays per client version; nobody removes the old ones (limit zed-servers)

Form
: nobody

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 133

Part
: zed-remote-server

Question
: may

Answer
: Zed; its settings on the lab are the composition's (rust-analyzer's path only), written by the install app

Form
: declared

Stage
: installed

Checked
: designed

Day
: 2026-12-03


### Row 134

Part
: zed-remote-server

Question
: proof

Answer
: Not yet: proof author-sees-edit

Form
: unknown

Stage
: none

Checked
: designed

Day
: 2026-12-03


### Row 135

Part
: zed

Question
: what

Answer
: An editor; local on the lab machine today (the composition's rust-ide-zed command, its own data folder, the composition's settings), or a window elsewhere with remote development

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 136

Part
: zed

Question
: where

Answer
: Local: the lab machine the author works on, ~/.local/bin/rust-ide-zed linked to the gc root's command by the install app. Remote: his own machine, not installed (question author-machine answered: the lab itself for now)

Form
: asked

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 137

Part
: zed

Question
: whose

Answer
: Zed Industries makes it; the install app installs it from the composition; the author runs it (decisions 2026-12-03-zed-local-now-remote-kept, 2026-12-03-zed-server-follows-the-client)

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 138

Part
: zed

Question
: whence

Answer
: nixpkgs' zed-editor at the locked revision - an upstream stable release until the rhizcut: nix eval --raw .#packages.SYSTEM.zed.version

Form
: asked

Stage
: lock

Checked
: read

Day
: 2026-12-03


### Row 139

Part
: zed

Question
: until

Answer
: Local: until a pin move lands (auto_update is off). Remote: until its own update, which changes the lab server it needs

Form
: declared

Stage
: installed

Checked
: read

Day
: 2026-12-03


### Row 140

Part
: zed

Question
: proof

Answer
: Local, 2026-12-03: opened on the GTX 1080 and started the composition's rust-analyzer wrapper (research rust-ide-zed-on-the-lab-measured); whether he sees agents' edits live is not measured (proof author-sees-edit)

Form
: unknown

Stage
: running

Checked
: read

Day
: 2026-12-03
