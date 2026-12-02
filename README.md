---
what: one composed Rust IDE for people and agents - Zed (through our rhizcut), rust-analyzer and the bridges, declared once
kept by: rust-ide-one-builder (another session sends it the change)
records in: this repository's tad base (data/, through ikb)
branches: ROLE/WHAT, one change each, deleted when it lands; main the only lasting one
---

# rust-ide-one

One Rust IDE that agents and people both use: the editor, the language server underneath and the bridges an
agent works through, composed and declared in one place, so what an agent sees and what a person sees cannot
drift. The decisions that shaped it, with what was rejected, its research, its backlog and the author's words
that led to them are this repository's tad base; ask it (`tad q about`), never read `data/`.

## Map

- `data/` - the base: one JSON object per line per table, the source of every record
- `records/` - the named records `ikb` writes through, one SQL file each
- `queries/` - the named queries `tad q` answers, one SQL file each
- `docs/` - the pages rendered from `data/` by `tad render`; never edited by hand
- `bin/` - idealkb's generic tools for a base (`install-tad.sh`, `install-ikb.sh`, `check-licences.sh`)
- `LICENSE`, `REUSE.toml` - 0BSD for everything written here; what comes from Zed stays GPL/AGPL in grenudi/zed

Never at the top: worktrees, build output, logs or notes - they live in the worktree home, `$AGENT_BUILD` and
the research folders.
