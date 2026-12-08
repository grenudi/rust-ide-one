# rust-ide-one: what makes it a proper IDE

*For the author's review; nothing here is built. Every line is made from the rows of this repository's knowledge base by one named query (`tad q features-doc`); to change the document, change the rows. Visual Studio for C# is the reference.*

**In short.** An editor shows text. An IDE also understands the project: it knows which name is which, marks mistakes while you type, fixes and renames safely, runs and debugs, and checks every config file against what it should say. Visual Studio for C# is the reference. Measured against it on 2026-12-03, rust-ide-one is strong where rust-analyzer does the work (finding, reading, renaming and diagnosing Rust, for the author in Zed and, with some gaps, for agents) and thin in four places the author noticed or would hit next: config files are not checked (TOML shows colours only), Nix and Makefile and most of the other file kinds we use have no server set up, the size and font are Zed's defaults, and most agents do not use the IDE: every session is offered it, yet in the week to 2026-12-08 only 3 of 134 sessions that worked on Rust called it (counted by ideal-agent ide-use). Every gap has an owner and a backlog item; nothing here is built yet.

*For example.* Think of a word processor and a proofreader. An editor is the word processor: you type, it shows. An IDE is the word processor with a proofreader sitting beside you who has read the whole book: when you rename a character, they change every mention and not the word in someone else's quote; when you misspell a field of a form, they underline it before you hand the form in. A config file with a schema is a form with a proofreader who knows which boxes exist. Today the proofreader is at the Rust desk only; the forms (TOML, Nix, Makefile) have none yet.

**For the review.** What the author decides: whether the statuses and gaps in the table are right; the sizes after trying three; the font after seeing three; the order of the work; and whether the plugin may be enabled in his own settings file once the helper is cheap. What waits on messages from the Top to the owners of osfact, tad and idealkb: the schema items.

## Where it stands

| Status | How many | What it means |
|---|---|---|
| have | 16 | works, for the author and as far as it matters for agents |
| partial | 16 | works for some of the people or kinds of file; the gap is named |
| GAP | 8 | missing; an owner and an item exist |
| later | 6 | wanted, after the gaps |
| not known yet | 3 | not looked at yet - the work is to look |
| not wanted | 2 | does not apply to Rust or to our files |

## The features at a glance

| Area | Feature | Stands | Who closes the gap | Item |
|---|---|---|---|---|
| Finding your way | Go to definition, implementation, type | have | - | - |
| Finding your way | Outline and symbol search | have | - | - |
| Finding your way | Call hierarchy | partial | zed | - |
| Finding your way | Find all references | partial | the bridge | `rust-ide-bridge-gaps` |
| Finding your way | cscope, ctags and Elixir for files clangd cannot see | later | research (the count), then the composition | `kernel-unbuilt-files-count` |
| Finding your way | Code lens | not known yet | zed | - |
| Writing | Completion, signature help, inlay hints | have | - | - |
| Writing | Organize imports and format | have | - | - |
| Changing safely | Quick actions and refactorings | partial | the bridge | `rust-ide-acp-lsp-upstream` |
| Changing safely | Rename symbol | partial | the bridge | `rust-ide-bridge-gaps` |
| Changing safely | Semantic patches over the whole tree (Coccinelle) | GAP | the composition (task, tool), the lane (the patches) | `kernel-cocci-named-check` |
| Seeing mistakes | Code analysis and style rules | have | - | - |
| Seeing mistakes | Live errors and warnings | have | - | - |
| Seeing mistakes | Devicetree against its bindings (dtbs_check, dt_binding_check) | partial | lab-tools (the gate), the composition (the named check, dts-lsp) | `kernel-gate-in-lab-tools` |
| Seeing mistakes | Quick fix for a diagnostic | partial | the bridge | `rust-ide-acp-lsp-upstream` |
| Seeing mistakes | Kernel style findings on what you changed (checkpatch) | GAP | the composition (table, library, front), then Zed's adapter | `kernel-checks-in-the-table` |
| Seeing mistakes | Sparse: the kernel's own type checker for C (endianness, locks, address spaces) | not known yet | the composition | `kernel-sparse-measured` |
| Running and finding out | Run and debug from the code | partial | composition | `rust-ide-run-debug-profile` |
| Running and finding out | Debugger | GAP | composition | `rust-ide-run-debug-profile` |
| Running and finding out | Test explorer | GAP | zed | `rust-ide-run-debug-profile` |
| Running and finding out | Code coverage | later | composition | - |
| Running and finding out | Profiler and diagnostic tools | later | composition | `rust-ide-run-debug-profile` |
| Running and finding out | Hot reload and edit-and-continue | not wanted | - | - |
| The project | Solution Explorer and workspace | have | - | - |
| The project | One installable kernel pack (VS Code's profile or extension pack, Emacs' layer) | GAP | the composition | `kernel-checks-in-the-table` |
| The project | Package management | later | composition | - |
| Configuration files | One declared configuration | have | - | - |
| Configuration files | Schema-aware config editing | GAP | the format owners publish, the composition wires | `rust-ide-toml-schemas-in-zed` |
| Searching | Find and replace in files | have | - | - |
| Version control | Git: changes, diff, commit, blame, history | have | - | - |
| Version control | Preparing and sending patch series (b4, get_maintainer) | partial | the walleye lane, ideal-agent (the skill) | `kernel-send-skill` |
| Version control | The gate before a series leaves (checkpatch strict, W=1, dtbs_check, trailers) | GAP | lab-tools and the walleye lane | `kernel-gate-in-lab-tools` |
| Version control | Pull requests and code review in the IDE | later | zed | - |
| The screen | Themes and contrast | have | - | - |
| The screen | A good free font | partial | composition | `rust-ide-font-default` |
| The screen | Sensible size on the display | partial | the composition's settings, fitted to the author | `rust-ide-scale-rule` |
| Agents | Every agent that works on code uses the IDE | partial | ideal-agent (the role cards), the bridge | `rust-ide-enable-for-every-session` |
| Agents | The author watches an agent's work | partial | composition | `rust-ide-show-in-the-ide` |
| Agents | Zed's own agent works through the language server | GAP | the composition (topics on grenudi/zed and a claude-agent-acp fork) | `rust-ide-zed-lsp-topic` |
| Languages | Markdown (34 files in this repository alone) | have | - | `rust-ide-json-yaml-markdown-shell-support` |
| Languages | Nix (flake.nix, shell.nix, nixpkgs.nix) | have | - | `rust-ide-nix-make-toml-support` |
| Languages | Rust (9 files here, 282 in lab-tools) | have | - | - |
| Languages | Shell (sh scripts: 30 in lab-tools, 3 here) | have | - | `rust-ide-json-yaml-markdown-shell-support` |
| Languages | TOML (Cargo.toml, tad.toml, tables.toml, idealkb.toml, osfact parts, device.toml) | have | - | `rust-ide-toml-schemas-in-zed` |
| Languages | C in the kernel (clangd, from kbuild's own records) | partial | lab-tools (compdb after a build), the composition (memory) | `rust-ide-compdb-in-kernel-builds` |
| Languages | JSON (the base's data/, workflows' schema files, plugin manifests) | partial | the composition pins | `rust-ide-json-yaml-markdown-shell-support` |
| Languages | Makefile (Makefile in every repository) | partial | the composition (no upstream server) | `rust-ide-nix-make-toml-support` |
| Languages | YAML (.github/workflows/*.yml) | partial | the composition pins | `rust-ide-json-yaml-markdown-shell-support` |
| Languages | Spelling in code and prose | later | the composition pins | - |
| Languages | SQL (37 files here: records/ and queries/, DuckDB's dialect) | not known yet | a language server | - |
| Languages | KDL | not wanted | - | - |

### Finding your way

<details><summary><b>Go to definition, implementation, type</b> - have</summary>

- *Visual Studio:* F12 and Ctrl+F12 go to the declaration, implementation or type; peek shows it in place
- *The language's server:* rust-analyzer answers definition, implementation, type definition, also into the standard library and crate sources
- *Zed today:* Yes: go to definition, implementation, type definition; multi-buffer for several
- *Agents:* Yes: the bridge's definition tool and Claude Code's LSP tool
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Outline and symbol search</b> - have</summary>

- *Visual Studio:* Ctrl+T finds any type or member in the solution; the document outline lists a file's members
- *The language's server:* document and workspace symbols
- *Zed today:* Yes: outline, project symbol search
- *Agents:* Yes: the LSP tool's symbols; the bridge's symbol lookup
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Call hierarchy</b> - partial</summary>

- *Visual Studio:* Who calls this, and whom does it call, as a tree
- *The language's server:* incoming and outgoing calls
- *Zed today:* No call hierarchy view in the stable we lock (not checked further)
- *Agents:* Yes: Claude Code's LSP tool answers call hierarchy
- *Gap:* The author has no view of it; agents do
- *Owner:* zed
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Find all references</b> - partial</summary>

- *Visual Studio:* Shift+F12 lists every use with a preview; CodeLens shows the count above a member
- *The language's server:* Exact uses, not text matches (measured: 4 real uses where text found 20 hits)
- *Zed today:* Yes: find all references in a multi-buffer
- *Agents:* Yes: the bridge's references tool, the LSP tool; 'No references found' while rust-analyzer still loads (item rust-ide-bridge-gaps)
- *Gap:* The bridge gives no readiness signal, so an early empty answer looks like no uses
- *Owner:* the bridge; item `rust-ide-bridge-gaps`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>cscope, ctags and Elixir for files clangd cannot see</b> - later</summary>

- *Visual Studio:* go to definition in code that is not part of the build
- *The language's server:* universal-ctags, gtags, Bootlin's Elixir (public)
- *Zed today:* not wanted beside clangd; Zed's outline reads any file
- *Agents:* git show TAG:PATH and git grep for unbuilt files; the public Elixir for a tag we do not hold
- *Gap:* unknown how many touched files lack a compile entry
- *Owner:* research (the count), then the composition; item `kernel-unbuilt-files-count`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Code lens</b> - not known yet</summary>

- *Visual Studio:* Reference counts, test status and author above each member
- *The language's server:* rust-analyzer sends lenses: Run, Debug, references, implementations
- *Zed today:* Not known: run buttons exist; lenses as such not checked here
- *Agents:* n/a
- *Gap:* To check in the composition's Zed
- *Owner:* zed
- *Looked at:* 2026-12-03

</details>


### Writing

<details><summary><b>Completion, signature help, inlay hints</b> - have</summary>

- *Visual Studio:* IntelliSense: member lists, parameter info, inline type and parameter hints
- *The language's server:* Full: completion with imports, signature help, inlay hints for types, parameters, chaining
- *Zed today:* Yes, all three
- *Agents:* Not needed: an agent writes text
- *Gap:* none
- *Owner:* rust-analyzer
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Organize imports and format</b> - have</summary>

- *Visual Studio:* Remove and sort usings; format document and on save; .editorconfig
- *The language's server:* Import assists; rustfmt formats; the file's rustfmt.toml
- *Zed today:* Yes: format on save, editorconfig read
- *Agents:* cargo fmt and the project's checks
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>


### Changing safely

<details><summary><b>Quick actions and refactorings</b> - partial</summary>

- *Visual Studio:* The lightbulb: extract method, inline, change signature, introduce variable, implement interface, generate constructor
- *The language's server:* Many assists: extract function, variable, module, inline, change signature, generate impl, add missing match arms, fill struct fields
- *Zed today:* Yes: code actions menu (Ctrl+.) lists them
- *Agents:* No: neither the bridge nor the LSP tool applies a code action
- *Gap:* An agent cannot ask for an assist; it edits text instead
- *Owner:* the bridge; item `rust-ide-acp-lsp-upstream`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Rename symbol</b> - partial</summary>

- *Visual Studio:* Ctrl+R R renames across the solution with a preview of every change
- *The language's server:* Exact rename, files too
- *Zed today:* Yes, with a multi-buffer of the changes
- *Agents:* Yes: the bridge's rename_symbol with our two carried fixes (exit on EOF, fresh buffers); applying edits to disk is the agent's step with rust-analyzer-mcp
- *Gap:* No preview step for an agent; readiness gap; the bridge is unmaintained upstream
- *Owner:* the bridge; item `rust-ide-bridge-gaps`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Semantic patches over the whole tree (Coccinelle)</b> - GAP</summary>

- *Visual Studio:* a refactoring that understands the code and changes every call site
- *The language's server:* spatch 1.3.1 with SmPL files; patch mode answers a diff; the tree has 76 ready-made ones and a .cocciconfig
- *Zed today:* a task on a file or directory; the result is a diff in the git panel
- *Agents:* the front's check tool with a .cocci file, answering the diff
- *Gap:* not in the lab's pins; no home for our own semantic patches
- *Owner:* the composition (task, tool), the lane (the patches); item `kernel-cocci-named-check`
- *Looked at:* 2026-12-03

</details>


### Seeing mistakes

<details><summary><b>Code analysis and style rules</b> - have</summary>

- *Visual Studio:* Roslyn analyzers and rule sets, with severities set per project
- *The language's server:* clippy through check.command (settings/rust-analyzer.toml), the lints in Cargo.toml
- *Zed today:* Yes: shown as diagnostics
- *Agents:* Yes: the same file for every client
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Live errors and warnings</b> - have</summary>

- *Visual Studio:* Squiggles as you type, the Error List, filters by project and severity
- *The language's server:* Syntax and semantic errors at once; cargo check (clippy, by our settings) after save
- *Zed today:* Yes: squiggles, project diagnostics panel
- *Agents:* Yes: the bridge's diagnostics tool; the LSP tool reports after each edit
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Devicetree against its bindings (dtbs_check, dt_binding_check)</b> - partial</summary>

- *Visual Studio:* a config file checked against the schema it must follow
- *The language's server:* dt-schema's two make targets; kylebonnici's dts-lsp checks bindings inline
- *Zed today:* dts-lsp when packaged (inline); a task for the dtb of the open file
- *Agents:* lpoco-bringup dt-check in a container today; the front's check tool next
- *Gap:* runs only by hand in the lane; not a gate; not a named check; dts-lsp not packaged
- *Owner:* lab-tools (the gate), the composition (the named check, dts-lsp); item `kernel-gate-in-lab-tools`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Quick fix for a diagnostic</b> - partial</summary>

- *Visual Studio:* The lightbulb on an error offers the fix (add using, implement member, fix spelling)
- *The language's server:* Compiler and clippy suggestions as code actions
- *Zed today:* Yes
- *Agents:* No (same as code-actions)
- *Gap:* Agents read the suggestion in the message and apply it as text
- *Owner:* the bridge; item `rust-ide-acp-lsp-upstream`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Kernel style findings on what you changed (checkpatch)</b> - GAP</summary>

- *Visual Studio:* Visual Studio marks style breaks as you type; the kernel's reviewers mark them on the patch
- *The language's server:* checkpatch.pl from the kernel tree, run on the working tree's diff: only the changed lines, one 'file:line: level: text' per finding (measured)
- *Zed today:* nothing yet: a task shows the text in the terminal; marks inline need our small language server (rung 2)
- *Agents:* nothing yet: the front's diagnostics will return it beside clangd's
- *Gap:* the table has no checks section; no runner; no adapter
- *Owner:* the composition (table, library, front), then Zed's adapter; item `kernel-checks-in-the-table`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Sparse: the kernel's own type checker for C (endianness, locks, address spaces)</b> - not known yet</summary>

- *Visual Studio:* a deeper analyser than the compiler, run on request or in the build
- *The language's server:* sparse (nixpkgs 0.6.4), run on the compile's own flags plus the arch's CHECKFLAGS; make C=1 does it in the build
- *Zed today:* a task on the current file, once measured
- *Agents:* the front's check tool, once measured
- *Gap:* not measured on this tree's LLVM=1 flags; whether C=2 checks without recompiling
- *Owner:* the composition; item `kernel-sparse-measured`
- *Looked at:* 2026-12-03

</details>


### Running and finding out

<details><summary><b>Run and debug from the code</b> - partial</summary>

- *Visual Studio:* Run test and debug test links in the editor; Ctrl+F5 runs
- *The language's server:* Runnables: run, test, debug for a function or module
- *Zed today:* Yes: run buttons in the gutter, tasks
- *Agents:* cargo test, cargo run in the shell
- *Gap:* Not measured here in the composition's Zed; tasks for make verify not declared
- *Owner:* composition; item `rust-ide-run-debug-profile`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Debugger</b> - GAP</summary>

- *Visual Studio:* Breakpoints, watch, call stack, edit and continue
- *The language's server:* None: a debug adapter (lldb, CodeLLDB) is separate
- *Zed today:* Zed has a debugger on the Debug Adapter Protocol; none is pinned or set here
- *Agents:* No
- *Gap:* No adapter in the composition; lldb 21.1.8 is in the locked nixpkgs, codelldb is not
- *Owner:* composition; item `rust-ide-run-debug-profile`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Test explorer</b> - GAP</summary>

- *Visual Studio:* A tree of every test with pass, fail and run-selected
- *The language's server:* Runnables list the tests; cargo nextest gives machine-readable results
- *Zed today:* No test tree panel
- *Agents:* cargo nextest in the shell
- *Gap:* No panel; a task running nextest is the nearest
- *Owner:* zed; item `rust-ide-run-debug-profile`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Code coverage</b> - later</summary>

- *Visual Studio:* Coverage colours the editor after a test run
- *The language's server:* None
- *Zed today:* None
- *Agents:* cargo llvm-cov in the shell
- *Gap:* A report, not a view
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Profiler and diagnostic tools</b> - later</summary>

- *Visual Studio:* CPU and memory profiler, live graphs, performance tips
- *The language's server:* None
- *Zed today:* None
- *Agents:* No
- *Gap:* samply, cargo-flamegraph and heaptrack are in the locked nixpkgs and run from a task
- *Owner:* composition; item `rust-ide-run-debug-profile`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Hot reload and edit-and-continue</b> - not wanted</summary>

- *Visual Studio:* Change code in a paused or running program
- *The language's server:* None
- *Zed today:* None
- *Agents:* No
- *Gap:* Rust has no such thing; not a goal
- *Owner:* none
- *Looked at:* 2026-12-03

</details>


### The project

<details><summary><b>Solution Explorer and workspace</b> - have</summary>

- *Visual Studio:* A tree of the solution's projects and files, several projects at once
- *The language's server:* Cargo workspaces and linked projects: one rust-analyzer per workspace root
- *Zed today:* Yes: the project panel, several folders in one window
- *Agents:* A bridge per worktree (about 1.6 GB each)
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>

<details><summary><b>One installable kernel pack (VS Code's profile or extension pack, Emacs' layer)</b> - GAP</summary>

- *Visual Studio:* a workspace that knows its project kind: its language servers, tasks and checks come together
- *The language's server:* packs/kernel/ declares the kinds, servers, checks, tasks, pins and b4 lines once; rust-ide-check list is the one list
- *Zed today:* its grammar extensions, tasks and (later) server registration, from the pack
- *Agents:* the same front's tools and check tool; the skill is pointers into the list
- *Gap:* nothing built: the table does not read packs yet
- *Owner:* the composition; item `kernel-checks-in-the-table`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Package management</b> - later</summary>

- *Visual Studio:* NuGet manager: search, versions, update, vulnerabilities
- *The language's server:* Cargo.toml completes keys through its schema; no crate search
- *Zed today:* Nothing special
- *Agents:* cargo add, cargo audit and cargo deny in the shell
- *Gap:* Crate and version completion from crates.io, and an audit view
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>


### Configuration files

<details><summary><b>One declared configuration</b> - have</summary>

- *Visual Studio:* Tools > Options, synchronised settings; the .editorconfig and solution settings beside the code
- *The language's server:* One rust-analyzer.toml read by every client
- *Zed today:* settings.json linked at every start from the flake
- *Agents:* Same rust-analyzer.toml
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Schema-aware config editing</b> - GAP</summary>

- *Visual Studio:* JSON, XML and settings files complete and are checked against their schema while typed
- *The language's server:* Tombi: completion and errors from a #:schema line, tombi.toml, or SchemaStore (Cargo.toml, pyproject.toml built in)
- *Zed today:* Only the TOML extension: colours, no server, nothing checked
- *Agents:* Not needed
- *Gap:* Tombi not pinned or enabled; osfact's files already name their schema (27 of 119 .toml in linux-phone-oco); tad's and idealkb's files have no schema
- *Owner:* the format owners publish, the composition wires; item `rust-ide-toml-schemas-in-zed`
- *Looked at:* 2026-12-03

</details>


### Searching

<details><summary><b>Find and replace in files</b> - have</summary>

- *Visual Studio:* Ctrl+Shift+F with scope, regex, preview, replace all
- *The language's server:* Not a server's job
- *Zed today:* Yes: project search with regex and a multi-buffer
- *Agents:* grep, and the semantic tools where a name is not unique
- *Gap:* none
- *Owner:* composition
- *Looked at:* 2026-12-03

</details>


### Version control

<details><summary><b>Git: changes, diff, commit, blame, history</b> - have</summary>

- *Visual Studio:* Git Changes window, diff and merge editor, blame, history of a file
- *The language's server:* Not a server's job
- *Zed today:* Yes: git panel, diff, blame, stage hunks; conflict markers shown
- *Agents:* git and gh in the shell; land for our changes
- *Gap:* none
- *Owner:* zed
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Preparing and sending patch series (b4, get_maintainer)</b> - partial</summary>

- *Visual Studio:* pull requests: prepare, review, merge in the IDE
- *The language's server:* b4 prep, am, shazam; send by mail only
- *Zed today:* not in the IDE
- *Agents:* b4 am and mbox for fetching series; prep --check set to the lane's checkpatch; never send
- *Gap:* send only on the author's word (the guard refuses it already); b4's check command not yet set to ours
- *Owner:* the walleye lane, ideal-agent (the skill); item `kernel-send-skill`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>The gate before a series leaves (checkpatch strict, W=1, dtbs_check, trailers)</b> - GAP</summary>

- *Visual Studio:* a build server refusing a pull request that fails its checks
- *The language's server:* the same checks at range scope, run by one binary; the run's record lists the tools that ran
- *Zed today:* not in the IDE on purpose: a refusal in an editor is skipped
- *Agents:* the lane's land-check refuses; agents read its record
- *Gap:* checks ran by hand in builders' sessions; trailers (Co-Authored-By versus the kernel's Assisted-by) undecided
- *Owner:* lab-tools and the walleye lane; item `kernel-gate-in-lab-tools`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Pull requests and code review in the IDE</b> - later</summary>

- *Visual Studio:* GitHub extension: create, review and comment
- *The language's server:* None
- *Zed today:* None in the stable we lock
- *Agents:* gh
- *Gap:* Review happens in the browser and with gh
- *Owner:* zed
- *Looked at:* 2026-12-03

</details>


### The screen

<details><summary><b>Themes and contrast</b> - have</summary>

- *Visual Studio:* Themes, high contrast, colour-blind-safe themes
- *The language's server:* n/a
- *Zed today:* Yes: themes, extensions
- *Agents:* n/a
- *Gap:* none
- *Owner:* zed
- *Looked at:* 2026-12-03

</details>

<details><summary><b>A good free font</b> - partial</summary>

- *Visual Studio:* Consolas by default, any installed font, ligatures off by default
- *The language's server:* n/a
- *Zed today:* Lilex bundled (OFL), IBM Plex Sans for the UI; any installed family by name; ligatures and features settable
- *Agents:* n/a
- *Gap:* The author has not picked; a narrower alternative needs the nix font in the data folder's fonts
- *Owner:* composition; item `rust-ide-font-default`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Sensible size on the display</b> - partial</summary>

- *Visual Studio:* Scales with Windows' display scale; fonts and UI in the Options
- *The language's server:* Not a server's job
- *Zed today:* Wayland: the compositor's scale (here 1.0); X11: GPUI_X11_SCALE_FACTOR, else Xft.dpi, else RandR; ui_font_size 16 and buffer_font_size 15 px by default
- *Agents:* n/a
- *Gap:* The display's own data gives 1.0 at 92.5 dpi, which is correct and still small to the author: the size is a viewing-distance choice
- *Owner:* the composition's settings, fitted to the author; item `rust-ide-scale-rule`
- *Looked at:* 2026-12-03

</details>


### Agents

<details><summary><b>Every agent that works on code uses the IDE</b> - partial</summary>

- *Visual Studio:* n/a: the agent is the author's copilot window
- *The language's server:* One rust-analyzer behind every client
- *Zed today:* Zed does not host our sessions
- *Agents:* Offered to every session: the plugin is enabled in the user's settings and the front is lazy. Used by few: in the week to 2026-12-08, 3 of 134 sessions that worked on Rust called the bridge or the LSP tool, 86 changed .rs files by shell (ideal-agent ide-use, its research ide-use-measured)
- *Gap:* Agents keep the habit of sed, perl and grep on Rust: until 2026-12-08 nothing a role reads at its start said to use the IDE. Now the builder, programmer and research-lead cards say it (ideal-agent decision 2026-12-08-rust-through-the-ide); the patrol counts the trend with ideal-agent ide-use, and this row turns have when sessions on Rust use it and none changes Rust by shell
- *Owner:* ideal-agent (the role cards), the bridge; item `rust-ide-enable-for-every-session`
- *Looked at:* 2026-12-08

</details>

<details><summary><b>The author watches an agent's work</b> - partial</summary>

- *Visual Studio:* Copilot chat edits appear in the editor with a diff to accept
- *The language's server:* n/a
- *Zed today:* Zed reloads files changed on disk; the agent panel follows an agent hosted in Zed (ACP)
- *Agents:* An agent in our fleet can open a file in the author's window with the Zed CLI (-e, path:line); not tried
- *Gap:* Following works for ACP agents only; a fleet agent has no window unless it opens one
- *Owner:* composition; item `rust-ide-show-in-the-ide`
- *Looked at:* 2026-12-03

</details>

<details><summary><b>Zed's own agent works through the language server</b> - GAP</summary>

- *Visual Studio:* n/a
- *The language's server:* ACP's lsp/servers and lsp/request would give an agent rust-analyzer through Zed
- *Zed today:* Not in ACP yet (RFD PR #2154 open); a patch exists (ojkelly/zed 2dc1c62) to carry as our topic
- *Agents:* Fleet agents do not run in Zed, so this reaches only agents the author starts there
- *Gap:* Ours to build as two topics (Zed side from a 578-line patch, adapter side new), not a wait; reaches agents the author starts in Zed, not the fleet
- *Owner:* the composition (topics on grenudi/zed and a claude-agent-acp fork); item `rust-ide-zed-lsp-topic`
- *Looked at:* 2026-12-03

</details>


## TOML and schemas

A schema is the list of boxes a form has. Tombi, a TOML helper that Zed can run, reads the schema a file names in its first line (a line starting with #:schema) and then completes keys and underlines the ones that do not exist. Our osfact files already name theirs: 27 of the 119 TOML files in the phone repositories. The owner of each format should publish its schema, because only the program that reads the file knows what it accepts; the composition's job is only to run Tombi. tad's and idealkb's files have none yet, and some osfact-family files lack the line.

**TOML: the composition pins Tombi and its Zed extension; each format's owner publishes its schema and pins #:schema in the file; the composition writes no schema** (`2026-12-03-toml-through-tombi-from-the-owners-schemas`)

<details><summary>the decision, why, and what was rejected</summary>

PROPOSED, for the author's review. The composition pins Tombi (nixpkgs) and enables the TOML and Tombi extensions; it points Zed at the pinned binary. Tombi reads the #:schema line each file carries, then SchemaStore for Cargo.toml and the like. The owner of a format (osfact for parts, distros, declarations, install and device files; tad-engine for tables.toml and tad.toml; ideal-knowledge-base for idealkb.toml) publishes the schema generated from its types and pins it in each file. Three items wait for a message from the Top to those owners.

*Why.* osfact already does it (27 files pin a schema, held byte-equal by a test); a schema written beside the type drifts from it (practice 46, one-research's 'ask the owner in a declared shape'). Tombi is what Zed's docs name, maintained, MIT, in the locked nixpkgs.

*Rejected.* Taplo: older, quieter, Zed has no extension pointing at it. Schemas written in this repository for others' files: they would drift and are not ours. A Zed-only association table in settings/zed.json mapping file names to schemas: it would be a second place that names each schema, beside the file's own line. VS Code's association settings: not our editor.

</details>


## Scale

On this machine the desktop (KDE) draws at 100 percent on a 24-inch screen whose size it knows to the millimetre: 92.5 dots per inch, which is an ordinary density, and Zed's text is an ordinary size for it. 'A bit small' is about how far the author sits, which no screen reports. So the screen's own data cannot choose the size by itself; what it can do is make one rule work on every screen: take the screen's millimetres, take one chosen reading distance, and give the text the same apparent size. The chosen distance is the author's, found by trying three sizes once. If he wants everything bigger, that is the desktop's own scale setting, not ours.

**Scale has three owners: KDE the screen's scale, Zed px to pixels, the composition only its two font sizes, set by one rule from the output's mm and a declared distance, fitted to the author's try** (`2026-12-03-scale-is-three-owners-one-rule`)

<details><summary>the decision, why, and what was rejected</summary>

PROPOSED, for the author's review. (1) If he wants every program bigger, that is KDE's scale, his desktop setting; the composition does not change it. (2) Zed turns a px and the desktop's scale into pixels; the composition does not fake a scale (no GPUI_X11_SCALE_FACTOR set by us). (3) The composition declares buffer_font_size and ui_font_size. A rule in the rust-ide-zed launcher computes them from the active output's pixels and millimetres (kscreen-doctor -j on KDE; the same on other desktops by their tool) and one declared target, and writes them into the settings it links at each start. The target is fitted once, from the author trying 16, 17, 18 px (UI 17, 18) on the lab monitor.

*Why.* Measured: this machine reports scale 1.0 and 92.5 dpi, so the display's data alone changes nothing; what is small to him is distance, which no display reports. The kmscon work reached the same shape: the physical size is the input, a target by device and distance is the policy, and compositors each carry their own.

*Rejected.* Setting GPUI_X11_SCALE_FACTOR or Xft.dpi: it would scale only Zed through a path Wayland does not use. A fixed bigger size: right for this monitor, wrong on a 4K one and on the lab's other screens. Asking the author for KDE's scale: it is his to change, not a default we set. Reading the scale in Zed's source and patching it: no upstream need yet.

</details>


## Fonts

Zed already ships a good free font, Lilex. The most compact free font that is still looked after is Iosevka: each letter is narrower, so about a fifth more characters fit on a line, which helps long lines in tables and SQL. The price is that the same size looks smaller, and the author already finds things small. So the proposal is to keep Lilex until he has seen Lilex, Iosevka and JetBrains Mono side by side, then pick. All are free to use and in the pinned package set.

**Font: Lilex (Zed's bundled, free) stays the default until the author has seen two; Iosevka, through nix, is the narrower alternative; JetBrains Mono the safe one beside it** (`2026-12-03-font-lilex-now-iosevka-narrow`)

<details><summary>the decision, why, and what was rejected</summary>

PROPOSED, for the author's review. The default stays Zed's bundled Lilex: free (OFL), ligatures, 0.6 em cell, nothing to install. The narrower alternative is Iosevka (0.5 em, about 20 percent more columns; the Term variant when ligatures should not span cells), installed through nix with fontconfig finding it from rust-ide-zed's data folder; the settings name both so he can switch by one line. JetBrains Mono is the taller, wider third to try. The author picks after seeing them side by side.

*Why.* Rows, tables and long lines in sql, toml and markdown reward columns; Iosevka is the densest free font that is actively kept (34.9.1). The one measured table of x-heights and cells (favtutor) and Zed's own history (it shipped Iosevka before Lilex) agree. Every candidate is OFL in the locked nixpkgs.

*Rejected.* Iosevka as the default now: a narrow cell makes the same px look smaller, and the author called it small already. Monaspace: 0.62 cell, five families, a style for readers not density. Martian Mono: 0.70. Maple: its CJK strength is not needed. Commit Mono and Recursive: not maintained. Source Code Pro, Hack, Fira Code, Cascadia: nothing over Lilex for our use. Sarasa: for mixed CJK only.

</details>


## The languages we use

The files we write are mostly Rust, SQL, Markdown, JSON, TOML, shell, a little YAML, Nix and Makefile. Each has a good free helper except two: Makefile has no real language server anywhere (a linter and a formatter are the most there is) and our SQL is DuckDB's dialect, which no helper is known to understand. The helpers are pinned the same way rust-analyzer is, so the author's Zed and the lab run the same versions. The author named Nix, Makefile and TOML, so they come first.

**Every file kind we use gets one pinned free server through the flake and settings/zed.json: nil, Tombi, marksman, yaml and json servers, bash with shellcheck; Make gets lint and format only** (`2026-12-03-each-kind-gets-its-pinned-server`)

<details><summary>the decision, why, and what was rejected</summary>

PROPOSED, for the author's review. Nix: nil with nixfmt (nixd later). TOML: Tombi. Makefile: the Make extension for colours, checkmake and mbake for lint and format (no server exists; the row says so). JSON: vscode-langservers-extracted. YAML: yaml-language-server with the workflow schema, actionlint beside. Markdown: marksman. Shell: bash-language-server with shellcheck and shfmt. SQL and spelling: tried after, not decided. Each is a nixpkgs package from flake.lock, started by lsp.NAME.binary.path, never fetched by Zed at run time. The named three (Nix, Makefile, TOML) first, the rest after; each lands with a test that starts the server on a broken fixture.

*Why.* The same rule as rust-analyzer: one version owner (flake.lock), the server the lab's agents and the author both run. All are in the locked nixpkgs (read by nix eval).

*Rejected.* Zed's own download of servers (npm at run time): unpinned, not offline, two versions beside one lock. nixd first: needs evaluation and is heavier; nil gives the author's named need now. Writing a Make server: out of our work; a lint and a formatter give most of it. Giving agents these servers through the bridge: not asked, and a second server needs the bridge's per-call routing first.

</details>


## Does every agent use the IDE?

Will every agent use the IDE from now on? Not yet, and not by turning a switch. The IDE for agents is a small helper that starts rust-analyzer for one project. It is only loaded in sessions that start inside three repositories, and our sessions start in the home folder, so most never have it; switching it on for everyone would cost every session about 1.6 GB, used or not. The plan: make the helper cost almost nothing until it is used, then switch it on for every session. Showing the author a window: an agent can open a file at a line in his open Zed window when he asks to see it; by default no, or nine agents would fight for his screen. Zed's own agent protocol (ACP) lets him watch an agent he starts inside Zed, but our agents run outside Zed, so it does not reach them.

**Agents inside Zed work through Zed's own rust-analyzer by two topics of ours (Zed side from ojkelly's patch, adapter side new), ranked first after the cutting; not a wait on upstream** (`2026-12-03-agents-through-zeds-rust-analyzer-by-our-topics`)

<details><summary>the decision, why, and what was rejected</summary>

PROPOSED, for the author's review. The Zed side of ACP's LSP proxy is carried as the first topic on grenudi/zed, rebased from ojkelly's 578-line patch onto the stable tag the cutting builds; a fork of claude-agent-acp carries the second, the tool pair that calls it. Order: the rhizoid cutting (zed-integration-cutting, rank 3 now) is asked to go first, since it needs only add, an integration edge and assemble; then topic 1 and topic 2 together; then integration-follows-releases and bump-follows-assembled-tags so each weekly release is carried by itself; then Zed's agent_servers setting for our adapter, pinned by nix. Sending the topics upstream is a later, separate step on the author's word. The fleet outside Zed keeps the lazy bridge front.

*Why.* The author asked why anything waits when the rhizcut exists for it; the earlier decision 2026-12-02-zed-through-our-rhizcut already names this as its first topic. The Zed side exists as a patch; the RFD does not have to be accepted for an extension namespace to work for us. It is the one route where the author sees an agent's edits live and no second rust-analyzer runs.

*Rejected.* Waiting for ACP PR #2154 or for Zed to merge: nothing we do depends on it. Doing the topic on the fork by hand outside rhizoid: the flow belongs to rhizoid (the land skill). Waiting for integration-follows-releases first: it saves hours a week, it does not block a first topic. Moving the fleet into Zed to use it: a different decision, not made here.

</details>

**Every agent that works on code gets the IDE: a lazy bridge front first, then the plugin enabled for every session; windows are shown on the author's request through the Zed CLI, never by default** (`2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front`)

<details><summary>the decision, why, and what was rejected</summary>

PROPOSED, for the author's review. Today the answer to 'will every agent use the IDE' is no: the plugin loads only where a project's settings enable it, in sessions that start in one of three repositories, and our launchers start in /home/mll. The plan: (1) the bridge becomes a front that starts rust-analyzer lazily for the workspace a call names and ends it when idle, so an unused bridge costs almost nothing; (2) the plugin is enabled in the user's settings for every session; the three repositories' own settings stay; (3) a skill in the plugin tells an agent to open a file at its line in the author's existing window (rust-ide-zed -e PATH:LINE) when he asks to see it. Until (1) and (2) are in, the Top says in every code-writing agent's brief: use the LSP or bridge where loaded, say when not, fall back to cargo check. ACP does not change this for the fleet: it reaches only agents run in Zed.

*Why.* Measured: three repositories enable the plugin; the user's settings and cache hold ideal-agent only; most messages are made in /home/mll; a bridge costs about 1.6 GB per session, so enabling now would charge sessions that never touch Rust (the earlier decision's own reason). The cost is the fixed workspace and the eager start; fixing those removes the reason against enabling it everywhere.

*Rejected.* Enable for every session now: 1.6 GB each. Per-repository only (stay as it is): does not reach sessions started in /home/mll, nor a worktree away from the start folder. Launchers starting inside repositories: a session works across several. Windows for every agent: nine would steal the author's focus. Moving the fleet into Zed through ACP: the fleet is Claude desktop sessions; ACP for them is not offered. Waiting for ACP PR #2154: open since 2026-11, and only for Zed-hosted agents.

</details>

**The plugin is enabled for every session in the user's settings, as decision 2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front planned; the repositories' own settings stay** (`2026-12-08-plugin-enabled-for-every-session`)

<details><summary>the decision, why, and what was rejected</summary>

rust-ide-one@rust-ide-one is enabled in ~/.claude/settings.json, so every session is offered the bridge's tools and the LSP tool; the lazy front starts nothing until a call works in a Rust project. The repositories that enable it in their own settings keep doing so.

*Why.* Seen 2026-12-08 in ~/.claude/settings.json (last changed 2026-12-07 15:44 CET; who enabled it is not recorded). It is step 2 of decision 2026-12-03-every-code-agent-gets-the-ide-by-a-lazy-front, whose step 1, the lazy front, is done (item rust-ide-bridge-lazy-per-call); item rust-ide-enable-for-every-session said it supersedes the per-repository decision when taken.

*Rejected.* Keeping the per-repository decision as the record: it no longer says what is, and a session in /home/mll or in a worktree away from its start folder now has the tools.

</details>


### Agents inside Zed: the two topics

Zed can host a coding agent in its own panel, and the author can follow that agent's reading and editing. What it cannot do yet is let that agent ask Zed's own rust-analyzer a question (where is this used? rename this). A patch that does it already exists for Zed (578 lines, written in September by someone else), and the protocol's proposal is open. Our answer to 'why wait?' is: we do not. The rhizcut is for exactly this: our fork of Zed carries the patch as our first topic, rebuilt on each stable release, and a second small topic gives Claude's Zed adapter the two tools that call it. Both are ours to schedule; sending them to Zed later is a separate step on his word. What it gives: an agent started in Zed uses the one rust-analyzer the author already has open, and he sees its edits as they land. What it does not give: our other agents, which run outside Zed; they keep the cheap-until-used helper. First in line is the rhizcut itself, which waits only on the order of the rhizoid lane's queue, not on any technical block.

### The languages, one by one

| Language | Stands | Best free server | In Zed today | Gap |
|---|---|---|---|---|
| Markdown (34 files in this repository alone) | have | marksman (MIT, nixpkgs 2026-02-08): links, headings, completion, diagnostics; markdown-oxide (Apache-2.0) the note-taking variant | Native: tree-sitter, Prettier, preview; language server N/A until one is added | none |
| Nix (flake.nix, shell.nix, nixpkgs.nix) | have | nil (MIT, nixpkgs 2026-07-23): diagnostics, completion, go to definition, rename, format by nixfmt; nixd (LGPL-3.0, 2.9.4): completion of nixpkgs and option attributes by evaluation; statix and deadnix lint | The nix extension (unverified id): highlighting and a language server from PATH; not set up here | nixd (option completion by evaluation) not wired; format by nixfmt is Zed's |
| Rust (9 files here, 282 in lab-tools) | have | rust-analyzer, pinned by flake.lock, one settings file | Native, with the composition's rust-analyzer | none |
| Shell (sh scripts: 30 in lab-tools, 3 here) | have | bash-language-server 5.8.1 (MIT) with shellcheck 0.11.0 (GPL-3.0, run as a program) and shfmt 3.14.1 (BSD-3) | Native bash; server fetched with npm (unverified detail) | shfmt formatting not wired |
| TOML (Cargo.toml, tad.toml, tables.toml, idealkb.toml, osfact parts, device.toml) | have | Tombi 1.11.3 pinned by flake.lock, one wrapper | TOML extension: colours only; Tombi extension adds the server | Schemas stay with their owners: tad's and idealkb's files have none yet and some osfact-family files lack the #:schema line |
| C in the kernel (clangd, from kbuild's own records) | partial | clangd on the compile database rust-ide-compdb makes from the .cmd records of the build in O= | Zed's own C server is replaced by our wrapper: all of it | the build tooling does not yet run rust-ide-compdb after a build; clangd's full-tree memory is not measured (586 MiB peak on 275 compiles) |
| JSON (the base's data/, workflows' schema files, plugin manifests) | partial | vscode-json-languageserver from vscode-langservers-extracted 1.143 (MIT), schemas from SchemaStore or a $schema key | Native; Zed fetches the server itself with npm (unverified detail) | Schemas from SchemaStore need settings the bridge cannot send (issue #41); a $schema key in the file works |
| Makefile (Makefile in every repository) | partial | No full language server exists: checkmake 0.3.2 (MIT) lints; mbake 1.4.6 (MIT) formats and lints | The community Make extension (caius/zed-make): tree-sitter only, no server | No language server exists; mbake formatting not wired |
| YAML (.github/workflows/*.yml) | partial | yaml-language-server 2.0.0 (MIT): schemas from SchemaStore by file name, so workflows get theirs; actionlint 1.7.12 (MIT) checks the logic | Native with redhat yaml-language-server; Prettier formats (zed docs) | Workflow schemas from SchemaStore need settings the bridge cannot send; a modeline pins one; actionlint not wired |
| Spelling in code and prose | later | typos-lsp 0.1.56 (MIT) marks misspelled words in any file | Via an extension (unverified) | A cheap fix for the author's typos worry, after the named languages |
| SQL (37 files here: records/ and queries/, DuckDB's dialect) | not known yet | sqruff 0.40.0 (Rust; licence to check) lints and formats several dialects, DuckDB among them (to confirm); postgres-language-server 0.28.2 is Postgres only; sqls 0.2.48 is quiet | SQL extension: colours only | Whether sqruff understands our queries (they use DuckDB features) is not tried |
| KDL | not wanted | kdlfmt 0.1.7 formats | A KDL extension exists | No file of this kind in rust-ide-one, ideal-agent, ideal-knowledge-base or lab-tools; one .kdl in all of ~/Projects |

## The work, first the ones nothing waits on

1. **`rust-ide-features-list-kept`** - The features table is kept: a builder who lands a feature sets its row (status, day) in the same change; the author's review settles the statuses; FEATURES.md is re-rendered by make render
2. **`rust-ide-nix-make-toml-support`** - Full support for the three file kinds the author named: Nix (nil with nixfmt, statix and deadnix), Makefile (the Make extension, checkmake and mbake for lint and format), TOML (Tombi), each pinned by flake.lock and set in settings/zed.json
   *Proof:* per language a test in Rust that starts the pinned server on a broken fixture and fails unless it answers a diagnostic or a format edit
3. **`rust-ide-run-debug-profile`** - Running and finding out: a test explorer (nextest through Zed tasks and rust-analyzer's runnables), the debugger (Zed's DAP with lldb or CodeLLDB), and a profiler (samply, cargo-flamegraph), each measured and pinned
4. **`rust-ide-schema-idealkb`** - ideal-knowledge-base publishes the JSON Schema of idealkb.toml, and every base's file pins it in #:schema
   *Waits for:* the owner of grenudi/ideal-knowledge-base (a message from the Top; read-only here)
5. **`rust-ide-schema-pins-missing`** - The osfact-family files that have a published schema but no #:schema line get one: device.toml (surya-lab has none; others pin a versioned URL), distribution files, oco.toml; Cargo.toml needs none (SchemaStore)
   *Waits for:* the owners of linux-phone-oco/lab-tools and each device repository (a message from the Top)
6. **`rust-ide-schema-tad`** - tad-engine publishes the JSON Schema of tables.toml and tad.toml, generated from its types the way osfact does, and each file pins it in #:schema
   *Waits for:* the owner of creation-guidelines/tad-engine (a message from the Top; read-only here)
7. **`rust-ide-show-in-the-ide`** - A skill in the plugin: when the author asks to see work, an agent opens the file at its line in his existing Zed window (rust-ide-zed --existing PATH:LINE), never a new window by default
   *Proof:* the author asks an agent to show him a function and it appears in his open window without a second window
   *Witness:* the author must see it
8. **`rust-ide-toml-schemas-in-zed`** - TOML with schemas in Zed: the composition pins Tombi (nixpkgs tombi 1.11.3, MIT) and the TOML extension, so a typo in an osfact part file is marked and keys complete from its #:schema
   *Proof:* a test in Rust that runs the pinned tombi lint on a part file with a misspelled key and fails unless it reports that key; then the author sees the mark in Zed
9. **`rust-ide-json-yaml-markdown-shell-support`** - Full support for the other file kinds the composition uses: JSON (vscode-langservers-extracted), YAML with the GitHub workflow schema (yaml-language-server, actionlint), Markdown (marksman), shell (bash-language-server, shellcheck, shfmt), prose typos (typos-lsp)
   *Proof:* the same per-language test as rust-ide-nix-make-toml-support
   *Waits on:* rust-ide-nix-make-toml-support

## Sources and research

- `rust-ide-agents-use-the-ide` - Today no: the plugin loads only in sessions started in three repositories, launchers start in /home/mll; ACP reaches only agents run in Zed; a lazy bridge then user-level enabling reaches all
- `rust-ide-fonts-compared` - Zed already ships Lilex; the densest free font kept alive is Iosevka (0.5 em cell); JetBrains Mono the safe taller one; all OFL, most in the locked nixpkgs
- `rust-ide-languages-measured` - File kinds here: SQL, Markdown, JSON, Rust, TOML, shell, YAML, Nix, Makefile; each has a free server in the locked nixpkgs except Makefile (lint only) and DuckDB SQL (not known)
- `rust-ide-proper-ide-how-it-stands` - How the proper-IDE research stands: what was measured, what is proposed for the author's review, what was not tried, where the evidence lives
- `rust-ide-scale-measured` - KDE Wayland at scale 1.0 and 92.5 dpi is a correct size on paper; the display cannot say how far the author sits, so the rule needs one declared distance and his try
- `rust-ide-toml-schemas-measured` - Zed's TOML has colours only; Tombi adds schema completion and marks from #:schema; osfact files have schemas (27 of 119 pin one), tad and idealkb files none
- `rust-ide-visual-studio-reference` - 42 rows against Visual Studio: navigation, editing, diagnostics are strong; gaps are test explorer, debugger, profiler, schema-aware config, languages beyond Rust, scale, font, agents
- `rust-ide-zed-lsp-topic-plan` - Zed's ACP LSP side is a 578-line patch to rebase as our first topic; the adapter needs a second; the cutting needs rhizoid rank 3, not 4-7; it gives the author's Zed threads, not the fleet

- [ACP PR #2154: propose LSP proxy methods](https://github.com/agentclientprotocol/agent-client-protocol/pull/2154)
- [41 coding fonts tested (favtutor)](https://favtutor.com/best-coding-fonts)
- [14 best fonts for programming in 2026](https://draculatheme.com/blog/best-fonts-for-programming-2026)
- [kmscon: where a readable console size belongs (DESIGN.md)](https://github.com/linux-phone-oco/docs/blob/main/upstream/kmscon/kmscon-auto-size-from-physical-size/DESIGN.md)
- [Lilex](https://lilex.myrt.co)
- [lab-tools osfact README (schema/)](https://github.com/linux-phone-oco/lab-tools/blob/main/osfact/README.md)
- [Taplo: directives](https://taplo.tamasfe.dev/configuration/directives.html)
- [Tombi: JSON Schema](https://tombi-toml.github.io/tombi/docs/json-schema/)
- [Zed docs: agent panel](https://zed.dev/docs/ai/agent-panel)
- [zeditor --help (the composition's Zed 1.30.2, run locally)](https://zed.dev/docs/cli)
- [Zed default settings.json](https://raw.githubusercontent.com/zed-industries/zed/main/assets/settings/default.json)
- [Zed docs: external agents](https://zed.dev/docs/ai/external-agents)
- [zed-industries/zed-fonts README](https://github.com/zed-industries/zed-fonts)
- [Zed on Linux (docs)](https://zed.dev/docs/linux)
- [Zed docs: Makefile](https://zed.dev/docs/languages/makefile)
- [Zed docs: Markdown](https://zed.dev/docs/languages/markdown)
- [Zed docs: TOML](https://zed.dev/docs/languages/toml)
- [Zed docs: YAML](https://zed.dev/docs/languages/yaml)

