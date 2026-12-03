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
