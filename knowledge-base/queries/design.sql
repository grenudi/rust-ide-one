-- The composition's design as one document, in Markdown, every line and diagram made from the rows: plain words
-- first (plain, about design), then the composition drawn from links, the decisions, what holds and what changed
-- from the first draft (changes), each part's answers (parts, answers, links), the limits and lifetimes (limits),
-- the proofs (proofs), where the research is thin (questions), the build in order (backlog) and the sources.
-- One row per block, in order; the document is the md column, top to bottom (tad cannot write a page from a query
-- yet - one-research's backlog tad-renders-a-document-from-a-query):
--   tad q design --format json | jq -r '.[].md' > DESIGN.md
WITH
nl AS (SELECT chr(10) AS n),
qs AS (SELECT * FROM (VALUES ('which', 1, 'Which one are you?'), ('what', 2, 'What are you?'), ('where', 3, 'Where are you?'),
        ('whose', 4, 'Who answers for you?'), ('ask', 5, 'How do I ask you?'), ('whence', 6, 'Where did you come from?'),
        ('why', 7, 'Why are you here?'), ('touch', 8, 'What do you touch?'), ('until', 9, 'Are you still true, and who ends you?'),
        ('may', 10, 'Who may change you?'), ('proof', 11, 'How do we know?')) q(id, pos, name)),
-- the form of an answer, as a mark a reader can scan in the grid
marks AS (SELECT * FROM (VALUES ('asked', 'asked', 'asked of its owner in a declared shape'), ('declared', 'declared', 'written once as data its owner reads'),
        ('text', 'text', 'only as text to read or parse'), ('nobody', 'NOBODY', 'nobody answers'), ('unknown', '?', 'not known yet')) m(form, mark, means)),
p AS (SELECT * FROM parts),
-- what a part touches, read from links (the answer to "what do you touch")
touch AS (SELECT l.part, string_agg(l.how || ' ' || t.name, '; ' ORDER BY t.pos) AS says
            FROM links l JOIN parts t ON t.id = l.touches GROUP BY l.part),
touched AS (SELECT l.touches AS part, string_agg(f.name || ' ' || l.how, '; ' ORDER BY f.pos) AS says
              FROM links l JOIN parts f ON f.id = l.part GROUP BY l.touches),
-- the stage, for a reader
stg AS (SELECT * FROM (VALUES ('source', 'what is written'), ('lock', 'the pin'), ('build', 'what was built'), ('installed', 'in place on the machine'),
        ('running', 'the live process'), ('session', 'an agent''s session'), ('none', '-')) s(id, says)),
-- every part against every question: the cell's mark for the grid, and its line for the part's own table
cells AS (
    SELECT p.id AS part, p.pos AS ppos, q.pos AS qpos, q.id AS qid, CASE WHEN a.checked = 'designed' THEN '*' || m.mark || '*' ELSE coalesce(m.mark, '?') END AS mark,
           '| ' || q.name || ' | ' || replace(CASE WHEN q.id = 'touch' THEN coalesce('It ' || t.says || '.', '-') || coalesce(' Touched by: ' || td.says || '.', '')
                ELSE coalesce(a.answer, 'not known yet') END, '|', '/')
            || ' | ' || CASE WHEN q.id = 'touch' THEN 'links' ELSE coalesce(a.form, 'unknown') END
            || ' | ' || CASE WHEN q.id = 'touch' THEN '-' ELSE coalesce(s.says, '-') END
            || ' | ' || CASE WHEN a.checked IS NULL THEN '-' ELSE a.checked || ' ' || a.day::VARCHAR || coalesce(' (' || a.source || ')', '') END || ' |' AS line
      FROM parts p CROSS JOIN qs q
      LEFT JOIN answers a ON a.part = p.id AND a.question = q.id
      LEFT JOIN marks m ON m.form = a.form
      LEFT JOIN stg s ON s.id = a.stage
      LEFT JOIN touch t ON t.part = p.id
      LEFT JOIN touched td ON td.part = p.id),
gridrow AS (SELECT part, ppos, string_agg(mark, ' | ' ORDER BY qpos) FILTER (WHERE qid <> 'touch') AS marks,
                   string_agg(line, chr(10) ORDER BY qpos) AS lines FROM cells GROUP BY part, ppos),
dec AS (SELECT * FROM decisions WHERE date >= DATE '2026-12-03' AND id <> '2026-12-03-the-composition-design' AND about NOT LIKE 'ide-%'
          AND id NOT IN (SELECT supersedes FROM decisions WHERE supersedes IS NOT NULL)),
openwork AS (SELECT b.*, row_number() OVER (ORDER BY coalesce(b.rank, 999), b.opened, b.id) AS pos FROM backlog b
              WHERE b.status IN ('open', 'in-progress') AND b.about IN ('composition', 'agent-bridge', 'language-server', 'editor')),
blocks AS (
-- 0: the opening
SELECT 0 AS ord, '# rust-ide-one: the design' || n || n
    || '*For the author''s review; nothing is built from it yet. Every line below is made from the rows of this repository''s knowledge base by one named query (`tad q design`); to change the document, change the rows.*' || n || n
    || '**In short.** ' || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'summary') || n || n
    || '**The world before our case.** ' || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'world') || n || n
    || '**Our case.** ' || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'problem') || n || n
    || '*For example.* ' || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'example') || n AS md FROM nl
-- 1: the composition, drawn from links
UNION ALL SELECT 1, '## The composition at a glance' || n || n
    || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'glance') || n || n
    || '```mermaid' || n || 'flowchart LR' || n
    || (SELECT string_agg('  ' || replace(id, '-', '_') || CASE nature WHEN 'actor' THEN '(("' || name || '"))' WHEN 'place' THEN '[("' || name || '")]'
            WHEN 'runs' THEN '(["' || name || '"])' ELSE '["' || name || '"]' END, chr(10) ORDER BY pos) FROM p) || n
    || (SELECT string_agg('  ' || replace(part, '-', '_') || ' -- "' || how || '" --> ' || replace(touches, '-', '_'), chr(10) ORDER BY part, touches) FROM links) || n
    || '```' || n || n
    || '*Round: a person or an agent. Rounded: a running process. Cylinder: a place. Box: a thing at rest or arriving.*' || n FROM nl
-- 2: the decisions
UNION ALL SELECT 2, '## The decisions' || n || n
    || (SELECT string_agg('**' || brief || '** (`' || id || '`)' || n || n
        || '<details><summary>the decision, why, and what was rejected</summary>' || n || n
        || replace(decision, chr(10), n || n) || n || n || '*Why.* ' || why || n || n
        || coalesce('*Rejected.* ' || replace(rejected, chr(10), n || n) || n || n, '') || '</details>' || n, chr(10) ORDER BY id) FROM dec) FROM nl
-- 3: what held and what changed
UNION ALL SELECT 3, '## What holds and what changes from the first draft' || n || n
    || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'changes') || n || n
    || '| | Moved by | The first draft | Now |' || n || '|---|---|---|---|' || n
    || (SELECT string_agg('| ' || verdict || ' | ' || way || ' | ' || replace(CASE WHEN draft = '' THEN '-' ELSE draft END, '|', '/') || ' | ' || replace(now, '|', '/') || ' |', chr(10) ORDER BY pos) FROM changes) || n FROM nl
-- 4: the grid, then each part
UNION ALL SELECT 4, '## Each part, and what it answers' || n || n
    || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'grid') || n || n
    || '| Part | ' || (SELECT string_agg(id, ' | ' ORDER BY pos) FROM qs WHERE id <> 'touch') || ' |' || n
    || '|---|' || (SELECT string_agg('---', '|') FROM qs WHERE id <> 'touch') || '|' || n
    || (SELECT string_agg('| ' || p.name || ' | ' || g.marks || ' |', chr(10) ORDER BY p.pos) FROM p JOIN gridrow g ON g.part = p.id) || n || n
    || '*' || (SELECT string_agg(mark || ': ' || means, '. ') FROM marks) || '.*' || n FROM nl
UNION ALL SELECT 5 + p.pos / 100.0, '### ' || p.name || n || n || p.what || n || n
    || '<details><summary>its answers</summary>' || n || n
    || '| Question | Answer | Form | Stage | Checked |' || n || '|---|---|---|---|---|' || n
    || g.lines || n || n
    || '</details>' || n FROM p JOIN gridrow g ON g.part = p.id, nl
-- 6: limits and lifetimes
UNION ALL SELECT 6, '## Limits and lifetimes' || n || n
    || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'limits') || n || n
    || '| What is finite | Part | Owner | Ends | Measured by | Known |' || n || '|---|---|---|---|---|---|' || n
    || (SELECT string_agg('| ' || l.finite || ' | ' || p.name || ' | ' || l.owner || ' | ' || l.ends || ' | ' || l.measure || ' | '
            || coalesce(l.known || ' (' || l.day::VARCHAR || ', ' || l.source || ')', 'not known yet') || ' |', chr(10) ORDER BY p.pos, l.id)
         FROM limits l JOIN parts p ON p.id = l.part) || n FROM nl
-- 7: proofs
UNION ALL SELECT 7, '## The proofs' || n || n
    || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'proofs') || n || n
    || '| Proof | It shows | Asks | Lives in | Stands | Proves done |' || n || '|---|---|---|---|---|---|' || n
    || (SELECT string_agg('| `' || pr.id || '` | ' || pr.proves || ' | ' || s.says || ' | ' || pr.lives || ' | ' || pr.state || ' (' || pr.day::VARCHAR || ') | '
            || coalesce('`' || pr.backlog || '`', '-') || ' |', chr(10) ORDER BY p.pos, pr.id)
         FROM proofs pr JOIN parts p ON p.id = pr.part JOIN stg s ON s.id = pr.stage) || n FROM nl
-- 8: where it is thin
UNION ALL SELECT 8, '## Where the research is thin' || n || n
    || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'thin') || n || n
    || (SELECT string_agg('### ' || CASE f WHEN 'author' THEN 'For the author to decide' WHEN 'build' THEN 'For the build to measure first' ELSE 'For research to read' END || n || n
            || (SELECT string_agg('- **' || q.asks || '** ' || q.settle || ' (`' || q.id || '`)', chr(10) ORDER BY q.opened, q.id) FROM questions q WHERE q."for" = f AND q.state = 'open' AND q.about NOT LIKE 'ide-%'), chr(10) || chr(10) ORDER BY o)
         FROM (VALUES ('author', 1), ('build', 2), ('research', 3)) v(f, o) WHERE EXISTS (SELECT 1 FROM questions q WHERE q."for" = f AND q.state = 'open' AND q.about NOT LIKE 'ide-%')) || n FROM nl
-- 9: the build in order
UNION ALL SELECT 9, '## The build, in order' || n || n
    || (SELECT says FROM plain WHERE about = 'design' AND aspect = 'build') || n || n
    || '```mermaid' || n || 'flowchart TD' || n
    || (SELECT string_agg('  ' || replace(id, '-', '_') || '["' || id || '"]', chr(10) ORDER BY pos) FROM openwork) || n
    || coalesce((SELECT string_agg('  ' || replace(trim(b), '-', '_') || ' --> ' || replace(o.id, '-', '_'), chr(10))
         FROM openwork o, unnest(string_split(o.blocked_by, ',')) u(b) WHERE o.blocked_by IS NOT NULL AND trim(b) IN (SELECT id FROM openwork)), '') || n
    || '```' || n || n
    || (SELECT string_agg(pos::VARCHAR || '. **' || id || '** - ' || title || coalesce(n || '   *Proof:* ' || proof, '') || coalesce(n || '   *Waits on:* ' || blocked_by, ''), chr(10) ORDER BY pos) FROM openwork) || n FROM nl
-- 10: sources
UNION ALL SELECT 10, '## Sources' || n || n
    || (SELECT string_agg('- [' || title || '](' || url || ')', chr(10) ORDER BY id) FROM sources) || n || n
    || '*Research rows behind this design: ' || (SELECT string_agg('`' || id || '`', ', ' ORDER BY date, id) FROM research
        WHERE about NOT LIKE 'ide-%' AND id NOT IN (SELECT supersedes FROM research WHERE supersedes IS NOT NULL)) || ' (`tad q row --id ID`).*' || n FROM nl
)
SELECT ord, md FROM blocks WHERE md IS NOT NULL ORDER BY ord
