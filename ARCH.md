# rust-ide-one as an Arch package

*Every line below is made from the rows of this repository's knowledge base by one named query (`tad q arch-doc`); to change the document, change the rows.*

**In short.** Today rust-ide-one is a per-user nix install, not an Arch package: pacman knows none of its needs, nothing takes it down, and zed and rust-analyzer are installed twice. It becomes a pacman package declared in this repository, depending on Arch's own zed, rust-analyzer and language servers, with packages of ours for the five pieces Arch lacks, and published through one signed repository, [grenudi], that serves every Arch package of the author's projects. Nix is kept only until the package passes its proofs. Nothing is built yet: the lanes are paused.

## From a project to pacman

```mermaid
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

## Why nix, and why no longer

Why nix was used: flake.lock owned every version exactly, it installed as a user with no root, and it carried our patches; pacman's zed was set aside for having no place for our patches and needing root. Measured on 2026-12-07, Arch is at or ahead of every pin (zed 1.31.0 against 1.30.2), a PKGBUILD carries patches as well, and root is needed once, by pacman, which should own the programs anyway. What nix costs: a second store beside pacman, no teardown, and a workaround so its Zed finds the machine's GPU.

## The cargo packaging tools

The cargo tools the author asked about, as one-research #15 found them (docs/needs.md): system-deps only checks, at build, that pkg-config libraries are there - it never installs; cargo-dist installs dependencies on CI build machines only; cargo-deb and cargo-generate-rpm turn a crate into a .deb or an .rpm whose needs apt or dnf then satisfy - the right idea, for other distributions; cargo-aur writes a PKGBUILD for a binary release, its needs written by hand. None of them replaces pacman or nix: nobody has made cargo an operating system's package manager, and one-research decided against it - each fact has one owner, and the distribution's package is the owner of what a program needs. On Arch the PKGBUILD is that declaration, so we write it ourselves.

## One repository for every package

One shared repository, decided in the conveyor's base (decision 2026-12-07-one-arch-repository-grenudi, item cv-arch-shared-repository): the pacman section [grenudi], kept in grenudi/arch-repository - the author's own name kept, the section named after him as the ArchWiki's personal repositories are (alerque, seblu, heftig). Each project builds and tests its package and puts it, unsigned, on its release; the shared repository takes it, signs it with its one key and serves it, keeping every other package. A machine adds one section and trusts one key, however many packages come. It is needed from the day a second project's package exists - rust-ide-one's - and osctrl moves into it once it serves osctrl.

## The decisions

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

## The work, in order

- **rust-ide-arch-missing-pieces** (done) - Packages of ours for the five pieces Arch lacks: mcp-language-server with its three patches, nil, dts-lsp, kconfig-lsp, checkmake
  *Proof:* each builds in a clean Arch container and pacman -Si NAME answers from [grenudi]
- **rust-ide-retire-nix-install** (in-progress) - Retire the nix install on Arch: remove the gc root and its links, the pin-move timer; the flake goes unless a non-Arch host is named
  *Proof:* on the lab: none of the install app's links remain and rust-ide-zed resolves to /usr/bin
- **rust-ide-arch-package** (done) - rust-ide-one as an Arch package: packaging/arch/PKGBUILD, .SRCINFO, conveyor.toml, the table's arch names, settings composed into /usr/share
  *Proof:* arch-package-declares-its-needs
  *Waits on:* rust-ide-arch-missing-pieces

*Proof `arch-package-declares-its-needs`* (failing, grenudi/rust-ide-one tests/arch_package.rs): Every server and lint of the language table names its Arch package, the package's .SRCINFO depends on each, and conveyor.toml builds packaging/arch/PKGBUILD

## The author's words

- 2026-12-07T06:24:54+01:00: is our rust-ide-one packaged right for arch ? the right way like lighthouse have discovered. properly describing and propagating all dependencies , initiating and uninitiating with .d and so on. can our agents consult with eachother on how best to do it ? maybe it makes sense to make another repo for distributing it as arch package ? and to consider making a repo for package distribution under my name grenudi/arch-repository or something (suggest more fitting name if there is any) , where a package will be properly prepared in respective project git and then arch-repository takes them , signs, serves , would it be the right way ? and do we need it ? and why do we use nix in it at all instead of working with arch packages properly ? also what about these "crates that put system libraries in Cargo.toml (system-deps), and the cargo tools that make distro packages (cargo-deb, cargo-aur, cargo-dist);" i havent seen them regarded in research (i may have missed it) . maybe we should first consider using that as packaging system, or what is that ? can it replace pacman/nix and alike ? i think it all needs a little research crack
- 2026-12-07T07:27:00+01:00: Build it now

*Research behind it: `arch-package-how-it-stands` (`tad q row --id ID`).*

