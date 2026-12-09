<!-- Generated from data/ by tad. Do not edit by hand. -->

# Session Log

<a id="2026-12-02-rust-ide-research"></a>
### Research: one Rust IDE for agents and the author

Entry date
: 2026-12-02

Done
: Counted how agents write Rust (400 transcripts), read the landscape (Zed, ACP, Claude Code's LSP tool, bridges, VS Code, presence), fetched rust-analyzer without root from lab-tools' nix pin, measured one osfact rename by text and through rust-analyzer with the same model, decided Zed as the base with agents through a declared bridge, landed tests/ide_rename.rs (ignored until the composition) and eight backlog rows; the author's words in marshall-oco/conversation #11.

Considered
: Running the pair as headless claude -p with an MCP config: refused, the app's CLI has no login of its own, so two subagents ran it with a one-off command over the bridge.

Rejected
: Landing the measurement glue (shell logic, practice 21); a Zed install by an agent (needs the Top).

About
: composition

---


<a id="2026-12-03-design-before-build"></a>
### Design asked for before building

Entry date
: 2026-12-03

Done
: Wrote decision 2026-12-03-the-composition-design and research rust-ide-composition-looked-around; the code built earlier (flake, plugin, test green) is set aside on branch builder/ide-repository, not landed.

Considered
: Landing the code first: the author asked for the design first.

About
: composition

---


<a id="2026-12-03-the-design-redone-with-one-research-s-ways-as"></a>
### The design redone with one-research's ways, as rows and DESIGN.md, for the author's review

Entry date
: 2026-12-03

Done
: Research-lead (Design: rust-ide-one), 2026-12-03: read the draft, one-research's ways (WAYS.md, F4, F10) and the set-aside builder/ide-repository (material only, untouched); a researcher read the draft's thin points from source (research/composition/2026-12-03/sources-read.md). Recorded: research rust-ide-design-after-ways (supersedes rust-ide-composition-looked-around); five decisions superseding 2026-12-03-the-composition-design; tables parts, answers, links, limits, proofs, questions, changes, plain with their records; 14 parts, 140 answers, 17 links, 7 limits, 8 proofs, 11 questions, 19 changes; backlog re-ranked 1-7 with proofs; the author's two turns. DESIGN.md rendered by tad q design; make render writes it and make verify fails when it is stale. README: the base is in knowledge-base/ (one-research pain readme-still-says-data). Built nothing.

Considered
: tad cannot write a page from a query (one-research backlog tad-renders-a-document-from-a-query, for tad-engine): done one-research's way, a named query piped through jq, with make verify as the mover.

Rejected
: Writing the failing proofs now: the brief says build nothing and touch no code branch; they are rows (state not-written) and the builder's first work.

About
: composition

---


<a id="2026-12-03-ide-composition-built"></a>
### The composition built from the design

Entry date
: 2026-12-03

Done
: flake (wrapper, patched bridge, zed-settings, composition, install app), settings/rust-analyzer.toml, plugin (.mcp.json, .lsp.json, launchers), four proofs in Rust; installed to the gc root; proofs pass.

Considered
: nix run in the launcher (rejected by the design: builds at start); client options (rejected: the bridge cannot carry them).

About
: composition

---


<a id="2026-12-03-agent-bridge-built"></a>
### The agent bridge's proofs

Entry date
: 2026-12-03

Done
: bridge-ends and rename-after-edit with controls, per-worktree build folders in the launchers, the plugin's rust-ide skill with the fallback marked a workaround; ide_rename.rs passes against the checkout.

Considered
: Asking references by name in rename-after-edit (it never answered): hover by position instead.

About
: agent-bridge

---


<a id="2026-12-03-zed-and-memory"></a>
### Zed local on the host GPU, remote kept, bridge memory measured

Entry date
: 2026-12-03

Done
: rust-ide-zed from the composition (nixpkgs Zed on the GTX 1080 through the host's driver), remote development kept declared, the plugin key checked byte for byte, bridge memory measured on the fixture and lab-tools.

Considered
: nixGL with NVIDIA's installer for the version; ZED_ALLOW_EMULATED_GPU.

Rejected
: Removing the remote server part: the author keeps remote development.

About
: composition

---


<a id="2026-12-03-proper-ide-research"></a>
### Research: what makes rust-ide-one a proper IDE

Entry date
: 2026-12-03

Done
: Recorded the author's three turns; measured the display, the plugin's reach, osfact's schema pins and the locked nixpkgs (servers and fonts); read Zed's docs and the Tombi docs; made the features table (42 rows), six research rows, six proposed decisions, 13 backlog items, seven questions and FEATURES.md rendered from the rows. Built and installed nothing.

Considered
: A second researcher per question: one agent at a time was asked. Running Tombi on a part file: nothing is installed in this run.

Rejected
: Writing schemas for tad and idealkb here: their owners publish. Opening a Zed window to test the CLI: the author is not at the machine; left as a witnessed item.

About
: ide-features

---


<a id="2026-12-03-agents-as-zed-threads-design"></a>
### Design: agents as threads in one Zed

Entry date
: 2026-12-03

Done
: Read this base's Zed, adapter, broker and window rows; Zed 1.30.2's CLI from the locked nixpkgs; Zed's agent-panel docs, PRs #47959 and #50936 and discussion #66184; claude-agent-acp's README. Recorded research ide-threads-looked-around, decision 2026-12-03-agents-as-threads-in-one-zed (proposed, amends 2026-12-03-agents-through-zeds-rust-analyzer-by-our-topics), seven questions, six backlog items with proofs, the author's three turns (their moments are the brief's write time, 14:30 CET; he said them before it; the first is the Top's relay, not verbatim), plain rows and a new query threads-doc rendering THREADS.md. Build nothing, by the brief's stop: the failing tests are named as each item's proof, not written.

Considered
: Five vectors (research ide-threads-looked-around).

Rejected
: See the decision's rejected.

About
: ide-threads

---


<a id="2026-12-03-threads-trial-step-1"></a>
### Step 1: the adapter trial, half settled

Entry date
: 2026-12-03

Done
: Recorded the author's approval ("Approve, try it") as a turn, decision 2026-12-03-threads-design-accepted-with-defaults (amends the design) and the three defaults as answers. Fetched Zed's pinned claude-agent-acp 0.114.0 (checksum checked) onto disk, ran it as an ACP agent in a throwaway rust-ide-one worktree with initialize and session/new: plugins, skills and ideal-agent's start load; modes and resume offered; not signed in. Closed what was opened: the worktree, the ideal-agent state file of the trial session, the 503 MB download (re-fetchable by its checksum). No Zed window was opened and no topic or cutting touched.

About
: ide-threads

---


<a id="2026-12-03-threads-login-and-peers"></a>
### Where a thread's login comes from

Entry date
: 2026-12-03

Done
: Recorded the author's turn. Read the live thread's processes (variable names only, one value's length), Zed's log and Claude Code's session registry; ran the Zed-installed Claude headless in a throwaway folder (auth status, one prompt). Found: the thread is not signed in; it joins the desktop sessions' peer list. The checks that need a signed-in turn wait on his one sign-in. Closed the throwaway folder; his Zed and thread were left as they are, his.

About
: ide-threads

---


<a id="2026-12-03-threads-step-1-done"></a>
### Step 1 done; Claude Agent restored

Entry date
: 2026-12-03

Done
: After the author's sign-in: the signed-in checks headless (research ide-threads-signed-in-checks) and decision 2026-12-03-threads-are-peers-and-run-unasked. On the Top's word, found why his Zed said claude-acp was not registered (research ide-threads-claude-agent-dropped), restored the entry in his live settings, and the composition now declares it (#33, landed and installed by the builder). Closed: the trial's sessions, transcripts and state files, the worktrees, the run folders; my first stuck adapter run was ended by its processes' folder, never by name, since his Zed runs the same binary.

About
: ide-threads

---


<a id="2026-12-03-kernel-toolset-research"></a>
### Research: the kernel toolset for agents and the IDE

Entry date
: 2026-12-03

Done
: Read the kernel tools at v7.3 (languages, scripts, the kernel's own rules for agents), the pinned nixpkgs, b4's docs, Zed's task and extension limits; measured checkpatch on a diff; recorded 2 research rows with sources and material, 2 decisions, 8 feature rows, 14 backlog items (4 routed to other owners), 5 questions, 2 proofs not written, KERNEL.md rendered by tad q kernel-doc. Nothing built.

Considered
: efm-langserver for inline marks; a task-only IDE; sparse and smatch inline; Elixir self-hosted; ctags beside clangd

Rejected
: see decision 2026-12-03-kernel-tools-by-when-they-help

About
: ide-kernel-tools

---


<a id="2026-12-03-kernel-pack-design"></a>
### Kernel pack: packaging, name, trailers, Sashiko

Entry date
: 2026-12-03

Done
: Recorded the author's three answers as turns and closed kernel-trailers and kernel-sashiko; researched Sashiko (free, Apache-2.0; code goes to the configured provider, Gemini by default) and prior art for bundles and words; decided the kernel toolset is a pack of the one composition, and Assisted-by from the gate's record; asked the author the pack's name and the composition's later rename; filed 4 backlog items (trailers verb, b4-config verb, name applied, Sashiko trial) and retitled 5; KERNEL.md extended. Nothing built.

Considered
: a separate plugin; a separate extension; a console program; names kernel, kernel-one, linux-kernel-ide-one, kdev; composition names dev-one, bench-one, ide-one

Rejected
: see the decisions

About
: ide-kernel-tools

---


<a id="2026-12-07-arch-package-research"></a>
### Research: rust-ide-one as an Arch package

Entry date
: 2026-12-07

Done
: Research for the author's turn 2026-12-07-062454 (brief from the Top): measured rust-ide-one against osctrl-arch's way (research arch-package-how-it-stands, material research/arch-package/2026-12-07/), read why nix was chosen, checked every piece in Arch and the AUR, asked Lighthouse what to watch for in a shared repository, and decided: an Arch package (2026-12-07-rust-ide-one-is-an-arch-package), declared in this project (2026-12-07-the-package-lives-in-the-project), published through one shared repository [grenudi] (in the conveyor's base). Wrote the failing proof tests/arch_package.rs; three backlog items for the builder. Built nothing: the lanes are paused.

Considered
: Nix only; nix and pacman side by side; an Arch package carrying the nix closure; IgnorePkg or own pinned builds of zed and rust-analyzer; cargo-aur, cargo-dist, cargo-deb as the packager; the AUR; a separate rust-ide-one-arch repository; PKGBUILDs collected in the shared repository

Rejected
: Each in decision 2026-12-07-rust-ide-one-is-an-arch-package or 2026-12-07-the-package-lives-in-the-project, with why

About
: arch-package

---


<a id="2026-12-07-arch-pieces"></a>
### The five pieces Arch lacks, as packages

Entry date
: 2026-12-07

Done
: packaging/arch/{nil,dts-lsp,kconfig-lsp,checkmake,mcp-language-server}/PKGBUILD, each built in a clean Arch container on the lab (docker archlinux:latest) and installed by pacman in another; .github/workflows/arch-pieces.yml does the same in CI (servers proved by an LSP initialize answer, packaging/test/lsp-answers.sh) and on main releases each new version as NAME-vPKGVER-PKGREL for the conveyor's arch-release.yml (decision 2026-12-07-each-piece-its-own-release-tag). Our mcp-language-server patch moved to packaging/arch/mcp-language-server/; the flake reads it there.

Considered
: The AUR first (brief): checkmake (barbuk's AUR PKGBUILD, 0.3.2) and mcp-language-server (0.1.1, no patches) are built on, credited; nil has only nil-git there (2024); dts-lsp and kconfig-lsp are in neither Arch nor the AUR, so they follow nixpkgs' builds. Contributing back: the AUR checkmake fails at 0.3.2 (its default make goal lints, and the tag fails its own lint) and its URL is the old one - a comment to its maintainer is a message on the author's behalf, so it is proposed, not sent.

Rejected
: --version as the pieces' smoke: kconfig-lsp ignores its arguments and exits 0 on a closed input, which proves nothing; the initialize answer does. Makepkg's LTO for dts-lsp: tree-sitter's C built as GCC bitcode cannot be linked by lld, which rustc now uses (options=('!lto'), Arch's usual answer).

About
: arch-package

---


<a id="2026-12-07-arch-package"></a>
### rust-ide-one as a pacman package

Entry date
: 2026-12-07

Done
: packaging/arch/PKGBUILD (+ .SRCINFO, packaging/conveyor.toml) depending on Arch's zed, rust-analyzer and servers and on [grenudi]'s five pieces; rust-ide-compose (src/compose.rs) composes into /usr/lib/rust-ide-one what the flake composed into its gc root; the programs find their declarations by a root built in; the launcher's GPU workaround is the nix install's alone (a partial one refused); the table names each server's Arch package; the README's install lines are packaging/test/install.sh, which packaging/test/prove.sh runs. Proved on the lab: in a clean archlinux container the README's lines with the live [grenudi] installed the built package (pacman -Q rust-ide-one 0.1.0-1) and cargo test passed against it, 132 tests, none failed. CI (arch-package.yml) builds, proves, releases v0.1.0-1 on main and proves the served package weekly.

Considered
: The proofs' controls built unpatched programs with nix; on Arch the bare rust-analyzer is Arch's own and the bare bridge is upstream's tag by go install (the proofs' need, as nix was). The front needs XDG_RUNTIME_DIR, which a login session gives and a container does not: prove.sh makes it. Gaps raised to the Top, not bent: shell in prove.sh chooses between the README's last line and a package file, and the workflows read pkgver/pkgrel with sed - a Rust proof runner would hold both; and the conveyor's artifact name and take by tag prefix.

Rejected
: Leaving the nix controls failing on Arch: a control that cannot run proves nothing. Reading the launcher's declaration from a wrapper script (the flake's): the package has none. A pacman -Sy without -u in proofs: a partial upgrade.

About
: arch-package

---


<a id="2026-12-08-agents-use-the-ide"></a>
### Agents and the IDE, measured; two stale items closed

Entry date
: 2026-12-08

Done
: ideal-agent's builder (builder--ideal-agent--agents-use-the-ide) counted with ideal-agent ide-use: in the week to 2026-12-08, 3 of 134 sessions that worked on Rust called the bridge or the LSP tool, 86 changed .rs by shell. Here: the features row agents-use-ide set to partial from that count; rust-ide-enable-for-every-session done (the plugin is enabled in the user's settings; who enabled it is not recorded) with decision 2026-12-08-plugin-enabled-for-every-session superseding the per-repository one; rust-ide-pin-timer dropped (the timer went with the nix install, #48); the features summary's agents clause renewed.

Considered
: Leaving the features row a GAP: the tools are offered to every session now, so the gap is use, not reach.

Rejected
: Renewing the rest of the features summary (Nix and Makefile servers, dated 2026-12-03): the owner's, not this change's.

About
: ide-agents-use

---


<a id="2026-12-09-licence-said-once"></a>
### Licence said once (practice licence-said-once): REUSE and the licence check removed

Entry date
: 2026-12-09

Done
: LICENSE was already 0BSD and Cargo.toml says 0BSD. Removed REUSE.toml, knowledge-base/bin/check-licences.sh and its step in tad.yml; README says the licence once. PKGBUILDs of others' software keep their fields (kconfig-lsp, nil, dts-lsp, checkmake, mcp-language-server, zed-grenudi). The author's ask and go of 2026-12-09, relayed by b-ia-zbe.

Considered
: check-licences.sh is an idealkb generic file: the pin job may lay it back until ideal-knowledge-base releases its removal; unwired it is harmless; delete it again then. Its mentions in knowledge-base/README.md and bin/README.md are laid by the same release.

About
: composition
