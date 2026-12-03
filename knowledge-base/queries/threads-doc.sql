-- The design of agents as threads in one Zed (subject ide-threads) as one document, in Markdown, every line made
-- from the rows: plain words first (plain, about ide-threads), then the decision, where each thing stands, the
-- open questions, the work in order (backlog) and the author's words. One row per block; the document is the md
-- column, top to bottom:
--   tad q threads-doc --format json | jq -r '.[].md' > THREADS.md
WITH RECURSIVE
nl AS (SELECT chr(10) AS n),
pl AS (SELECT aspect, says FROM plain WHERE about = 'ide-threads'),
-- each item's depth: 0 when it waits on nothing open, else one more than the deepest open item it waits on
open_b AS (SELECT * FROM backlog WHERE status IN ('open', 'in-progress')),
edge AS (SELECT o.id, trim(u.b) AS dep FROM open_b o, unnest(string_split(o.blocked_by, ',')) u(b)
          WHERE o.blocked_by IS NOT NULL AND trim(u.b) IN (SELECT id FROM open_b)),
depth AS (SELECT id, 0 AS d FROM open_b
          UNION ALL SELECT e.id, depth.d + 1 FROM edge e JOIN depth ON depth.id = e.dep WHERE depth.d < 20),
work AS (SELECT b.*, row_number() OVER (ORDER BY m.d, b.opened, b.id) AS pos FROM backlog b
          JOIN (SELECT id, max(d) AS d FROM depth GROUP BY id) m ON m.id = b.id
          WHERE b.about = 'ide-threads' AND b.status IN ('open', 'in-progress')),
blocks AS (
SELECT 0 AS ord, '# Agents as threads in one Zed: the design' || n || n
    || '*For the author''s review; nothing is built from it. Every line below is made from the rows of this repository''s knowledge base by one named query (`tad q threads-doc`); to change the document, change the rows.*' || n || n
    || '**In short.** ' || (SELECT says FROM pl WHERE aspect = 'summary') || n || n
    || '**The world before our case.** ' || (SELECT says FROM pl WHERE aspect = 'world') || n || n
    || '**Our case.** ' || (SELECT says FROM pl WHERE aspect = 'problem') || n || n
    || '*For example.* ' || (SELECT says FROM pl WHERE aspect = 'example') || n AS md FROM nl
UNION ALL SELECT 1, '## A warm Zed per project in focus' || n || n || (SELECT says FROM pl WHERE aspect = 'focus') || n FROM nl
UNION ALL SELECT 2, '## How coordinators start agents as threads' || n || n || (SELECT says FROM pl WHERE aspect = 'start') || n FROM nl
UNION ALL SELECT 3, '## What is lost or risky' || n || n || (SELECT says FROM pl WHERE aspect = 'lost') || n FROM nl
UNION ALL SELECT 4, '## The things it makes, and what each answers' || n || n || (SELECT says FROM pl WHERE aspect = 'things') || n FROM nl
UNION ALL SELECT 5, '## The decision' || n || n
    || (SELECT string_agg('**' || brief || '** (`' || id || '`)' || n || n
        || '<details><summary>the decision, why, and what was rejected</summary>' || n || n
        || replace(decision, chr(10), n || n) || n || n || '*Why.* ' || why || n || n
        || coalesce('*Rejected.* ' || rejected || n || n, '') || '</details>' || n, chr(10) ORDER BY id)
        FROM decisions WHERE about = 'ide-threads') FROM nl
UNION ALL SELECT 6, '## Open questions' || n || n
    || (SELECT string_agg('### ' || CASE f WHEN 'author' THEN 'For the author to decide' WHEN 'build' THEN 'For the build to measure first' ELSE 'For research to read' END || n || n
            || (SELECT string_agg('- **' || q.asks || '** ' || q.settle || ' (`' || q.id || '`)', chr(10) ORDER BY q.opened, q.id)
                FROM questions q WHERE q."for" = f AND q.state = 'open' AND q.about = 'ide-threads'), chr(10) || chr(10) ORDER BY o)
        FROM (VALUES ('author', 1), ('build', 2), ('research', 3)) v(f, o)
        WHERE EXISTS (SELECT 1 FROM questions q WHERE q."for" = f AND q.state = 'open' AND q.about = 'ide-threads')) || n FROM nl
UNION ALL SELECT 7, '## The work, in order' || n || n || (SELECT says FROM pl WHERE aspect = 'order') || n || n
    || (SELECT string_agg(pos::VARCHAR || '. **' || id || '** - ' || title || coalesce(n || '   *Proof:* ' || proof, '')
            || coalesce(n || '   *Waits on:* ' || blocked_by, ''), chr(10) ORDER BY pos) FROM work) || n FROM nl
UNION ALL SELECT 8, '## The author''s words' || n || n
    || (SELECT string_agg('- ' || t."at"::VARCHAR || ': ' || t."text", chr(10) ORDER BY t."at")
        FROM turns t WHERE t.about IN (SELECT id FROM decisions WHERE about = 'ide-threads')) || n || n
    || '*Research behind it: ' || (SELECT string_agg('`' || id || '`', ', ' ORDER BY id) FROM research WHERE about = 'ide-threads') || ' (`tad q row --id ID`).*' || n FROM nl
)
SELECT ord, md FROM blocks WHERE md IS NOT NULL ORDER BY ord
