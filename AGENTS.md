# AGENTS.md - rust-ide-one

**Owner**: `rust-ide-one-builder` - the role that keeps this repository, whichever session holds it (signing as
`rust-ide-one-builder.RUN`), its session titled `b-rio-o--builder--rust-ide-one--owner` (decision
2026-12-09-one-lasting-owner-per-project); another session sends it the change and does not land here itself.

One composed Rust IDE for people and agents: Zed (through our rhizcut), rust-analyzer and the bridges, declared
once. Its tad knowledge base is in `knowledge-base/` - each part, the decisions that shaped it (with what was
rejected), its research, its backlog, and the author's words that led to them; how to ask it and record in it:
[knowledge-base/AGENTS.md](knowledge-base/AGENTS.md) (tad and ikb find it from anywhere here). Setup once: `make setup`.
Record with `ikb`, then `make verify`; land with `land`.

