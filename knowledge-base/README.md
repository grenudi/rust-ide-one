# knowledge-base/ - rust-ide-one's tad base

The composed IDE's decisions, research, backlog and the author's turns, as tad (creation-guidelines/tad-engine) keeps
them. The root tad.toml names this folder, so tad and ikb find it from anywhere in the repository; the pin
(idealkb.toml) stays at the root. Ask it, never read data/: [AGENTS.md](AGENTS.md).

## Map

- `tables.toml` - the tables and the rules across them
- `data/` - the base: one JSON object per line per table, the source of every record
- `records/` - the named records `ikb` writes through, one SQL file each
- `queries/` - the named queries `tad q` answers, one SQL file each
- `docs/` - the pages rendered from `data/` by `tad render`; never edited by hand
- `bin/` - idealkb's generic tools for a base (`install-tad.sh`, `install-ikb.sh`, `check-licences.sh`)
- `research/` - research material, one folder per subject and date, named by its research row
