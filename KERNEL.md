# The kernel toolset for agents and the IDE

*For the author's review; nothing here is built. Every line below is made from the rows of this repository's knowledge base by one named query (`tad q kernel-doc`); to change the document, change the rows.*

**In short.** The best kernel setups in the world do not put every tool in the editor. They put each one where its answer helps in time: a map and live errors while you type (clangd), a style check on what you just changed (checkpatch), deeper checks and sweeping rewrites when you ask (sparse, the devicetree checks, Coccinelle), a strict gate before a series leaves, and the mail itself only by your hand (b4). We already have the map. The proposal is one table of 'checks' beside the language servers, so you and the agents get the same findings from the same code. Nothing here is built; the first step is small.

**How the world works.** Kernel developers read code with clangd on a compile database made after a build; older hands use cscope and tags, and the web's Elixir for versions they do not have on disk. A maintainer expects of every patch: checkpatch (a Perl script in the kernel tree), a clean build with extra warnings (W=1), sparse (a stricter type checker), no new devicetree-schema warnings for SoC boards, and the right recipients from get_maintainer. Coccinelle rewrites code by pattern across the whole tree. b4 prepares and sends the series, and runs checkpatch itself. The kernel's own rules for AI agents say: an agent never adds a Signed-off-by, names the analysis tools it used in an Assisted-by line, runs checkpatch, and never sends anything itself.

**Where we are.** We have the map and little else. A builder runs checkpatch by hand in a shell; the lane builds with W=1 and runs the devicetree check when someone remembers; Coccinelle and sparse are not used; nothing refuses a series that fails. Zed gives us two limits to design around: its tasks only print text in a terminal (they cannot put marks in the code), and an inline checker needs an extension of our own, which we cannot yet ship.

*For example.* A proofreader, a typesetter and a post office. While you type, the proofreader underlines slips on the line you just changed (clangd, and checkpatch on your change). When you ask, a specialist reads the page for a deeper kind of mistake (sparse) or rewrites every occurrence of a phrase in the book (Coccinelle). Before the manuscript leaves, the typesetter checks all of it against the publisher's rules and refuses to print if it fails (the lane's gate). The post office is yours: nothing is mailed until you say so (b4).

## Where each tool goes

Three places and one outside. While editing: the IDE and the agents' front show clangd's findings and checkpatch's on your change, marks for you once our small Zed server exists, the same lines in the agents' reply. On request: a named check (sparse on this file, the devicetree check for this board, a Coccinelle patch over this folder), as a Zed task for you and a tool for agents. Before a series leaves: the lane's gate, which runs the same checks strictly and refuses; it is not in the editor on purpose, because a refusal in an editor is skipped. Outside: sending mail, only on your word; b4 may fetch others' series and run the same checkpatch.

| Tool | Stands | Who closes the gap | Item |
|---|---|---|---|
| Devicetree against its bindings (dtbs_check, dt_binding_check) | partial | lab-tools (the gate), the composition (the named check, dts-lsp) | `kernel-gate-in-lab-tools` |
| The gate before a series leaves (checkpatch strict, W=1, dtbs_check, trailers) | gap | lab-tools and the walleye lane | `kernel-gate-in-lab-tools` |
| Preparing and sending patch series (b4, get_maintainer) | partial | the walleye lane, ideal-agent (the skill) | `kernel-send-skill` |
| One installable kernel pack (VS Code's profile or extension pack, Emacs' layer) | gap | the composition | `kernel-checks-in-the-table` |
| Semantic patches over the whole tree (Coccinelle) | gap | the composition (task, tool), the lane (the patches) | `kernel-cocci-named-check` |
| Sparse: the kernel's own type checker for C (endianness, locks, address spaces) | not-known | the composition | `kernel-sparse-measured` |
| Kernel style findings on what you changed (checkpatch) | gap | the composition (table, library, front), then Zed's adapter | `kernel-checks-in-the-table` |
| cscope, ctags and Elixir for files clangd cannot see | later | research (the count), then the composition | `kernel-unbuilt-files-count` |
| C in the kernel (clangd, from kbuild's own records) | partial | lab-tools (compdb after a build), the composition (memory) | `rust-ide-compdb-in-kernel-builds` |

## One pack, one keyhole, and its name

**The pack.** The author asked for one thing, 'a developer console for work', so that the kernel tools are backed by the IDE and not scattered in instructions. The answer: a pack inside the one composition, not a second plugin. A pack is a folder that declares, once, everything one domain adds: its file kinds and language servers, its checks, the tools to install, the Zed tasks, the b4 settings and the text of its skill. The composition switches it on as one thing. Agents still have one front and one broker, and the author still has one Zed, so there is one keyhole for both. The 'console' is the pack's one list of what can be asked of a kernel tree, shown three ways from the same rows: on the command line, in the agents' tool menu and in Zed's task list. What is true of any kernel tree lives in the pack; what is true of the Pixel 2 (which topics are gated, its recipients) stays in the walleye lane, which calls the pack.

**Its name.** Others call such a bundle a profile or extension pack (VS Code), a layer or module (Emacs). Here 'layer', 'profile', 'module', 'plugin', 'extension' and 'console' already mean something else, so the proposal is 'pack', and for the kernel one the plain 'kernel': the kernel pack. Alternatives: kernel-one, linux-kernel-ide-one (the author's first try), kdev. The composition itself, now called rust-ide-one, serves far more than Rust; renaming it is a separate, later, mechanical change. Recommended then: dev-one. 'ide-one' is one letter from the author's own idea-one and is rejected. The author decides both names.

**Skills shrink to pointers.** A skill keeps the way and where to ask, never a flag or a version. The plugin's rust-ide skill becomes a few lines: use the front's tools for every kind of file the table lists, never grep and sed, ask the list what a tree offers; its list of kinds is produced from the table. The skill for sending a kernel patch becomes the order of steps (reproduce, fix, build, run the gate, take the trailer lines from the gate's record, hand to the author, never send). The lanes drop copied command lines for one pointer. Their tests ask the list instead of reading files.

**Trailers.** The author said yes to the kernel's own rule: patches that go to the kernel carry an Assisted-by line naming the tools that were run, no Signed-off-by from an agent (his is added when he sends), and not our Co-Authored-By. The line is printed from the gate's record of what ran, so it cannot name a tool that did not.

**Sashiko.** Sashiko, Google's patch reviewer, is free software, but each review sends the patch and the files around it to a paid model provider, by default Google's Gemini; it can use Claude, a compatible endpoint, or an agent CLI instead. The author said to try it if free. One trial is filed: one already-public series, a provider he picks, cost and findings recorded; private code is never sent without his word on the provider.

## What each tool gives, and who gets it

**Devicetree against its bindings (dtbs_check, dt_binding_check).** The tool: dt-schema's two make targets; kylebonnici's dts-lsp checks bindings inline. In Zed: dts-lsp when packaged (inline); a task for the dtb of the open file. For agents: lpoco-bringup dt-check in a container today; the front's check tool next. Gap: runs only by hand in the lane; not a gate; not a named check; dts-lsp not packaged.

**The gate before a series leaves (checkpatch strict, W=1, dtbs_check, trailers).** The tool: the same checks at range scope, run by one binary; the run's record lists the tools that ran. In Zed: not in the IDE on purpose: a refusal in an editor is skipped. For agents: the lane's land-check refuses; agents read its record. Gap: checks ran by hand in builders' sessions; trailers (Co-Authored-By versus the kernel's Assisted-by) undecided.

**Preparing and sending patch series (b4, get_maintainer).** The tool: b4 prep, am, shazam; send by mail only. In Zed: not in the IDE. For agents: b4 am and mbox for fetching series; prep --check set to the lane's checkpatch; never send. Gap: send only on the author's word (the guard refuses it already); b4's check command not yet set to ours.

**One installable kernel pack (VS Code's profile or extension pack, Emacs' layer).** The tool: packs/kernel/ declares the kinds, servers, checks, tasks, pins and b4 lines once; rust-ide-check list is the one list. In Zed: its grammar extensions, tasks and (later) server registration, from the pack. For agents: the same front's tools and check tool; the skill is pointers into the list. Gap: nothing built: the table does not read packs yet.

**Semantic patches over the whole tree (Coccinelle).** The tool: spatch 1.3.1 with SmPL files; patch mode answers a diff; the tree has 76 ready-made ones and a .cocciconfig. In Zed: a task on a file or directory; the result is a diff in the git panel. For agents: the front's check tool with a .cocci file, answering the diff. Gap: not in the lab's pins; no home for our own semantic patches.

**Sparse: the kernel's own type checker for C (endianness, locks, address spaces).** The tool: sparse (nixpkgs 0.6.4), run on the compile's own flags plus the arch's CHECKFLAGS; make C=1 does it in the build. In Zed: a task on the current file, once measured. For agents: the front's check tool, once measured. Gap: not measured on this tree's LLVM=1 flags; whether C=2 checks without recompiling.

**Kernel style findings on what you changed (checkpatch).** The tool: checkpatch.pl from the kernel tree, run on the working tree's diff: only the changed lines, one 'file:line: level: text' per finding (measured). In Zed: nothing yet: a task shows the text in the terminal; marks inline need our small language server (rung 2). For agents: nothing yet: the front's diagnostics will return it beside clangd's. Gap: the table has no checks section; no runner; no adapter.

**cscope, ctags and Elixir for files clangd cannot see.** The tool: universal-ctags, gtags, Bootlin's Elixir (public). In Zed: not wanted beside clangd; Zed's outline reads any file. For agents: git show TAG:PATH and git grep for unbuilt files; the public Elixir for a tag we do not hold. Gap: unknown how many touched files lack a compile entry.

**C in the kernel (clangd, from kbuild's own records).** The tool: clangd on the compile database rust-ide-compdb makes from the .cmd records of the build in O=. In Zed: Zed's own C server is replaced by our wrapper: all of it. For agents: the front's definition, references, rename, diagnostics, by name too. Gap: the build tooling does not yet run rust-ide-compdb after a build; clangd's full-tree memory is not measured (586 MiB peak on 275 compiles).

## Python

Some kernel tools are Python: the compile-database script, kernel-doc, the devicetree schema checker, Coccinelle's report scripts, and b4. We write none and call none around the build. The one script we needed (the compile database) is already replaced by our own Rust reader. The kernel's own build and our pinned packages still run Python inside themselves for the W=1 build, the devicetree check and Coccinelle's rules; we enter them only through their own commands, and the decision lists this as a limit.

## The decisions

**The kernel toolset is a pack of the one composition (packs/kernel/): kinds, servers, checks, tasks, b4 lines declared once, one keyhole; skills shrink to pointers; the console is the one list** (`2026-12-03-kernel-is-a-pack-of-the-one-composition`)

<details><summary>the decision, why, and what was rejected</summary>

The kernel toolset is a PACK of the one composition, not a second plugin and not a page of instructions. A pack is a folder `packs/NAME/` of rust-ide-one that declares, once, everything one domain adds to the IDE, and that the composition switches on as one thing (the flake's `packs` list; the lab's composition has `kernel`). What the kernel pack holds, each fact in one place: (1) its KINDS and SERVERS (c with clangd, dts with dts-lsp, kconfig with kconfig-lsp: moved out of settings/languages.json) and its CHECKS (checkpatch on the diff, checkpatch on a range, sparse, dtbs_check, dt_binding_check, Coccinelle's spatch, the W=1 gate step) - the table is read from settings/languages.json plus every enabled pack, and a test holds that no two declare the same kind; (2) the PACKAGES the flake pins for it (clang-tools, dts-lsp, kconfig-lsp, coccinelle, sparse, dtc, dt-schema, b4) and the binaries it ships (rust-ide-compdb, rust-ide-check); (3) the ZED parts: the grammar extensions, the git-excluded .zed/tasks.json the launcher writes into an opened tree that has Kbuild and Kconfig at its root, and, later, its server registration inside the composition's one extension; (4) b4's settings, as lines `rust-ide-check b4-config` prints for a worktree's git config (the lane adds only its own recipients); (5) the text of the skill, which is produced from the declarations, not written beside them.

ONE KEYHOLE: the agents' front, the Claude plugin and the broker stay one each. Agents reach the pack through the front's definition, references, rename, diagnostics and `check` tools; the author reaches it through Zed (language servers, tasks, later marks) and through the same command, `rust-ide-check`. The 'developer console for work' is not a new program: it is the pack's one declared list of what can be asked of a kernel tree - `rust-ide-check list` - shown three ways from the same rows: on the command line, as the front's `check` tool's menu, and as Zed's task list. Asking it says for each check its scope, what it needs (a built tree, a dtb, a .cocci file), whether it is installed and measured, and who runs it in the gate.

WHERE THE LINE IS: the pack holds what is true of any Linux tree (so it could serve the author's other kernel work). What is true of the walleye lane stays in the lane: which topics go through the gate, the Pixel 2's board files, its recipients. The lane's land-check calls the pack's `rust-ide-check gate`; it does not redeclare a check. lab-tools runs the pack's binaries in its sandbox, as it already runs rust-ide-compdb.

THE LADDER: kinds, checks, tasks and b4 lines are rung 1 (declared files); the server registration is rung 2 (one extension for the whole composition, in which each pack adds its servers; the extension-shipping spike is unchanged); no rung 3. A pack adds no topic to grenudi/zed.

SKILLS BECOME POINTERS: a skill holds the way and where to ask, never a flag or a version (practice 46); the specifics are asked of `rust-ide-check list --format json`, the model. The plugin's rust-ide skill shrinks to: use the front's tools for every file kind the table lists, never grep and sed, ask `check list` for what a tree offers; its list of kinds is rendered from the table and held equal by a proof, as .lsp.json is. The ideal-agent skill for sending a kernel patch shrinks to the order of the steps (reproduce, fix, build, gate, trailers from the run record, hand to the author; never send) and points at `rust-ide-check gate` and `trailers`. The lanes' instructions drop their copied command lines for one pointer line each; their tests ask the list, not the files. This amends 2026-12-03-kernel-tools-by-when-they-help only in where the checks are declared (packs/kernel/ beside settings/languages.json) and in adding the verbs `list`, `trailers` and `b4-config`.

*Why.* The author (2026-12-03): converge the kernel toolset on one custom unit, 'one like developer console for work', so that it is not scattered in instructions but backed by an integrated environment, for agents and humans through the same keyhole. The commons already has the shape: one table owns kinds and servers and the plugin's .lsp.json and Zed's settings are rendered from it; one plugin is the agents' keyhole; one broker holds the memory budget (the 2026-12-03 out-of-memory incident came from many servers). A pack is the same bundle VS Code calls a profile or extension pack and Emacs a layer or module: declared once, named parts, switched on as one thing. A separate plugin would give agents two fronts and two brokers for one tree, a second table (or a contract between two) for the same kinds, and a second thing to pin and release; the pack gives the author's 'one unit' by declaration, not by another program.

*Rejected.* A separate Claude plugin (`linux-kernel-ide-one`) with its own front: two keyholes and two budgets for one tree, a duplicated language table or a contract between repositories, and agents would load two plugins for C. A separate Zed extension per pack: extensions are installed by id and we cannot yet ship even one (question kernel-extension-shipping). Leaving it in instructions and skills: the specifics (flags, versions, order) drift from the tools, which the author named as the thing to stop. A new program as the 'console' (a TUI or app): the list rendered three ways from the same rows is the console; a program would be a fourth place to keep it. Putting the lane's policy into the pack: the pack would then serve one phone; the lane's land-check names which topics are gated.

</details>

**No Python of ours around the kernel's tools: gen_compile_commands.py is replaced by Rust, the kernel's own W=1, dtbs_check and spatch Python stay inside their pinned packages and are named as a limit** (`2026-12-03-kernel-python-tools-are-not-ours`)

<details><summary>the decision, why, and what was rejected</summary>

We write no Python for the kernel's tools, and nothing of ours calls a kernel script that is Python. Three classes. (1) Python of ours: none (practice 21). (2) The kernel's Python scripts that someone would call around the build: gen_compile_commands.py is replaced by rust-ide-compdb (done); checkkconfigsymbols.py and spdxcheck.py are not used (checkpatch checks the SPDX line; kconfig-lsp checks symbol references); a need for another is met by a Rust reader of the same records, as the compdb was. (3) Python inside a pinned package or the kernel's own build, which runs because we ran the package's own command: kbuild's W=1 build runs kernel-doc (Python) itself, `dtbs_check` runs dt-schema (Python, pinned: nixpkgs 2026.04, or the lane's container by digest), and spatch (OCaml, built with pyml) runs the `script:python` of the in-tree semantic patches (73 of 76) in report mode. These stay, are named as a limit (Python inside the kernel's own build and the pinned packages), and are entered only through the package's command (`make W=1`, `make dtbs_check`, `spatch`), never imported, wrapped or parsed by us. Our own semantic patches are written in patch mode, pure SmPL, with no `script:python` and no report text of Python's. b4 is Python and is the distro package the ideal-agent guard lets through; it is run, never written to or imported. checkpatch.pl and get_maintainer.pl are Perl: not Python, not a package of ours - read from the kernel tree being worked on, so that they carry that tree's own rules.

*Why.* The author's rule (practice 21) is that our work does not depend on Python; the kernel's tools are partly Python (read from v7.3, research kernel-tools-how-they-are-used), and the kernel's own W=1 build and dtbs_check cannot be had without it. The line that holds is between code we author or call around the build, and a package's own command that the kernel's build runs for itself: the first we replace (as gen_compile_commands.py was), the second we pin and name as a limit with its owner (the kernel, upstream).

*Rejected.* Forbidding every tool with Python inside: no W=1 build, no dtbs_check, the maintainers' own checks lost - the gate would be weaker than what maintainers run. Porting kernel-doc, dt-schema or the .cocci library to Rust: a fork of upstream's rules that would drift; the rules are theirs. Vendoring Python helpers of our own around them: the very thing practice 21 says no to.

</details>

**Kernel tools sit by when their answer helps: clangd and checkpatch-on-the-diff inline; sparse, dtbs_check, Coccinelle on request; the lane's gate before landing; b4 sends only on the author's word** (`2026-12-03-kernel-tools-by-when-they-help`)

<details><summary>the decision, why, and what was rejected</summary>

A tool goes where its answer is useful in time, not where it is convenient to run. Three places and a fourth outside, one table.

THE UNIT is a check: a program the composition pins, with a scope (a file, the working tree's diff, a commit range, the tree), the output shape it prints (compiler-style lines `file:line[:col]: level: text`, the shape of checkpatch --terse --showfile, sparse, smatch, gcc and clang) and the kinds it applies to. Checks are declared in settings/languages.json beside the servers, where `lints` already is: a kind may have a server and checks (today's test 'a server or a lint, not both' changes), and a library in rust-ide-one runs a check and reads its lines. The front (agents) and the Zed adapter (the author) both call that one library, so both get the same findings; the lane's gate calls the same binary (`rust-ide-check`), as lab-tools already runs `rust-ide-compdb`. The lane declares which checks gate which topic; it does not redeclare how a check is run.

1 INLINE, while editing (seconds, per file): clangd (have: references, rename, compile warnings with the build's own flags, from the database rust-ide-compdb makes from kbuild's records); checkpatch run on the working tree's diff of the file (`git diff HEAD -- FILE | checkpatch.pl --terse --showfile --show-types -`: measured to report only the lines this change added, numbered in the new file: what the maintainers will see of this change); the devicetree and Kconfig servers (have; the binding checks of kylebonnici's dts-lsp are the devicetree's inline check once packaged). Agents get these through the front's `diagnostics`, which for a kind returns its server's findings and its inline checks' together, each line named by its tool. The author gets them in Zed from a small language server of ours (rung 2: the same library behind LSP): a later step, after its two unknowns are settled - how the composition ships an extension of its own, and that the adapter earns its keep beside tasks.

2 ON REQUEST, one named check (seconds to minutes; a file, a directory or a dtb): sparse on a file (the compile's own flags from the compdb entry plus the arch's CHECKFLAGS), `dtbs_check` for the dtb of the dts being edited, Coccinelle's spatch with a chosen semantic patch on a file or directory in patch mode (its answer is a diff, which the author sees in Zed's git panel and an agent in the tool's reply), checkpatch on a range. Agents: the front's `check NAME [PATH]` tool. The author: Zed tasks (rung 1; Zed has no problem matcher, so a task's output is read in the terminal pane, not as marks), declared in the opened kernel worktree's .zed/tasks.json (git-excluded) by the launcher - the global tasks.json is his, and an extension may ship tasks only for a language it defines, which for C is not ours.

3 THE GATE, before landing or sending a series (it refuses): in the lane, never in the IDE: checkpatch --strict on the commit range, the W=1 build of the touched directories, `dtbs_check W=1` for touched dtbs (the SoC tree's rule: no new warnings) and `dt_binding_check` for touched bindings, and the trailer rules of the kernel's coding-assistants document (the agent adds no Signed-off-by; `Assisted-by:` names the tools the run record says ran). Owner: lab-tools' `lpoco bringup` (the sandbox, the pins, the containers) running rust-ide-check; the walleye lane's land-check names which topics it applies to (the ones with an upstream item). get_maintainer.pl names the recipients and prints them: a gate output, not an IDE feature.

4 OUTSIDE, on the author's word only: `b4 send` and every mail-sending variant (the ideal-agent guard already refuses them; the author reads the dry-run's recipient lines first). b4 is otherwise welcome and read-only for agents: `b4 am`, `mbox` and `shazam` fetch others' series from lore for FROMLIST topics; `b4 prep --check` is set (`b4.prep-perpatch-check-cmd`) to the lane's own checkpatch command so that b4's check and ours cannot differ.

PER TOOL: clangd keep; checkpatch inline on the diff, and strict in the gate; get_maintainer in the gate; sparse a named check and a gate step for touched directories once measured on LLVM=1 builds; smatch later (heavy, a cross-function database; not now); W=1 in the gate (clangd shows its warnings inline only when the build was W=1); dtbs_check and dt_binding_check a named check and in the gate; kernel-doc only through the W=1 build; Coccinelle a named check, our own semantic patches kept in the lane's repository in patch mode; cscope, ctags, gtags and Elixir not in the IDE (see rejected; a ctags fallback is a measured question); b4 outside as above; Sashiko (Google's LLM patch reviewer, which runs locally) a possible extra gate step - the author's call and a cost, recorded as a question.

*Why.* The author asked (2026-12-03) for the best setups in the world for a vast Linux codebase and for how they integrate properly into the IDE, so that agents and he stop using grep and sed. The world's answer is not one place: clangd inline for navigation, a patch checker at the patch (checkpatch, per patch, which b4 itself runs), maintainers' rules at the series (W=1, sparse, dtbs_check), mail by hand. Placing each tool by when its answer helps matches that, and it keeps the IDE's inline marks to what is fast and truthful (a diagnostic that takes minutes or judges legacy lines teaches people to ignore the marks). One declared table is the shape the languages already have (one table, one owner), so the author and the agents get the same thing and the lane does not carry a second list. checkpatch on the diff is the one inline signal that exists nowhere else as a language server and costs a Perl script that is already in the tree. The kernel's own rules for agents (coding-assistants.rst) make the gate's trailer and 'never send' checks a requirement, not a taste.

*Rejected.* Everything inline in Zed through efm-langserver (Go, nixpkgs 0.0.56): it needs the same rung-2 extension to be registered, keeps a second configuration (errorformat strings per language) beside the table, runs per file only (the gate and tree-scope checks do not fit), and gives agents nothing, who do not speak LSP through Zed; the check library is a few hundred lines of Rust and serves both. Kept as the fallback if our adapter proves heavy. A generic Zed task for everything and no server: tasks have no problem matcher, so findings are text in a terminal, not marks. checkpatch -f on the whole file as the inline check: it judges legacy lines the change never touched, so every old file is red. Running sparse, smatch or Coccinelle on save: minutes on a tree, wrong place in time. Self-hosting Elixir (Python, an index per tag, a server): `git show TAG:PATH`, git grep and clangd already answer for every tag in the clone; the public Elixir is for a look at a tag we do not hold. cscope/gtags beside clangd: a second, approximate index of the same built files; only the files outside the built config are a gap, and that is measured before adding ctags (question kernel-unbuilt-files). bear around the kernel build: rejected already (decision 2026-12-03-c-devicetree-kconfig-served). smatch now: its cross-function database is a build of its own; sparse first. Putting the gate into the IDE: a refusing step in an editor is skipped; the lane's land-check is where a refusal holds.

</details>

**Upstream-bound kernel commits carry Assisted-by naming the tools the gate's run record shows, no agent Signed-off-by, no Co-Authored-By; the author said yes** (`2026-12-03-kernel-trailers-assisted-by`)

<details><summary>the decision, why, and what was rejected</summary>

On kernel commits that go upstream (the topics that have an upstream item; `tad q upstreaming` names them) we follow the kernel's own coding-assistants rule: an agent adds no Signed-off-by (the author's is added when he sends); the commit carries `Assisted-by: Claude [tool ...]` naming the analysis tools that were run on it (coccinelle, sparse, smatch, clang-tidy - not git, gcc, make or an editor), and not our Co-Authored-By trailer. The tool list is taken from the run record of the pack's gate, not written from memory: `rust-ide-check trailers RANGE` prints the Assisted-by line the record supports and the gate refuses a commit that carries an agent Signed-off-by, lacks the line, or names a tool the record does not show. Commits that stay in our own repositories keep their usual attribution; the rule is for what is sent to the kernel.

*Why.* The author, 2026-12-03: 'yes, obviously'. Documentation/process/coding-assistants.rst at v7.3 asks exactly this, and checkpatch flagged our Co-Authored-By trailer in the lane's own run (log 2026-11-27-walleye-builder-s2-type-topic). A line taken from the run record cannot claim a tool that did not run.

*Rejected.* Keeping Co-Authored-By on upstream-bound commits: not the kernel's form and flagged by its checker. Listing every tool an agent might have used: the kernel asks for the analysis tools that were used. Writing the line by hand in the commit message: the one thing that drifts from what ran.

</details>

## Open questions

### For the author to decide

- **rust-ide-one now serves Rust, Nix, TOML, C, devicetree and Kconfig: should the composition be renamed, and to what - later, once packs exist?** Not now: the binaries (rust-ide-zed, rust-ide-compdb, rust-ide-check ...), the plugin id (rust-ide-one:rust, the tool names agents see), the repository, the flake and every record carry the name, and a rename is one mechanical change worth doing once, after the pack layout exists. When it is done, recommended 'dev-one' (the one composed developer environment; short; no domain in it). Alternatives: 'bench-one' (a workbench), 'kernel-ide-one' (rejected: a domain in the name of a whole that serves Rust, Nix, TOML and C), 'ide-one' (rejected: one letter from 'idea-one', his new direction, and easy to mistype), 'code-one' (Microsoft's word). He decides when; until then 'rust-ide-one' stays, and the pack lives in it. (`composition-name-later`)
- **What is the kernel pack called? Recommended: 'kernel' (the kernel pack). Alternatives kernel-one, linux-kernel-ide-one, kdev** The author's call, with the words weighed (research kernel-pack-prior-art). THE KIND OF THING: 'pack' - VS Code's extension pack and profile, Emacs' layer and module: a declared, switchable bundle of one domain's tools; free in this base. Rejected: layer (Zed's settings layers, lab-tools' layer), profile (Zed's and VS Code's saved settings), module (kernel and Rust), plugin and extension (the Claude plugin and Zed's extension, which a pack is not), console (the lab's serial console), bundle, kit, perspective (vague or jargon). THE KERNEL ONE: recommended 'kernel' - the kernel pack, `packs/kernel/`, `rust-ide-check list --pack kernel`: the plain word, one meaning, names what it serves. Alternatives: 'kernel-one' (follows the '-one' family but says 'a whole composition', which it is not); 'linux-kernel-ide-one' (the author's first try: three words that repeat the composition's own, and 'linux-kernel' names a project); 'kdev' (a made-up word). Say which, or another. (`kernel-pack-name`)

### For the build to measure first

- **How does the composition ship a Zed extension of its own with no store entry (extensions are installed by id)? Is a dev extension placed in Zed's data folder read at start?** the spike that opens item kernel-zed-adapter: place a one-line extension, start Zed, see the server named (`kernel-extension-shipping`)

### For research to read

- **Does sparse 0.6.4 run on this tree's LLVM=1 flags without drowning in unknown-option noise, and does make C=2 FILE.o check without recompiling?** item kernel-sparse-measured: one file of drivers/clk/qcom on the built tree (`kernel-sparse-llvm`)
- **How many of the files the walleye topics change have no compile entry, so clangd guesses their flags? Is a ctags fallback worth it?** item kernel-unbuilt-files-count: git diff --name-only over each topic against the database's files (`kernel-unbuilt-files`)

## The work, in order

First the table of checks and checkpatch on your change in the agents' front (small, and measured to work). Then the one check tool (sparse once measured on our builds, the devicetree check, Coccinelle). Then Zed tasks for you. The lane's gate (lab-tools and the walleye lane) follows the table. The inline marks in Zed come last, because one unknown must be settled first: how we ship an extension of our own. The skill for sending a kernel patch and the plugin's text go alongside.

1. **kernel-checks-in-the-table** - The kernel pack's first step: packs/kernel/ declares the c, dts and kconfig kinds with their servers (moved from settings/languages.json) and the checks (a program, scopes file/diff/range/tree, output shape, kinds); the table reads settings/languages.json plus every enabled pack (flake option packs); a library runs a check and reads compiler-style lines; rust-ide-check list|run; a kind may have a server and checks
   *Proof:* kernel-checks-table-declares: a Rust test over a scratch git repository: the table's checkpatch check on a diff of a file with one old and one new style problem returns exactly the new one, line numbered in the new file (the case measured 2026-12-03); and the table test no longer says 'a server or a lint, not both'
2. **kernel-pack-name-applied** - Apply the name the author chooses for the kernel pack (default: kernel): folder, flake option, list --pack, the text of KERNEL.md; the composition's own rename is a separate question (composition-name-later)
   *Proof:* a test that the pack's folder name is the id its table rows and flake option use
   *Routed:* the author's word on the name (question kernel-pack-name)
3. **kernel-plugin-skill** - The plugin's rust-ide skill shrinks to pointers: use the front's tools for every kind the table lists, never grep and sed, ask rust-ide-check list for what a tree offers; its kinds list is rendered from the table and held equal by a proof
   *Proof:* plugin-skill-names-kernel-kinds: the skill text names every kind of the table that has a server (a test reads the table)
4. **kernel-sashiko-trial** - One Sashiko trial: sashiko review on one already-public series (a FROMLIST topic on lore), provider chosen by the author (Claude Code CLI keeps the code with Anthropic; Gemini sends it to Google), recording tokens or cost and what it finds that checkpatch, W=1 and dtbs_check did not
   *Proof:* a research row with the run's cost, the provider named, the findings and which of them the other checks had missed; then the author decides whether it joins the gate as an optional step
5. **kernel-unbuilt-files-count** - Count: of the files the walleye topics change, how many have no entry in the compile database (clangd guesses their flags)? Decides whether a ctags fallback is worth adding
   *Proof:* a research row with the count and the day; the question kernel-unbuilt-files is answered from it
6. **kernel-b4-config-verb** - rust-ide-check b4-config prints the b4 lines of the pack (prep-perpatch-check-cmd set to the pack's own checkpatch command) for a worktree's git config; the lane adds only its recipients
   *Proof:* a test that the printed check command equals the gate's checkpatch command
   *Waits on:* kernel-checks-in-the-table
7. **kernel-check-tool** - The front's check NAME [PATH] tool and rust-ide-check run NAME --scope S --root TREE: named checks answer their lines (or a diff, for Coccinelle) and a run record naming the tools that ran; rust-ide-check list is the one list (command line, the front's menu, Zed's task list) saying for each check its scope, needs, installed and measured
   *Proof:* kernel-check-run-record: a test that a run of two checks prints the lines and a final record listing both tools, and that a check not installed says so
   *Waits on:* kernel-checks-in-the-table
8. **kernel-checkpatch-on-the-diff** - checkpatch.pl, from the kernel tree being worked on, is the first check: the front's diagnostics for a C or devicetree file returns clangd's findings and checkpatch's on the working tree's diff, each line named by its tool
   *Proof:* kernel-front-answers-checkpatch: the front test on a fixture worktree: diagnostics for a file with a new style break lists it beside a compile error, and lists nothing for an untouched file
   *Waits on:* kernel-checks-in-the-table
9. **kernel-gate-in-lab-tools** - lab-tools (lpoco bringup): a kernel check verb runs the gate at range scope in the sandbox: rust-ide-check checkpatch --strict on the range, the W=1 LLVM=1 build of the touched directories, dtbs_check W=1 for touched dtbs and dt_binding_check for touched bindings (the existing dt-check), and prints the run record; also runs rust-ide-compdb after a build (rust-ide-compdb-in-kernel-builds); coccinelle and sparse pinned beside the build's tools
   *Proof:* a lab-tools test that the verb exits non-zero on a fixture series with a new warning and zero on a clean one, and prints which tools ran
   *Waits on:* kernel-checks-in-the-table
   *Routed:* routed by the Top to the lab-tools coordinator (linux-phone-oco/lab-tools): item for its builder
10. **kernel-sparse-measured** - Measure sparse on the walleye tree: runs on the LLVM=1 flags plus the arch's CHECKFLAGS without unknown-option noise? does make C=2 FILE.o check without recompiling? time per file
   *Proof:* a research row with the measure and the day; then sparse is declared as a check or dropped, with the reason
   *Waits on:* rust-ide-compdb-in-kernel-builds
11. **kernel-b4-config-in-lane** - The lane's b4 config sets b4.prep-perpatch-check-cmd to the lane's own checkpatch command (rust-ide-check), so b4 prep --check and the gate cannot differ; b4 am for FROMLIST topics; sending stays the author's word
   *Proof:* a test that the config's check command is the gate's command
   *Waits on:* kernel-b4-config-verb
   *Routed:* routed by the Top to the walleye coordinator: item for its builder
12. **kernel-cocci-named-check** - Coccinelle 1.3.1 pinned (nixpkgs, with Python scripting inside the package); spatch --sp-file F.cocci PATH in patch mode as a named check answering the diff, with the tree's .cocciconfig; Zed shows the diff in the git panel
   *Proof:* kernel-cocci-patch-mode: a test that a one-rule SmPL file with no script:python renames a call in a fixture file and the check's answer is the diff
   *Waits on:* kernel-check-tool
13. **kernel-gate-in-walleye-land-check** - The walleye lane's land-check runs the gate for each topic with an upstream item (tad q upstreaming) and refuses on a finding; the trailer rule waits for the author's answer (question kernel-trailers)
   *Proof:* a land-check test that a topic with a new checkpatch finding is refused and the same topic fixed passes
   *Waits on:* kernel-gate-in-lab-tools
   *Routed:* routed by the Top to the walleye coordinator (linux-phone-oco/google-walleye-lab): item for its builder
14. **kernel-trailers-verb** - rust-ide-check trailers RANGE: validates each commit (no agent Signed-off-by, no Co-Authored-By on upstream-bound topics, Assisted-by present) and prints the Assisted-by line the run record supports; the gate calls it (decision 2026-12-03-kernel-trailers-assisted-by)
   *Proof:* kernel-trailers-from-the-record: a test that a commit naming a tool the record does not show is refused, and a clean one prints the line
   *Waits on:* kernel-check-tool
15. **kernel-zed-adapter** - Rung 2: a small language server of ours (rust-ide-checks, the same library behind LSP) and the extension that registers it for C and devicetree; first a spike: can the composition ship an extension of its own with no store, and does the mark appear in Zed
   *Proof:* a Zed window test: a kernel file with a new style break shows the mark checkpatch's line names; the spike's finding is a research row
   *Waits on:* kernel-checkpatch-on-the-diff
16. **kernel-zed-tasks** - The launcher writes a git-excluded .zed/tasks.json into an opened kernel worktree (checkpatch on the diff, sparse on the file, cocci on the file, dtbs_check for the dtb), each calling rust-ide-check
   *Proof:* kernel-zed-tasks-written: a launcher test: a tree with Kbuild gets the file and its exclude line; a tree without gets neither; the author's tasks.json is never touched
   *Waits on:* kernel-check-tool
17. **kernel-cocci-library-in-lane** - A home for our own semantic patches (patch mode, pure SmPL, no script:python) in the lane's repository, each with the fixture it was written against
   *Proof:* a test that each .cocci file has a fixture, and applies cleanly to it
   *Waits on:* kernel-cocci-named-check
   *Routed:* routed by the Top to the walleye coordinator: item for its builder
18. **kernel-send-skill** - ideal-agent: one short skill for sending a kernel patch, as pointers: the order (reproduce, fix, build, rust-ide-check gate, trailers from its record, hand to the author, never send, dry-run read by him), no flag or version in it; bring-up-a-part's upstream step points to it
   *Proof:* a skill-lint test that the skill names no tool version or flag (those are asked of rust-ide-check list), and that bring-up-a-part links it
   *Waits on:* kernel-trailers-verb
   *Routed:* routed by the Top to the ideal-agent coordinator (grenudi/ideal-agent): item for its builder; a skill, short, ways not specifics (practice 46)

## For the review

What the author decides: whether upstream-bound kernel commits swap our Co-Authored-By trailer for the kernel's Assisted-by (question kernel-trailers), and whether Google's Sashiko reviewer is worth one trial (question kernel-sashiko). What waits on messages from the Top to the owners: the items for lab-tools, the walleye lane and ideal-agent, marked as routed.

## The author's words

- 2026-12-03T20:07:00+01:00: would it be fitting to first do a propper full research on how best setups in the world work with vast linux codebase, or is it transparent by itself ?
- 2026-12-03T20:07:30+01:00: would it be fitting to see how it then can be properly integrated into ide ?
- 2026-12-03T20:40:00+01:00: yes, obviously
- 2026-12-03T20:41:00+01:00: yes if its free, worth a trial

*Research behind it: `kernel-checks-measured`, `kernel-pack-prior-art`, `kernel-tools-how-they-are-used`, `sashiko-free-and-where-it-sends` (`tad q row --id ID`); its material in `research/ide-kernel-tools/2026-12-03/`.*

