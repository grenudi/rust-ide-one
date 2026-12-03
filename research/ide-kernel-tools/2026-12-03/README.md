# The kernel toolset for agents and the IDE: what was read and measured (2026-12-03)

The material behind research `kernel-tools-how-they-are-used` and `kernel-checks-measured`. Nobody reads it unless the
finding is questioned. Everything below was read from the kernel tree at v7.3 (the walleye lane's base,
`~/Projects/linux-phone-oco/linux`, `git show v7.3:PATH`, nothing in the tree changed) or from the pinned nixpkgs of
lab-tools (c56a87d8, nixos-26.05, `nix-instantiate --eval`), or measured with the scripts copied out of v7.3 into a
scratch folder.

## Languages of the kernel's own tools (v7.3, first line of each file)

| script | what it is | language |
|---|---|---|
| scripts/checkpatch.pl, scripts/get_maintainer.pl, scripts/checkstack.pl, scripts/headerdep.pl | style check of a patch or file; who to send to | Perl |
| scripts/coccicheck | the front end of `make coccicheck` | bash |
| scripts/tags.sh | `make tags cscope gtags` | bash |
| scripts/clang-tools/gen_compile_commands.py (`make compile_commands.json` runs it) | the compilation database | Python |
| scripts/checkkconfigsymbols.py, scripts/spdxcheck.py | Kconfig symbol and SPDX checks | Python |
| scripts/kernel-doc -> tools/docs/kernel-doc | kernel-doc comments; `make W=1` runs it (scripts/Makefile.build: `cmd_checkdoc = ... $(PYTHON3) $(KERNELDOC) -none`) | Python |
| dt-schema (dtbs_check, dt_binding_check) | binding schemas | Python (alpine `py3-dt-schema` in lab-tools' container; nixpkgs `dt-schema` 2026.04) |
| scripts/coccinelle/**.cocci | 76 semantic patches; 73 hold `script:python` (their report and org messages) | SmPL with Python scripting; spatch itself is OCaml, nixpkgs builds it with pyml |
| sparse (`make C=1`), smatch | C checkers | C |
| b4 | patch series: prep, send, am, shazam | Python (distro package; the ideal-agent guard lets it through, blocks sending) |

## What the kernel's own documents say (v7.3)

- `Documentation/process/coding-assistants.rst`: an AI agent MUST NOT add Signed-off-by; contributions carry
  `Assisted-by: LLM [TOOL1] [TOOL2]` naming the analysis tools used ("coccinelle, sparse, smatch, clang-tidy"; not git,
  gcc, make, editors); a bug fix must build, pass checkpatch.pl, name recipients with scripts/get_maintainer.pl, say
  what could not be done, "and the assistant must never send anything itself". `generated-content.rst`: a
  `checkpatch.pl --fix` fix is in scope of the disclosure; reformatting by clang-format is not.
- `Documentation/process/maintainer-soc-clean-dts.rst`: no change to an SoC platform's DTS may introduce new
  `make dtbs_check W=1` warnings (Qualcomm DTS, so walleye's board file, is under this).
- `Documentation/dev-tools/coccinelle.rst`: `make coccicheck MODE=patch|report|context|org`, `COCCI=file.cocci`,
  `M=dir`, `C=1 CHECK=scripts/coccicheck` per file; `.cocciconfig` in the tree root (`--timeout 200`, `--use-gitgrep`).
- `scripts/Makefile.build`: sparse runs as `$(CHECK) $(CHECKFLAGS) $(c_flags) $<`, with the arch's CHECKFLAGS
  (arm64: `-D__aarch64__` ...): a check on the same flags as the compile. The tree has a `.clang-format`, no `.clang-tidy`.
- b4 (https://b4.docs.kernel.org/en/latest/contributor/prep.html): `b4 prep --check` runs
  `./scripts/checkpatch.pl --terse --no-summary --mailback --showfile` per patch, replaceable by the config key
  `b4.prep-perpatch-check-cmd`; `b4 prep --auto-to-cc` runs get_maintainer.pl; `b4 send` sends.

## Measured here (scratch folder, the v7.3 checkpatch.pl, perl of this machine, `--no-tree`)

1. The output is one line per finding, `FILE:LINE: LEVEL:TYPE: message` with `--terse --show-types` (and `--showfile`),
   exit status 1 when anything is found: a compiler-style line, the same shape clangd, gcc, clang, sparse and smatch print.
2. On the working tree's diff - `git diff HEAD -- f.c | perl checkpatch.pl --no-tree --terse --showfile --show-types -` -
   it reports only the lines the change added and with their line numbers in the new file: a file with an old style
   problem on line 6 and a new function with two on lines 11 and 12 gave findings on 11 and 12 only. Run as
   `-f f.c` it judges the whole file (what a legacy file will always fail).
3. Without `--showfile` a diff read from standard input reports `-:N` (a position in the patch), so the flag is required.

## Not known yet (each is a backlog step's first job)

- Whether sparse 0.6.4 runs on the walleye tree's `LLVM=1` flags without drowning in unknown-option noise; whether
  `make C=2 file.o` checks without rebuilding.
- clangd's full-tree memory (item rust-ide-clangd-full-tree-memory).
- How the composition ships a Zed extension of its own (extensions are installed by id; row 727 of DESIGN.md).
- Whether a Zed task can be declared in the composition at all: a global tasks.json is the author's file, a language
  extension may ship tasks only for languages it defines (zed-industries/zed discussion 64026, formerly issue 64012).
