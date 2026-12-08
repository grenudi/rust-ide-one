<!-- Generated from data/ by tad. Do not edit by hand. -->

# Features

<a id="goto-definition"></a>
### Go to definition, implementation, type

Area
: navigation

Vs
: F12 and Ctrl+F12 go to the declaration, implementation or type; peek shows it in place

Server
: rust-analyzer answers definition, implementation, type definition, also into the standard library and crate sources

Zed
: Yes: go to definition, implementation, type definition; multi-buffer for several

Agents
: Yes: the bridge's definition tool and Claude Code's LSP tool

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="find-references"></a>
### Find all references

Area
: navigation

Vs
: Shift+F12 lists every use with a preview; CodeLens shows the count above a member

Server
: Exact uses, not text matches (measured: 4 real uses where text found 20 hits)

Zed
: Yes: find all references in a multi-buffer

Agents
: Yes: the bridge's references tool, the LSP tool; 'No references found' while rust-analyzer still loads (item rust-ide-bridge-gaps)

Status
: partial

Gap
: The bridge gives no readiness signal, so an early empty answer looks like no uses

Owner
: the bridge

Backlog
: rust-ide-bridge-gaps

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="symbol-search"></a>
### Outline and symbol search

Area
: navigation

Vs
: Ctrl+T finds any type or member in the solution; the document outline lists a file's members

Server
: document and workspace symbols

Zed
: Yes: outline, project symbol search

Agents
: Yes: the LSP tool's symbols; the bridge's symbol lookup

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="call-hierarchy"></a>
### Call hierarchy

Area
: navigation

Vs
: Who calls this, and whom does it call, as a tree

Server
: incoming and outgoing calls

Zed
: No call hierarchy view in the stable we lock (not checked further)

Agents
: Yes: Claude Code's LSP tool answers call hierarchy

Status
: partial

Gap
: The author has no view of it; agents do

Owner
: zed

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="completion"></a>
### Completion, signature help, inlay hints

Area
: editing

Vs
: IntelliSense: member lists, parameter info, inline type and parameter hints

Server
: Full: completion with imports, signature help, inlay hints for types, parameters, chaining

Zed
: Yes, all three

Agents
: Not needed: an agent writes text

Status
: have

Gap
: none

Owner
: rust-analyzer

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="rename"></a>
### Rename symbol

Area
: refactoring

Vs
: Ctrl+R R renames across the solution with a preview of every change

Server
: Exact rename, files too

Zed
: Yes, with a multi-buffer of the changes

Agents
: Yes: the bridge's rename_symbol with our two carried fixes (exit on EOF, fresh buffers); applying edits to disk is the agent's step with rust-analyzer-mcp

Status
: partial

Gap
: No preview step for an agent; readiness gap; the bridge is unmaintained upstream

Owner
: the bridge

Backlog
: rust-ide-bridge-gaps

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="code-actions"></a>
### Quick actions and refactorings

Area
: refactoring

Vs
: The lightbulb: extract method, inline, change signature, introduce variable, implement interface, generate constructor

Server
: Many assists: extract function, variable, module, inline, change signature, generate impl, add missing match arms, fill struct fields

Zed
: Yes: code actions menu (Ctrl+.) lists them

Agents
: No: neither the bridge nor the LSP tool applies a code action

Status
: partial

Gap
: An agent cannot ask for an assist; it edits text instead

Owner
: the bridge

Backlog
: rust-ide-acp-lsp-upstream

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="imports-format"></a>
### Organize imports and format

Area
: editing

Vs
: Remove and sort usings; format document and on save; .editorconfig

Server
: Import assists; rustfmt formats; the file's rustfmt.toml

Zed
: Yes: format on save, editorconfig read

Agents
: cargo fmt and the project's checks

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="live-diagnostics"></a>
### Live errors and warnings

Area
: diagnostics

Vs
: Squiggles as you type, the Error List, filters by project and severity

Server
: Syntax and semantic errors at once; cargo check (clippy, by our settings) after save

Zed
: Yes: squiggles, project diagnostics panel

Agents
: Yes: the bridge's diagnostics tool; the LSP tool reports after each edit

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="quick-fix"></a>
### Quick fix for a diagnostic

Area
: diagnostics

Vs
: The lightbulb on an error offers the fix (add using, implement member, fix spelling)

Server
: Compiler and clippy suggestions as code actions

Zed
: Yes

Agents
: No (same as code-actions)

Status
: partial

Gap
: Agents read the suggestion in the message and apply it as text

Owner
: the bridge

Backlog
: rust-ide-acp-lsp-upstream

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="analyzers"></a>
### Code analysis and style rules

Area
: diagnostics

Vs
: Roslyn analyzers and rule sets, with severities set per project

Server
: clippy through check.command (settings/rust-analyzer.toml), the lints in Cargo.toml

Zed
: Yes: shown as diagnostics

Agents
: Yes: the same file for every client

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="run-test-from-code"></a>
### Run and debug from the code

Area
: running

Vs
: Run test and debug test links in the editor; Ctrl+F5 runs

Server
: Runnables: run, test, debug for a function or module

Zed
: Yes: run buttons in the gutter, tasks

Agents
: cargo test, cargo run in the shell

Status
: partial

Gap
: Not measured here in the composition's Zed; tasks for make verify not declared

Owner
: composition

Backlog
: rust-ide-run-debug-profile

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="test-explorer"></a>
### Test explorer

Area
: running

Vs
: A tree of every test with pass, fail and run-selected

Server
: Runnables list the tests; cargo nextest gives machine-readable results

Zed
: No test tree panel

Agents
: cargo nextest in the shell

Status
: gap

Gap
: No panel; a task running nextest is the nearest

Owner
: zed

Backlog
: rust-ide-run-debug-profile

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="debugger"></a>
### Debugger

Area
: running

Vs
: Breakpoints, watch, call stack, edit and continue

Server
: None: a debug adapter (lldb, CodeLLDB) is separate

Zed
: Zed has a debugger on the Debug Adapter Protocol; none is pinned or set here

Agents
: No

Status
: gap

Gap
: No adapter in the composition; lldb 21.1.8 is in the locked nixpkgs, codelldb is not

Owner
: composition

Backlog
: rust-ide-run-debug-profile

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="profiler"></a>
### Profiler and diagnostic tools

Area
: running

Vs
: CPU and memory profiler, live graphs, performance tips

Server
: None

Zed
: None

Agents
: No

Status
: later

Gap
: samply, cargo-flamegraph and heaptrack are in the locked nixpkgs and run from a task

Owner
: composition

Backlog
: rust-ide-run-debug-profile

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="coverage"></a>
### Code coverage

Area
: running

Vs
: Coverage colours the editor after a test run

Server
: None

Zed
: None

Agents
: cargo llvm-cov in the shell

Status
: later

Gap
: A report, not a view

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="edit-and-continue"></a>
### Hot reload and edit-and-continue

Area
: running

Vs
: Change code in a paused or running program

Server
: None

Zed
: None

Agents
: No

Status
: not-wanted

Gap
: Rust has no such thing; not a goal

Owner
: none

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="project-panel"></a>
### Solution Explorer and workspace

Area
: project

Vs
: A tree of the solution's projects and files, several projects at once

Server
: Cargo workspaces and linked projects: one rust-analyzer per workspace root

Zed
: Yes: the project panel, several folders in one window

Agents
: A bridge per worktree (about 1.6 GB each)

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="dependencies"></a>
### Package management

Area
: project

Vs
: NuGet manager: search, versions, update, vulnerabilities

Server
: Cargo.toml completes keys through its schema; no crate search

Zed
: Nothing special

Agents
: cargo add, cargo audit and cargo deny in the shell

Status
: later

Gap
: Crate and version completion from crates.io, and an audit view

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="config-schemas"></a>
### Schema-aware config editing

Area
: config

Vs
: JSON, XML and settings files complete and are checked against their schema while typed

Server
: Tombi: completion and errors from a #:schema line, tombi.toml, or SchemaStore (Cargo.toml, pyproject.toml built in)

Zed
: Only the TOML extension: colours, no server, nothing checked

Agents
: Not needed

Status
: gap

Gap
: Tombi not pinned or enabled; osfact's files already name their schema (27 of 119 .toml in linux-phone-oco); tad's and idealkb's files have no schema

Owner
: the format owners publish, the composition wires

Backlog
: rust-ide-toml-schemas-in-zed

Day
: 2026-12-03

Source
: rust-ide-toml-schemas-measured


<a id="one-config"></a>
### One declared configuration

Area
: config

Vs
: Tools > Options, synchronised settings; the .editorconfig and solution settings beside the code

Server
: One rust-analyzer.toml read by every client

Zed
: settings.json linked at every start from the flake

Agents
: Same rust-analyzer.toml

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="find-in-files"></a>
### Find and replace in files

Area
: search

Vs
: Ctrl+Shift+F with scope, regex, preview, replace all

Server
: Not a server's job

Zed
: Yes: project search with regex and a multi-buffer

Agents
: grep, and the semantic tools where a name is not unique

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="source-control"></a>
### Git: changes, diff, commit, blame, history

Area
: vcs

Vs
: Git Changes window, diff and merge editor, blame, history of a file

Server
: Not a server's job

Zed
: Yes: git panel, diff, blame, stage hunks; conflict markers shown

Agents
: git and gh in the shell; land for our changes

Status
: have

Gap
: none

Owner
: zed

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="pull-requests"></a>
### Pull requests and code review in the IDE

Area
: vcs

Vs
: GitHub extension: create, review and comment

Server
: None

Zed
: None in the stable we lock

Agents
: gh

Status
: later

Gap
: Review happens in the browser and with gh

Owner
: zed

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="scale"></a>
### Sensible size on the display

Area
: display

Vs
: Scales with Windows' display scale; fonts and UI in the Options

Server
: Not a server's job

Zed
: Wayland: the compositor's scale (here 1.0); X11: GPUI_X11_SCALE_FACTOR, else Xft.dpi, else RandR; ui_font_size 16 and buffer_font_size 15 px by default

Agents
: n/a

Status
: partial

Gap
: The display's own data gives 1.0 at 92.5 dpi, which is correct and still small to the author: the size is a viewing-distance choice

Owner
: the composition's settings, fitted to the author

Backlog
: rust-ide-scale-rule

Day
: 2026-12-03

Source
: rust-ide-scale-measured


<a id="font"></a>
### A good free font

Area
: display

Vs
: Consolas by default, any installed font, ligatures off by default

Server
: n/a

Zed
: Lilex bundled (OFL), IBM Plex Sans for the UI; any installed family by name; ligatures and features settable

Agents
: n/a

Status
: partial

Gap
: The author has not picked; a narrower alternative needs the nix font in the data folder's fonts

Owner
: composition

Backlog
: rust-ide-font-default

Day
: 2026-12-03

Source
: rust-ide-fonts-compared


<a id="themes"></a>
### Themes and contrast

Area
: display

Vs
: Themes, high contrast, colour-blind-safe themes

Server
: n/a

Zed
: Yes: themes, extensions

Agents
: n/a

Status
: have

Gap
: none

Owner
: zed

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="watch-the-agent"></a>
### The author watches an agent's work

Area
: agents

Vs
: Copilot chat edits appear in the editor with a diff to accept

Server
: n/a

Zed
: Zed reloads files changed on disk; the agent panel follows an agent hosted in Zed (ACP)

Agents
: An agent in our fleet can open a file in the author's window with the Zed CLI (-e, path:line); not tried

Status
: partial

Gap
: Following works for ACP agents only; a fleet agent has no window unless it opens one

Owner
: composition

Backlog
: rust-ide-show-in-the-ide

Day
: 2026-12-03

Source
: rust-ide-agents-use-the-ide


<a id="agent-lsp-in-zed"></a>
### Zed's own agent works through the language server

Area
: agents

Vs
: n/a

Server
: ACP's lsp/servers and lsp/request would give an agent rust-analyzer through Zed

Zed
: Not in ACP yet (RFD PR #2154 open); a patch exists (ojkelly/zed 2dc1c62) to carry as our topic

Agents
: Fleet agents do not run in Zed, so this reaches only agents the author starts there

Status
: gap

Gap
: Ours to build as two topics (Zed side from a 578-line patch, adapter side new), not a wait; reaches agents the author starts in Zed, not the fleet

Owner
: the composition (topics on grenudi/zed and a claude-agent-acp fork)

Backlog
: rust-ide-zed-lsp-topic

Day
: 2026-12-03

Source
: rust-ide-agents-use-the-ide


<a id="code-lens"></a>
### Code lens

Area
: navigation

Vs
: Reference counts, test status and author above each member

Server
: rust-analyzer sends lenses: Run, Debug, references, implementations

Zed
: Not known: run buttons exist; lenses as such not checked here

Agents
: n/a

Status
: not-known

Gap
: To check in the composition's Zed

Owner
: zed

Day
: 2026-12-03

Source
: rust-ide-visual-studio-reference


<a id="lang-rust"></a>
### Rust (9 files here, 282 in lab-tools)

Area
: language

Vs
: C# support: the reference

Server
: rust-analyzer, pinned by flake.lock, one settings file

Zed
: Native, with the composition's rust-analyzer

Agents
: Bridge and LSP tool

Status
: have

Gap
: none

Owner
: composition

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-nix"></a>
### Nix (flake.nix, shell.nix, nixpkgs.nix)

Area
: language

Vs
: Diagnostics, completion, go to definition, format on save

Server
: nil (MIT, nixpkgs 2026-07-23): diagnostics, completion, go to definition, rename, format by nixfmt; nixd (LGPL-3.0, 2.9.4): completion of nixpkgs and option attributes by evaluation; statix and deadnix lint

Zed
: The nix extension (unverified id): highlighting and a language server from PATH; not set up here

Agents
: Through the front and the LSP tool: nil gives diagnostics, hover, definition and rename (proof: Undefined name)

Status
: have

Gap
: nixd (option completion by evaluation) not wired; format by nixfmt is Zed's

Owner
: a language server, wired by the composition

Backlog
: rust-ide-nix-make-toml-support

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-makefile"></a>
### Makefile (Makefile in every repository)

Area
: language

Vs
: Highlighting, target completion, lint

Server
: No full language server exists: checkmake 0.3.2 (MIT) lints; mbake 1.4.6 (MIT) formats and lints

Zed
: The community Make extension (caius/zed-make): tree-sitter only, no server

Agents
: Through the front: diagnostics are checkmake's findings (proof); no server, no hover or rename

Status
: partial

Gap
: No language server exists; mbake formatting not wired

Owner
: the composition (no upstream server)

Backlog
: rust-ide-nix-make-toml-support

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-toml"></a>
### TOML (Cargo.toml, tad.toml, tables.toml, idealkb.toml, osfact parts, device.toml)

Area
: language

Vs
: Schema completion and error marks, format

Server
: Tombi 1.11.3 pinned by flake.lock, one wrapper

Zed
: TOML extension: colours only; Tombi extension adds the server

Agents
: Through the lazy front and Claude Code's LSP tool: Tombi starts when a TOML file is touched; a misspelled key in an osfact part gets the owner's schema error (proof: tests/languages.rs)

Status
: have

Gap
: Schemas stay with their owners: tad's and idealkb's files have none yet and some osfact-family files lack the #:schema line

Owner
: the composition wires, the format owners publish

Backlog
: rust-ide-toml-schemas-in-zed

Day
: 2026-12-03

Source
: rust-ide-toml-schemas-measured


<a id="lang-json"></a>
### JSON (the base's data/, workflows' schema files, plugin manifests)

Area
: language

Vs
: Schema completion, errors, format

Server
: vscode-json-languageserver from vscode-langservers-extracted 1.143 (MIT), schemas from SchemaStore or a $schema key

Zed
: Native; Zed fetches the server itself with npm (unverified detail)

Agents
: Through the front and the LSP tool: vscode-json-language-server gives syntax errors (proof)

Status
: partial

Gap
: Schemas from SchemaStore need settings the bridge cannot send (issue #41); a $schema key in the file works

Owner
: the composition pins

Backlog
: rust-ide-json-yaml-markdown-shell-support

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-yaml"></a>
### YAML (.github/workflows/*.yml)

Area
: language

Vs
: Completion and errors from the GitHub workflow schema

Server
: yaml-language-server 2.0.0 (MIT): schemas from SchemaStore by file name, so workflows get theirs; actionlint 1.7.12 (MIT) checks the logic

Zed
: Native with redhat yaml-language-server; Prettier formats (zed docs)

Agents
: Through the front and the LSP tool: yaml-language-server gives syntax errors (proof)

Status
: partial

Gap
: Workflow schemas from SchemaStore need settings the bridge cannot send; a modeline pins one; actionlint not wired

Owner
: the composition pins

Backlog
: rust-ide-json-yaml-markdown-shell-support

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-markdown"></a>
### Markdown (34 files in this repository alone)

Area
: language

Vs
: Outline, link checks, preview

Server
: marksman (MIT, nixpkgs 2026-02-08): links, headings, completion, diagnostics; markdown-oxide (Apache-2.0) the note-taking variant

Zed
: Native: tree-sitter, Prettier, preview; language server N/A until one is added

Agents
: Through the front and the LSP tool: marksman marks a broken link (proof)

Status
: have

Gap
: none

Owner
: a language server, wired by the composition

Backlog
: rust-ide-json-yaml-markdown-shell-support

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-shell"></a>
### Shell (sh scripts: 30 in lab-tools, 3 here)

Area
: language

Vs
: Diagnostics, completion

Server
: bash-language-server 5.8.1 (MIT) with shellcheck 0.11.0 (GPL-3.0, run as a program) and shfmt 3.14.1 (BSD-3)

Zed
: Native bash; server fetched with npm (unverified detail)

Agents
: Through the front and the LSP tool: bash-language-server with shellcheck on its PATH (proof: SC2086)

Status
: have

Gap
: shfmt formatting not wired

Owner
: the composition pins

Backlog
: rust-ide-json-yaml-markdown-shell-support

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-kdl"></a>
### KDL

Area
: language

Vs
: n/a

Server
: kdlfmt 0.1.7 formats

Zed
: A KDL extension exists

Agents
: n/a

Status
: not-wanted

Gap
: No file of this kind in rust-ide-one, ideal-agent, ideal-knowledge-base or lab-tools; one .kdl in all of ~/Projects

Owner
: none

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-typos"></a>
### Spelling in code and prose

Area
: language

Vs
: Not by default

Server
: typos-lsp 0.1.56 (MIT) marks misspelled words in any file

Zed
: Via an extension (unverified)

Agents
: No

Status
: later

Gap
: A cheap fix for the author's typos worry, after the named languages

Owner
: the composition pins

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-sql"></a>
### SQL (37 files here: records/ and queries/, DuckDB's dialect)

Area
: language

Vs
: Completion and errors against the database

Server
: sqruff 0.40.0 (Rust; licence to check) lints and formats several dialects, DuckDB among them (to confirm); postgres-language-server 0.28.2 is Postgres only; sqls 0.2.48 is quiet

Zed
: SQL extension: colours only

Agents
: No

Status
: not-known

Gap
: Whether sqruff understands our queries (they use DuckDB features) is not tried

Owner
: a language server

Day
: 2026-12-03

Source
: rust-ide-languages-measured


<a id="lang-c-kernel"></a>
### C in the kernel (clangd, from kbuild's own records)

Area
: language

Vs
: references, rename, hover and live compile errors on a big C project

Server
: clangd on the compile database rust-ide-compdb makes from the .cmd records of the build in O=

Zed
: Zed's own C server is replaced by our wrapper: all of it

Agents
: the front's definition, references, rename, diagnostics, by name too

Status
: partial

Gap
: the build tooling does not yet run rust-ide-compdb after a build; clangd's full-tree memory is not measured (586 MiB peak on 275 compiles)

Owner
: lab-tools (compdb after a build), the composition (memory)

Backlog
: rust-ide-compdb-in-kernel-builds

Day
: 2026-12-03

Source
: c-kernel-dts-kconfig-servers


<a id="kernel-style-check"></a>
### Kernel style findings on what you changed (checkpatch)

Area
: diagnostics

Vs
: Visual Studio marks style breaks as you type; the kernel's reviewers mark them on the patch

Server
: checkpatch.pl from the kernel tree, run on the working tree's diff: only the changed lines, one 'file:line: level: text' per finding (measured)

Zed
: nothing yet: a task shows the text in the terminal; marks inline need our small language server (rung 2)

Agents
: nothing yet: the front's diagnostics will return it beside clangd's

Status
: gap

Gap
: the table has no checks section; no runner; no adapter

Owner
: the composition (table, library, front), then Zed's adapter

Backlog
: kernel-checks-in-the-table

Day
: 2026-12-03

Source
: kernel-checks-measured


<a id="kernel-sparse"></a>
### Sparse: the kernel's own type checker for C (endianness, locks, address spaces)

Area
: diagnostics

Vs
: a deeper analyser than the compiler, run on request or in the build

Server
: sparse (nixpkgs 0.6.4), run on the compile's own flags plus the arch's CHECKFLAGS; make C=1 does it in the build

Zed
: a task on the current file, once measured

Agents
: the front's check tool, once measured

Status
: not-known

Gap
: not measured on this tree's LLVM=1 flags; whether C=2 checks without recompiling

Owner
: the composition

Backlog
: kernel-sparse-measured

Day
: 2026-12-03

Source
: kernel-checks-measured


<a id="kernel-dt-checks"></a>
### Devicetree against its bindings (dtbs_check, dt_binding_check)

Area
: diagnostics

Vs
: a config file checked against the schema it must follow

Server
: dt-schema's two make targets; kylebonnici's dts-lsp checks bindings inline

Zed
: dts-lsp when packaged (inline); a task for the dtb of the open file

Agents
: lpoco-bringup dt-check in a container today; the front's check tool next

Status
: partial

Gap
: runs only by hand in the lane; not a gate; not a named check; dts-lsp not packaged

Owner
: lab-tools (the gate), the composition (the named check, dts-lsp)

Backlog
: kernel-gate-in-lab-tools

Day
: 2026-12-03

Source
: kernel-tools-how-they-are-used


<a id="kernel-semantic-patch"></a>
### Semantic patches over the whole tree (Coccinelle)

Area
: refactoring

Vs
: a refactoring that understands the code and changes every call site

Server
: spatch 1.3.1 with SmPL files; patch mode answers a diff; the tree has 76 ready-made ones and a .cocciconfig

Zed
: a task on a file or directory; the result is a diff in the git panel

Agents
: the front's check tool with a .cocci file, answering the diff

Status
: gap

Gap
: not in the lab's pins; no home for our own semantic patches

Owner
: the composition (task, tool), the lane (the patches)

Backlog
: kernel-cocci-named-check

Day
: 2026-12-03

Source
: kernel-tools-how-they-are-used


<a id="kernel-gate"></a>
### The gate before a series leaves (checkpatch strict, W=1, dtbs_check, trailers)

Area
: vcs

Vs
: a build server refusing a pull request that fails its checks

Server
: the same checks at range scope, run by one binary; the run's record lists the tools that ran

Zed
: not in the IDE on purpose: a refusal in an editor is skipped

Agents
: the lane's land-check refuses; agents read its record

Status
: gap

Gap
: checks ran by hand in builders' sessions; trailers (Co-Authored-By versus the kernel's Assisted-by) undecided

Owner
: lab-tools and the walleye lane

Backlog
: kernel-gate-in-lab-tools

Day
: 2026-12-03

Source
: kernel-tools-how-they-are-used


<a id="kernel-mail"></a>
### Preparing and sending patch series (b4, get_maintainer)

Area
: vcs

Vs
: pull requests: prepare, review, merge in the IDE

Server
: b4 prep, am, shazam; send by mail only

Zed
: not in the IDE

Agents
: b4 am and mbox for fetching series; prep --check set to the lane's checkpatch; never send

Status
: partial

Gap
: send only on the author's word (the guard refuses it already); b4's check command not yet set to ours

Owner
: the walleye lane, ideal-agent (the skill)

Backlog
: kernel-send-skill

Day
: 2026-12-03

Source
: src-b4-prep-docs


<a id="kernel-tags-and-elixir"></a>
### cscope, ctags and Elixir for files clangd cannot see

Area
: navigation

Vs
: go to definition in code that is not part of the build

Server
: universal-ctags, gtags, Bootlin's Elixir (public)

Zed
: not wanted beside clangd; Zed's outline reads any file

Agents
: git show TAG:PATH and git grep for unbuilt files; the public Elixir for a tag we do not hold

Status
: later

Gap
: unknown how many touched files lack a compile entry

Owner
: research (the count), then the composition

Backlog
: kernel-unbuilt-files-count

Day
: 2026-12-03

Source
: src-bootlin-elixir


<a id="kernel-pack"></a>
### One installable kernel pack (VS Code's profile or extension pack, Emacs' layer)

Area
: project

Vs
: a workspace that knows its project kind: its language servers, tasks and checks come together

Server
: packs/kernel/ declares the kinds, servers, checks, tasks, pins and b4 lines once; rust-ide-check list is the one list

Zed
: its grammar extensions, tasks and (later) server registration, from the pack

Agents
: the same front's tools and check tool; the skill is pointers into the list

Status
: gap

Gap
: nothing built: the table does not read packs yet

Owner
: the composition

Backlog
: kernel-checks-in-the-table

Day
: 2026-12-03

Source
: kernel-pack-prior-art


<a id="agents-use-ide"></a>
### Every agent that works on code uses the IDE

Area
: agents

Vs
: n/a: the agent is the author's copilot window

Server
: One rust-analyzer behind every client

Zed
: Zed does not host our sessions

Agents
: Offered to every session: the plugin is enabled in the user's settings and the front is lazy. Used by few: in the week to 2026-12-08, 3 of 134 sessions that worked on Rust called the bridge or the LSP tool, 86 changed .rs files by shell (ideal-agent ide-use, its research ide-use-measured)

Status
: partial

Gap
: Agents keep the habit of sed, perl and grep on Rust: until 2026-12-08 nothing a role reads at its start said to use the IDE. Now the builder, programmer and research-lead cards say it (ideal-agent decision 2026-12-08-rust-through-the-ide); the patrol counts the trend with ideal-agent ide-use, and this row turns have when sessions on Rust use it and none changes Rust by shell

Owner
: ideal-agent (the role cards), the bridge

Backlog
: rust-ide-enable-for-every-session

Day
: 2026-12-08

Source
: rust-ide-agents-use-the-ide
