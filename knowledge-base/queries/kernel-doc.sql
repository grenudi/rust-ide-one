-- The kernel toolset for agents and the IDE (subject ide-kernel-tools) as one document, in Markdown, every line made
-- from the rows: plain words first (plain, about ide-kernel-tools), then where each tool goes (features), the
-- decisions, the open questions, the work in order (backlog) and the author's words. One row per block:
--   tad q kernel-doc --format json | jq -r '.[].md' > KERNEL.md
WITH RECURSIVE
nl AS (SELECT chr(10) AS n),
pl AS (SELECT aspect, says FROM plain WHERE about = 'ide-kernel-tools'),
open_b AS (SELECT * FROM backlog WHERE status IN ('open', 'in-progress')),
edge AS (SELECT o.id, trim(u.b) AS dep FROM open_b o, unnest(string_split(o.blocked_by, ',')) u(b)
          WHERE o.blocked_by IS NOT NULL AND trim(u.b) IN (SELECT id FROM open_b)),
depth AS (SELECT id, 0 AS d FROM open_b
          UNION ALL SELECT e.id, depth.d + 1 FROM edge e JOIN depth ON depth.id = e.dep WHERE depth.d < 20),
work AS (SELECT b.*, row_number() OVER (ORDER BY m.d, b.opened, b.id) AS pos FROM backlog b
          JOIN (SELECT id, max(d) AS d FROM depth GROUP BY id) m ON m.id = b.id
          WHERE b.about = 'ide-kernel-tools' AND b.status IN ('open', 'in-progress')),
kf AS (SELECT * FROM features WHERE id = 'lang-c-kernel' OR id LIKE 'kernel-%'),
blocks AS (
SELECT 0 AS ord, '# The kernel toolset for agents and the IDE' || n || n
    || '*For the author''s review; nothing here is built. Every line below is made from the rows of this repository''s knowledge base by one named query (`tad q kernel-doc`); to change the document, change the rows.*' || n || n
    || '**In short.** ' || (SELECT says FROM pl WHERE aspect = 'summary') || n || n
    || '**How the world works.** ' || (SELECT says FROM pl WHERE aspect = 'world') || n || n
    || '**Where we are.** ' || (SELECT says FROM pl WHERE aspect = 'problem') || n || n
    || '*For example.* ' || (SELECT says FROM pl WHERE aspect = 'example') || n AS md FROM nl
UNION ALL SELECT 1, '## Where each tool goes' || n || n || (SELECT says FROM pl WHERE aspect = 'where') || n || n
    || '| Tool | Stands | Who closes the gap | Item |' || n || '|---|---|---|---|' || n
    || (SELECT string_agg('| ' || name || ' | ' || status || ' | ' || owner || ' | ' || coalesce('`' || backlog || '`', '-') || ' |', chr(10) ORDER BY id) FROM kf) || n FROM nl
UNION ALL SELECT 2, '## One pack, one keyhole, and its name' || n || n
    || '**The pack.** ' || (SELECT says FROM pl WHERE aspect = 'pack') || n || n
    || '**Its name.** ' || (SELECT says FROM pl WHERE aspect = 'name') || n || n
    || '**Skills shrink to pointers.** ' || (SELECT says FROM pl WHERE aspect = 'skills') || n || n
    || '**Trailers.** ' || (SELECT says FROM pl WHERE aspect = 'trailers') || n || n
    || '**Sashiko.** ' || (SELECT says FROM pl WHERE aspect = 'sashiko') || n FROM nl
UNION ALL SELECT 2+1, '## What each tool gives, and who gets it' || n || n
    || (SELECT string_agg('**' || name || '.** The tool: ' || server || '. In Zed: ' || zed || '. For agents: ' || agents || '. Gap: ' || gap || '.' || n, chr(10) ORDER BY id) FROM kf) FROM nl
UNION ALL SELECT 3+1, '## Python' || n || n || (SELECT says FROM pl WHERE aspect = 'python') || n FROM nl
UNION ALL SELECT 4+1, '## The decisions' || n || n
    || (SELECT string_agg('**' || brief || '** (`' || id || '`)' || n || n
        || '<details><summary>the decision, why, and what was rejected</summary>' || n || n
        || replace(decision, chr(10), n || n) || n || n || '*Why.* ' || why || n || n
        || coalesce('*Rejected.* ' || rejected || n || n, '') || '</details>' || n, chr(10) ORDER BY id)
        FROM decisions WHERE about = 'ide-kernel-tools') FROM nl
UNION ALL SELECT 5+1, '## Open questions' || n || n
    || (SELECT string_agg('### ' || CASE f WHEN 'author' THEN 'For the author to decide' WHEN 'build' THEN 'For the build to measure first' ELSE 'For research to read' END || n || n
            || (SELECT string_agg('- **' || q.asks || '** ' || q.settle || ' (`' || q.id || '`)', chr(10) ORDER BY q.opened, q.id)
                FROM questions q WHERE q."for" = f AND q.state = 'open' AND q.about = 'ide-kernel-tools'), chr(10) || chr(10) ORDER BY o)
        FROM (VALUES ('author', 1), ('build', 2), ('research', 3)) v(f, o)
        WHERE EXISTS (SELECT 1 FROM questions q WHERE q."for" = f AND q.state = 'open' AND q.about = 'ide-kernel-tools')) || n FROM nl
UNION ALL SELECT 6+1, '## The work, in order' || n || n || (SELECT says FROM pl WHERE aspect = 'order') || n || n
    || (SELECT string_agg(pos::VARCHAR || '. **' || id || '** - ' || title || coalesce(n || '   *Proof:* ' || proof, '')
            || coalesce(n || '   *Waits on:* ' || blocked_by, '') || coalesce(n || '   *Routed:* ' || waits, ''), chr(10) ORDER BY pos) FROM work) || n FROM nl
UNION ALL SELECT 7+1, '## For the review' || n || n || (SELECT says FROM pl WHERE aspect = 'review') || n || n
    || '## The author''s words' || n || n
    || (SELECT string_agg('- ' || t."at"::VARCHAR || ': ' || t."text", chr(10) ORDER BY t."at")
        FROM turns t WHERE t.about IN (SELECT id FROM decisions WHERE about = 'ide-kernel-tools')) || n || n
    || '*Research behind it: ' || (SELECT string_agg('`' || id || '`', ', ' ORDER BY id) FROM research WHERE about = 'ide-kernel-tools') || ' (`tad q row --id ID`); its material in `research/ide-kernel-tools/2026-12-03/`.*' || n FROM nl
)
SELECT ord, md FROM blocks WHERE md IS NOT NULL ORDER BY ord
