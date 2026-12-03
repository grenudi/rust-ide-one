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
: summary

Says
: An editor shows text. An IDE also understands the project: it knows which name is which, marks mistakes while you type, fixes and renames safely, runs and debugs, and checks every config file against what it should say. Visual Studio for C# is the reference. Measured against it on 2026-12-03, rust-ide-one is strong where rust-analyzer does the work (finding, reading, renaming and diagnosing Rust, for the author in Zed and, with some gaps, for agents) and thin in four places the author noticed or would hit next: config files are not checked (TOML shows colours only), Nix and Makefile and most of the other file kinds we use have no server set up, the size and font are Zed's defaults, and most agents do not use the IDE at all because their sessions start where the plugin is not loaded. Every gap has an owner and a backlog item; nothing here is built yet.


### Row 13

About
: features

Aspect
: example

Says
: Think of a word processor and a proofreader. An editor is the word processor: you type, it shows. An IDE is the word processor with a proofreader sitting beside you who has read the whole book: when you rename a character, they change every mention and not the word in someone else's quote; when you misspell a field of a form, they underline it before you hand the form in. A config file with a schema is a form with a proofreader who knows which boxes exist. Today the proofreader is at the Rust desk only; the forms (TOML, Nix, Makefile) have none yet.


### Row 14

About
: features

Aspect
: schemas

Says
: A schema is the list of boxes a form has. Tombi, a TOML helper that Zed can run, reads the schema a file names in its first line (a line starting with #:schema) and then completes keys and underlines the ones that do not exist. Our osfact files already name theirs: 27 of the 119 TOML files in the phone repositories. The owner of each format should publish its schema, because only the program that reads the file knows what it accepts; the composition's job is only to run Tombi. tad's and idealkb's files have none yet, and some osfact-family files lack the line.


### Row 15

About
: features

Aspect
: scale

Says
: On this machine the desktop (KDE) draws at 100 percent on a 24-inch screen whose size it knows to the millimetre: 92.5 dots per inch, which is an ordinary density, and Zed's text is an ordinary size for it. 'A bit small' is about how far the author sits, which no screen reports. So the screen's own data cannot choose the size by itself; what it can do is make one rule work on every screen: take the screen's millimetres, take one chosen reading distance, and give the text the same apparent size. The chosen distance is the author's, found by trying three sizes once. If he wants everything bigger, that is the desktop's own scale setting, not ours.


### Row 16

About
: features

Aspect
: fonts

Says
: Zed already ships a good free font, Lilex. The most compact free font that is still looked after is Iosevka: each letter is narrower, so about a fifth more characters fit on a line, which helps long lines in tables and SQL. The price is that the same size looks smaller, and the author already finds things small. So the proposal is to keep Lilex until he has seen Lilex, Iosevka and JetBrains Mono side by side, then pick. All are free to use and in the pinned package set.


### Row 17

About
: features

Aspect
: languages

Says
: The files we write are mostly Rust, SQL, Markdown, JSON, TOML, shell, a little YAML, Nix and Makefile. Each has a good free helper except two: Makefile has no real language server anywhere (a linter and a formatter are the most there is) and our SQL is DuckDB's dialect, which no helper is known to understand. The helpers are pinned the same way rust-analyzer is, so the author's Zed and the lab run the same versions. The author named Nix, Makefile and TOML, so they come first.


### Row 18

About
: features

Aspect
: agents

Says
: Will every agent use the IDE from now on? Not yet, and not by turning a switch. The IDE for agents is a small helper that starts rust-analyzer for one project. It is only loaded in sessions that start inside three repositories, and our sessions start in the home folder, so most never have it; switching it on for everyone would cost every session about 1.6 GB, used or not. The plan: make the helper cost almost nothing until it is used, then switch it on for every session. Showing the author a window: an agent can open a file at a line in his open Zed window when he asks to see it; by default no, or nine agents would fight for his screen. Zed's own agent protocol (ACP) lets him watch an agent he starts inside Zed, but our agents run outside Zed, so it does not reach them.


### Row 19

About
: features

Aspect
: review

Says
: What the author decides: whether the statuses and gaps in the table are right; the sizes after trying three; the font after seeing three; the order of the work; and whether the plugin may be enabled in his own settings file once the helper is cheap. What waits on messages from the Top to the owners of osfact, tad and idealkb: the schema items.


### Row 20

About
: features

Aspect
: topics

Says
: Zed can host a coding agent in its own panel, and the author can follow that agent's reading and editing. What it cannot do yet is let that agent ask Zed's own rust-analyzer a question (where is this used? rename this). A patch that does it already exists for Zed (578 lines, written in September by someone else), and the protocol's proposal is open. Our answer to 'why wait?' is: we do not. The rhizcut is for exactly this: our fork of Zed carries the patch as our first topic, rebuilt on each stable release, and a second small topic gives Claude's Zed adapter the two tools that call it. Both are ours to schedule; sending them to Zed later is a separate step on his word. What it gives: an agent started in Zed uses the one rust-analyzer the author already has open, and he sees its edits as they land. What it does not give: our other agents, which run outside Zed; they keep the cheap-until-used helper. First in line is the rhizcut itself, which waits only on the order of the rhizoid lane's queue, not on any technical block.
