<!-- Generated from data/ by tad. Do not edit by hand. -->

# Plain

### Row 1

About
: design

Aspect
: world

Says
: Every programmer's editor today does two jobs: it shows text, and it asks a language server - a separate program that has read the whole project and knows which name is which - where a function is used, what type a value has, how to rename a thing safely. The language-server protocol made that a shared part: one server per language, any editor as its client. Coding agents arrived after that settlement and mostly did not join it. An agent sees a project as files and searches them as text, the way a person with only a text viewer would: it greps for a name and edits each hit. That is usually right, and wrong exactly where it matters - where two things share a name, where a word appears in a comment or a string, where a rename must reach every use and no other. The program that knows the difference is already running in the editor beside it.


### Row 2

About
: design

Aspect
: problem

Says
: Here, the author writes Rust in an editor and several agents write Rust on the same projects, on one shared lab machine. Measured on 2026-12-02: renaming a method by text found 20 hits in 6 files where rust-analyzer, Rust's language server, found the 4 real uses in 2. The agents were working around a model that already existed. And the first design draft of the fix had the same habits our three weeks of pains came from: versions and paths typed into prose, a process nobody ended, a figure with no day.


### Row 3

About
: design

Aspect
: summary

Says
: rust-ide-one is one composed Rust IDE: Zed as the author's window, rust-analyzer as the one engine, and a bridge so that agents rename, find references and read errors by asking rust-analyzer instead of searching text. Everything in it is declared once in grenudi/rust-ide-one and built by nix as an ordinary user. This design is the composition's parts, each answering the same questions - which one, what, where, who answers, how to ask, where from, why, still true and who ends it, who may change it, how we know - with every answer coming from its owner and the stage that knows it, every limit with an owner, every figure with its day and source. Where nobody can answer yet, it says not known yet, and that is the work.


### Row 4

About
: design

Aspect
: example

Says
: A shop keeps its price list in one place: the till, the shelf label and the website all read the same list. When the price changes, it changes once and everyone sees it. If instead each clerk wrote prices on labels by hand, they would drift, and a customer would be charged one price and shown another. Our composition is that shop: the version of rust-analyzer, its settings and where it is installed are each written once and read by Zed and by every agent - never copied into a label of their own.


### Row 5

About
: design

Aspect
: glance

Says
: Fourteen parts, each a row. The author works in Zed on his own machine; Zed runs rust-analyzer on the lab, where the code is. Each agent's session loads one plugin, which starts a bridge for that session's worktree and lets Claude Code's own LSP tool read through the same rust-analyzer. Every rust-analyzer started anywhere is the one the flake built and installed, reading one settings file.


### Row 6

About
: design

Aspect
: changes

Says
: The first draft (2026-12-03, superseded) had the right parts and most of the right choices. What the ways changed is where facts live and who answers for them: versions, places and figures written into prose became questions asked of their owners; a build that ran at a session's start moved to install; settings the draft hoped one file could hold turned out, read from source, to need one file and no client options; and every process, folder and branch it makes got an owner and an end.


### Row 7

About
: design

Aspect
: grid

Says
: Every part is asked the same eleven questions (one-research's, for every new thing). A cell says how the answer is had: asked of its owner in a shape it declares, declared once as data, only as text, nobody, or not known yet. A mark in italics is what this design makes it; a plain one was read from a source or tried on the lab. What a part touches is drawn from the links, never typed twice. Open a part below for its answers, the stage each comes from and how it was checked.


### Row 8

About
: design

Aspect
: limits

Says
: Anything the composition makes that is finite or temporary - a process, memory, a folder, a branch, the store - has an owner, an end and a measure. A known value always carries the day it was seen and where; where nothing has been measured, it says not known yet.


### Row 9

About
: design

Aspect
: proofs

Says
: The design counts as done only where a test shows it. Each proof asks the stage it speaks of - the running bridge, the installed build, the files the flake writes - and lives in its owner's repository, in Rust. One passes today against the research's stand-in; the rest are the builder's first work, written to fail first.


### Row 10

About
: design

Aspect
: thin

Says
: Plainly: the parts that were measured (rust-analyzer's rename against text search, one bridge's cost) rest on one rename in one crate on one day. The rest was read from sources, not run: whether one settings file reaches every client, how the bridge behaves with its patches, Claude Code's LSP tool against this composition, several bridges at once, and whether the author can watch an agent's edit land live. Each is a question with the cheapest way to settle it, and most are settled by the build's first proofs.


### Row 11

About
: design

Aspect
: build

Says
: One item at a time, each landed and read back before the next; each is done when its proofs pass. Nothing here starts before the author has reviewed this design.


### Row 12

About
: features

Aspect
: example

Says
: Think of a word processor and a proofreader. An editor is the word processor: you type, it shows. An IDE is the word processor with a proofreader sitting beside you who has read the whole book: when you rename a character, they change every mention and not the word in someone else's quote; when you misspell a field of a form, they underline it before you hand the form in. A config file with a schema is a form with a proofreader who knows which boxes exist. Today the proofreader is at the Rust desk only; the forms (TOML, Nix, Makefile) have none yet.


### Row 13

About
: features

Aspect
: schemas

Says
: A schema is the list of boxes a form has. Tombi, a TOML helper that Zed can run, reads the schema a file names in its first line (a line starting with #:schema) and then completes keys and underlines the ones that do not exist. Our osfact files already name theirs: 27 of the 119 TOML files in the phone repositories. The owner of each format should publish its schema, because only the program that reads the file knows what it accepts; the composition's job is only to run Tombi. tad's and idealkb's files have none yet, and some osfact-family files lack the line.


### Row 14

About
: features

Aspect
: scale

Says
: On this machine the desktop (KDE) draws at 100 percent on a 24-inch screen whose size it knows to the millimetre: 92.5 dots per inch, which is an ordinary density, and Zed's text is an ordinary size for it. 'A bit small' is about how far the author sits, which no screen reports. So the screen's own data cannot choose the size by itself; what it can do is make one rule work on every screen: take the screen's millimetres, take one chosen reading distance, and give the text the same apparent size. The chosen distance is the author's, found by trying three sizes once. If he wants everything bigger, that is the desktop's own scale setting, not ours.


### Row 15

About
: features

Aspect
: fonts

Says
: Zed already ships a good free font, Lilex. The most compact free font that is still looked after is Iosevka: each letter is narrower, so about a fifth more characters fit on a line, which helps long lines in tables and SQL. The price is that the same size looks smaller, and the author already finds things small. So the proposal is to keep Lilex until he has seen Lilex, Iosevka and JetBrains Mono side by side, then pick. All are free to use and in the pinned package set.


### Row 16

About
: features

Aspect
: languages

Says
: The files we write are mostly Rust, SQL, Markdown, JSON, TOML, shell, a little YAML, Nix and Makefile. Each has a good free helper except two: Makefile has no real language server anywhere (a linter and a formatter are the most there is) and our SQL is DuckDB's dialect, which no helper is known to understand. The helpers are pinned the same way rust-analyzer is, so the author's Zed and the lab run the same versions. The author named Nix, Makefile and TOML, so they come first.


### Row 17

About
: features

Aspect
: agents

Says
: Will every agent use the IDE from now on? Not yet, and not by turning a switch. The IDE for agents is a small helper that starts rust-analyzer for one project. It is only loaded in sessions that start inside three repositories, and our sessions start in the home folder, so most never have it; switching it on for everyone would cost every session about 1.6 GB, used or not. The plan: make the helper cost almost nothing until it is used, then switch it on for every session. Showing the author a window: an agent can open a file at a line in his open Zed window when he asks to see it; by default no, or nine agents would fight for his screen. Zed's own agent protocol (ACP) lets him watch an agent he starts inside Zed, but our agents run outside Zed, so it does not reach them.


### Row 18

About
: features

Aspect
: review

Says
: What the author decides: whether the statuses and gaps in the table are right; the sizes after trying three; the font after seeing three; the order of the work; and whether the plugin may be enabled in his own settings file once the helper is cheap. What waits on messages from the Top to the owners of osfact, tad and idealkb: the schema items.


### Row 19

About
: features

Aspect
: topics

Says
: Zed can host a coding agent in its own panel, and the author can follow that agent's reading and editing. What it cannot do yet is let that agent ask Zed's own rust-analyzer a question (where is this used? rename this). A patch that does it already exists for Zed (578 lines, written in September by someone else), and the protocol's proposal is open. Our answer to 'why wait?' is: we do not. The rhizcut is for exactly this: our fork of Zed carries the patch as our first topic, rebuilt on each stable release, and a second small topic gives Claude's Zed adapter the two tools that call it. Both are ours to schedule; sending them to Zed later is a separate step on his word. What it gives: an agent started in Zed uses the one rust-analyzer the author already has open, and he sees its edits as they land. What it does not give: our other agents, which run outside Zed; they keep the cheap-until-used helper. First in line is the rhizcut itself, which waits only on the order of the rhizoid lane's queue, not on any technical block.


### Row 20

About
: ide-threads

Aspect
: summary

Says
: Today our agents work beside the author's editor: each is a desktop session that edits files on disk and, for Rust, asks a rust-analyzer of its own or one the broker shares. The proposal is to move the agents that write code - builders, programmers, keepers of a project's code - into the editor itself: each becomes a thread in the agent panel of one Zed, in the window of its project. All threads in a project and the author share that window's one rust-analyzer, so nothing loads twice and nothing starts cold between two short sessions; the author can watch any thread's edits as they happen. A project's window stays warm while the project is in focus - while a coordinator has work queued there or its lane holds the slot - and closes itself after an idle limit once nobody needs it. Coordinators, research and the Top stay desktop sessions: they start and message other sessions, which a thread cannot. Three pieces of Zed and its adapter are ours to make first, then the hold, the launcher and the start in ideal-agent, then one builder as a pilot while the author watches. The first step needs nothing built: try one Claude thread in stock Zed and see whether our start and guard reach it.


### Row 21

About
: ide-threads

Aspect
: world

Says
: Editors used to have one user. Coding agents arrived as separate programs: a terminal or a desktop app runs the agent, which reads and writes the same files the editor shows, and each agent that wants to understand the code starts its own language server - the program that knows which name is which - beside the editor's. Zed changed one part of that: through the Agent Client Protocol (ACP) any agent can run inside Zed's agent panel as a thread, many threads at once, each seeing the editor's open buffers and showing its edits in the author's window. What Zed does not offer is for another program to start such a thread and let it work alone: its link for that fills in the prompt but, on purpose, never sends it.


### Row 22

About
: ide-threads

Aspect
: problem

Says
: Here, several agents work on the same projects on one lab machine, and their sessions are short. Each rust-analyzer on a large project holds about 2 GB and takes minutes to load; on 2026-12-03 at 14:13 the machine ran out of memory and the system killed the whole Claude app - every session at once. The broker now shares one rust-analyzer per project among sessions, under one memory budget. But the agents still work beside the author, not with him: he sees their edits only afterwards, in git. He wants one home for people and agents - the same IDE, the same language server, warm while the project is in focus.


### Row 23

About
: ide-threads

Aspect
: example

Says
: A workshop with one big lathe. Today every worker who comes in for an hour wheels in a lathe of their own, warms it up, uses it for ten minutes and wheels it out; the room fills up, and once it was so full the fire marshal sent everybody home. The proposal is one lathe per job, kept running while that job is on the board, used in turn by whoever is working on it - and the owner of the shop at his bench in the same room, seeing each piece as it is cut. When a job comes off the board, its lathe is switched off after a while; the foreman (the broker) decides which lathe goes first when the room is full.


### Row 24

About
: ide-threads

Aspect
: focus

Says
: A project is in focus while someone holds it. A coordinator takes a hold for a project while its queue has work there or its lane holds the slot, and renews it as it goes; each hold has an end written on it. The author's own window counts as a hold that nobody else ends. The broker - the one program that already owns every shared rust-analyzer and the machine's memory budget - owns the holds and the warm windows: when no hold is live and no thread in the window is working, it waits the idle limit and closes the window; if memory is short, it closes the project idle longest first, never one where a thread is working. Zed's language servers count in that one budget, and the broker starts no second rust-analyzer for a project Zed already holds. The Zed process the broker starts runs outside the Claude app, so the system cannot kill it together with every session. Windows open behind the author's and never take his keyboard; each agent trusts only its own folder.


### Row 25

About
: ide-threads

Aspect
: start

Says
: A coordinator starts a builder much as now, with one command instead of a new desktop session: rust-ide-zed --thread with the role, the name, the brief and the project. It takes or renews the hold, opens the project's window if it is not open, starts a Claude thread there whose first message is the same four-line header a desktop session gets, and records the thread - who started it, its role, when - so that the coordinator, the lanes-waker and the patrol can list every thread and its state (working, waiting, stopped by an error). A thread cannot send messages to sessions: its report is what a report already is in substance - its change landed, its hand-over row, and a short report file in the starter's notes folder - and the starter sees it when the thread's state turns to waiting. After a usage limit, the coordinator sends the thread "continue". The slot hand-off between lanes is between coordinators and does not change. In ideal-agent, orchestrate-agents starts a builder as a thread where its project has a warm Zed; the start and the guard must reach a thread - whether they do by themselves is the first thing to try.


### Row 26

About
: ide-threads

Aspect
: lost

Says
: What a thread will not have that a desktop session has: sending messages to and starting other sessions; the app's task list and wrap-up box, artifacts, the browser pane and scheduled tasks; the usage display; and possibly the plugin's hooks, skills and subagents, the permission modes and the session id our window ownership keys on - not known until tried. What is risky: threads do not appear in the app's linked-sessions list, so the coordinators and the author follow them through the launcher's listing and Zed's threads sidebar; many threads in one window can crowd the author's view, which Zed's sidebar groups by project and its notifications soften; the start verb is a door into a running editor, kept to the same user's local socket and never opened to links; and every Zed release must carry three topics of ours until upstream takes them.


### Row 27

About
: ide-threads

Aspect
: things

Says
: | | The warm workspace | The hold | The thread | The thread record |
|---|---|---|---|---|
| What are you? | a thing that runs: a project's window in the user's one Zed, with its language servers | a wish written down: keep this project warm until T | a thing that runs: one agent's ACP session in the panel | something observed: who started which thread, when, its state |
| Which one? | the project's root folder | project, holder session, until | its ACP session id | the session id |
| Who answers for you? | the broker | the coordinator that took it (the author for his own window) | its starter | the launcher's state, read from Zed's listing |
| How do I ask you? | rust-ide-broker --status | rust-ide-zed --hold, listed by --status | rust-ide-zed --threads (Zed's listing, topic 3) | rust-ide-zed --threads |
| Who ends you? | the broker, after the idle limit once no hold is live and no thread works, or for the budget | its until, or its holder when the queue is empty there | its starter, archiving it after the report | ends with the thread |
| Where from? | the first hold's launch | a coordinator's queue or slot | rust-ide-zed --thread with a brief | the launch, then Zed's state |
| Why? | one rust-analyzer per project, nothing cold (the author, 2026-12-03) | "in focus" written down with an end | agents work through his IDE | the waker, the patrol and the starter must see threads |
| Who may change you? | the broker only; the author's own window is never closed by it | its holder | its starter and the author | the launcher |
| How do we know? | not known yet: the pilot measures it | not known yet | not known yet: the first try | not known yet |


### Row 28

About
: ide-threads

Aspect
: order

Says
: First, needing nothing built: one Claude thread in stock Zed, to see what of our start, guard, skills and resume reach it. Then rhizoid's Zed cutting; then the LSP proxy in Zed and the tool pair in the adapter, together; then our start verb as a third Zed topic, and, beside it, the broker's warm holds; then the launcher and ideal-agent's start for threads; then one rust-ide-one builder as a thread while the author watches. Lane by lane after that.


### Row 29

About
: ide-kernel-tools

Aspect
: summary

Says
: The best kernel setups in the world do not put every tool in the editor. They put each one where its answer helps in time: a map and live errors while you type (clangd), a style check on what you just changed (checkpatch), deeper checks and sweeping rewrites when you ask (sparse, the devicetree checks, Coccinelle), a strict gate before a series leaves, and the mail itself only by your hand (b4). We already have the map. The proposal is one table of 'checks' beside the language servers, so you and the agents get the same findings from the same code. Nothing here is built; the first step is small.


### Row 30

About
: ide-kernel-tools

Aspect
: world

Says
: Kernel developers read code with clangd on a compile database made after a build; older hands use cscope and tags, and the web's Elixir for versions they do not have on disk. A maintainer expects of every patch: checkpatch (a Perl script in the kernel tree), a clean build with extra warnings (W=1), sparse (a stricter type checker), no new devicetree-schema warnings for SoC boards, and the right recipients from get_maintainer. Coccinelle rewrites code by pattern across the whole tree. b4 prepares and sends the series, and runs checkpatch itself. The kernel's own rules for AI agents say: an agent never adds a Signed-off-by, names the analysis tools it used in an Assisted-by line, runs checkpatch, and never sends anything itself.


### Row 31

About
: ide-kernel-tools

Aspect
: problem

Says
: We have the map and little else. A builder runs checkpatch by hand in a shell; the lane builds with W=1 and runs the devicetree check when someone remembers; Coccinelle and sparse are not used; nothing refuses a series that fails. Zed gives us two limits to design around: its tasks only print text in a terminal (they cannot put marks in the code), and an inline checker needs an extension of our own, which we cannot yet ship.


### Row 32

About
: ide-kernel-tools

Aspect
: example

Says
: A proofreader, a typesetter and a post office. While you type, the proofreader underlines slips on the line you just changed (clangd, and checkpatch on your change). When you ask, a specialist reads the page for a deeper kind of mistake (sparse) or rewrites every occurrence of a phrase in the book (Coccinelle). Before the manuscript leaves, the typesetter checks all of it against the publisher's rules and refuses to print if it fails (the lane's gate). The post office is yours: nothing is mailed until you say so (b4).


### Row 33

About
: ide-kernel-tools

Aspect
: where

Says
: Three places and one outside. While editing: the IDE and the agents' front show clangd's findings and checkpatch's on your change, marks for you once our small Zed server exists, the same lines in the agents' reply. On request: a named check (sparse on this file, the devicetree check for this board, a Coccinelle patch over this folder), as a Zed task for you and a tool for agents. Before a series leaves: the lane's gate, which runs the same checks strictly and refuses; it is not in the editor on purpose, because a refusal in an editor is skipped. Outside: sending mail, only on your word; b4 may fetch others' series and run the same checkpatch.


### Row 34

About
: ide-kernel-tools

Aspect
: python

Says
: Some kernel tools are Python: the compile-database script, kernel-doc, the devicetree schema checker, Coccinelle's report scripts, and b4. We write none and call none around the build. The one script we needed (the compile database) is already replaced by our own Rust reader. The kernel's own build and our pinned packages still run Python inside themselves for the W=1 build, the devicetree check and Coccinelle's rules; we enter them only through their own commands, and the decision lists this as a limit.


### Row 35

About
: ide-kernel-tools

Aspect
: order

Says
: First the table of checks and checkpatch on your change in the agents' front (small, and measured to work). Then the one check tool (sparse once measured on our builds, the devicetree check, Coccinelle). Then Zed tasks for you. The lane's gate (lab-tools and the walleye lane) follows the table. The inline marks in Zed come last, because one unknown must be settled first: how we ship an extension of our own. The skill for sending a kernel patch and the plugin's text go alongside.


### Row 36

About
: ide-kernel-tools

Aspect
: review

Says
: What the author decides: whether upstream-bound kernel commits swap our Co-Authored-By trailer for the kernel's Assisted-by (question kernel-trailers), and whether Google's Sashiko reviewer is worth one trial (question kernel-sashiko). What waits on messages from the Top to the owners: the items for lab-tools, the walleye lane and ideal-agent, marked as routed.


### Row 37

About
: ide-kernel-tools

Aspect
: pack

Says
: The author asked for one thing, 'a developer console for work', so that the kernel tools are backed by the IDE and not scattered in instructions. The answer: a pack inside the one composition, not a second plugin. A pack is a folder that declares, once, everything one domain adds: its file kinds and language servers, its checks, the tools to install, the Zed tasks, the b4 settings and the text of its skill. The composition switches it on as one thing. Agents still have one front and one broker, and the author still has one Zed, so there is one keyhole for both. The 'console' is the pack's one list of what can be asked of a kernel tree, shown three ways from the same rows: on the command line, in the agents' tool menu and in Zed's task list. What is true of any kernel tree lives in the pack; what is true of the Pixel 2 (which topics are gated, its recipients) stays in the walleye lane, which calls the pack.


### Row 38

About
: ide-kernel-tools

Aspect
: skills

Says
: A skill keeps the way and where to ask, never a flag or a version. The plugin's rust-ide skill becomes a few lines: use the front's tools for every kind of file the table lists, never grep and sed, ask the list what a tree offers; its list of kinds is produced from the table. The skill for sending a kernel patch becomes the order of steps (reproduce, fix, build, run the gate, take the trailer lines from the gate's record, hand to the author, never send). The lanes drop copied command lines for one pointer. Their tests ask the list instead of reading files.


### Row 39

About
: ide-kernel-tools

Aspect
: trailers

Says
: The author said yes to the kernel's own rule: patches that go to the kernel carry an Assisted-by line naming the tools that were run, no Signed-off-by from an agent (his is added when he sends), and not our Co-Authored-By. The line is printed from the gate's record of what ran, so it cannot name a tool that did not.


### Row 40

About
: ide-kernel-tools

Aspect
: sashiko

Says
: Sashiko, Google's patch reviewer, is free software, but each review sends the patch and the files around it to a paid model provider, by default Google's Gemini; it can use Claude, a compatible endpoint, or an agent CLI instead. The author said to try it if free. One trial is filed: one already-public series, a provider he picks, cost and findings recorded; private code is never sent without his word on the provider.


### Row 41

About
: ide-kernel-tools

Aspect
: name

Says
: The author settled it: the kernel toolset is the pack 'kernel' inside rust-ide-one, and rust-ide-one stays the name of the whole ('it speaks for itself on multiple levels'). No separate product name, no rename. 'Pack' is the word for a declared, switchable bundle of one domain's tools; layer, profile, module, plugin, extension and console already mean something else here.


### Row 42

About
: arch-package

Aspect
: summary

Says
: Today rust-ide-one is a per-user nix install, not an Arch package: pacman knows none of its needs, nothing takes it down, and zed and rust-analyzer are installed twice. It becomes a pacman package declared in this repository, depending on Arch's own zed, rust-analyzer and language servers, with packages of ours for the five pieces Arch lacks, and published through one signed repository, [grenudi], that serves every Arch package of the author's projects. Nix is kept only until the package passes its proofs. Nothing is built yet: the lanes are paused.


### Row 43

About
: arch-package

Aspect
: diagram

Says
: ```mermaid
flowchart LR
  subgraph P["each project's git (rust-ide-one, osctrl-arch)"]
    A["packaging/arch/PKGBUILD + .SRCINFO<br/>depends = Arch's packages"]
    C["packaging/conveyor.toml"]
  end
  subgraph R["project release (conveyor publish.yml)"]
    B["built + tested in a clean container<br/>unsigned .pkg.tar.zst on the release"]
  end
  subgraph S["grenudi/arch-repository = [grenudi]"]
    K["takes each listed project's release<br/>checks sha256, signs with the one key<br/>repo-add keeping the others"]
    W["GitHub Pages<br/>grenudi.github.io/arch-repository/x86_64"]
  end
  M["a machine: pacman.conf [grenudi]<br/>key lsigned once<br/>pacman -S rust-ide-one / -R takes it all"]
  X["Arch's own repositories<br/>zed, rust-analyzer, servers, fonts"]
  A --> B
  C --> B
  B --> K --> W --> M
  X -->|depends satisfied by pacman| M
```


### Row 44

About
: arch-package

Aspect
: cargo-tools

Says
: The cargo tools the author asked about, as one-research #15 found them (docs/needs.md): system-deps only checks, at build, that pkg-config libraries are there - it never installs; cargo-dist installs dependencies on CI build machines only; cargo-deb and cargo-generate-rpm turn a crate into a .deb or an .rpm whose needs apt or dnf then satisfy - the right idea, for other distributions; cargo-aur writes a PKGBUILD for a binary release, its needs written by hand. None of them replaces pacman or nix: nobody has made cargo an operating system's package manager, and one-research decided against it - each fact has one owner, and the distribution's package is the owner of what a program needs. On Arch the PKGBUILD is that declaration, so we write it ourselves.


### Row 45

About
: arch-package

Aspect
: why-nix

Says
: Why nix was used: flake.lock owned every version exactly, it installed as a user with no root, and it carried our patches; pacman's zed was set aside for having no place for our patches and needing root. Measured on 2026-12-07, Arch is at or ahead of every pin (zed 1.31.0 against 1.30.2), a PKGBUILD carries patches as well, and root is needed once, by pacman, which should own the programs anyway. What nix costs: a second store beside pacman, no teardown, and a workaround so its Zed finds the machine's GPU.


### Row 46

About
: arch-package

Aspect
: repository

Says
: One shared repository, decided in the conveyor's base (decision 2026-12-07-one-arch-repository-grenudi, item cv-arch-shared-repository): the pacman section [grenudi], kept in grenudi/arch-repository - the author's own name kept, the section named after him as the ArchWiki's personal repositories are (alerque, seblu, heftig). Each project builds and tests its package and puts it, unsigned, on its release; the shared repository takes it, signs it with its one key and serves it, keeping every other package. A machine adds one section and trusts one key, however many packages come. It is needed from the day a second project's package exists - rust-ide-one's - and osctrl moves into it once it serves osctrl.


### Row 47

About
: features

Aspect
: summary

Says
: An editor shows text. An IDE also understands the project: it knows which name is which, marks mistakes while you type, fixes and renames safely, runs and debugs, and checks every config file against what it should say. Visual Studio for C# is the reference. Measured against it on 2026-12-03, rust-ide-one is strong where rust-analyzer does the work (finding, reading, renaming and diagnosing Rust, for the author in Zed and, with some gaps, for agents) and thin in four places the author noticed or would hit next: config files are not checked (TOML shows colours only), Nix and Makefile and most of the other file kinds we use have no server set up, the size and font are Zed's defaults, and most agents do not use the IDE: every session is offered it, yet in the week to 2026-12-08 only 3 of 134 sessions that worked on Rust called it (counted by ideal-agent ide-use). Every gap has an owner and a backlog item; nothing here is built yet.
