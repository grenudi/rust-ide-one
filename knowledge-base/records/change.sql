-- One point of the first draft (decision 2026-12-03-the-composition-design) and what the design says now (replaced).
-- --id        string   a-short-name
-- --pos       integer  its place in the order told
-- --verdict   string   kept | changed | added | dropped
-- --way       string   one-owner | declared-shape | from-the-thing | state-is-a-record | limits-owned | age-and-source | place-declared | eleven-questions | none
-- --draft     string   what the draft said (- for a point it did not have)
-- --now       string   what the design says now
-- --decision  string?  the decision that says it now (its id)
DELETE FROM changes WHERE id = $id;
INSERT INTO changes (id, pos, verdict, way, draft, now, decision) VALUES ($id, $pos, $verdict, $way, $draft, $now, $decision);
