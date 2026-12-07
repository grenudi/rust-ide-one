-- rust-ide-one as an Arch package (subject arch-package) as one document, in Markdown, every line made from the rows:
-- plain words (plain, about arch-package), the diagram, the decisions with what was rejected, the work in order, the
-- proof and the author's words. One row per block; the document is the md column, top to bottom:
--   tad q arch-doc --format json | jq -r '.[].md' > ARCH.md
WITH
nl AS (SELECT chr(10) AS n),
pl AS (SELECT aspect, says FROM plain WHERE about = 'arch-package'),
blocks AS (
SELECT 0 AS ord, '# rust-ide-one as an Arch package' || n || n
    || '*Every line below is made from the rows of this repository''s knowledge base by one named query (`tad q arch-doc`); to change the document, change the rows.*' || n || n
    || '**In short.** ' || (SELECT says FROM pl WHERE aspect = 'summary') || n AS md FROM nl
UNION ALL SELECT 1, '## From a project to pacman' || n || n || (SELECT says FROM pl WHERE aspect = 'diagram') || n FROM nl
UNION ALL SELECT 2, '## Why nix, and why no longer' || n || n || (SELECT says FROM pl WHERE aspect = 'why-nix') || n FROM nl
UNION ALL SELECT 3, '## The cargo packaging tools' || n || n || (SELECT says FROM pl WHERE aspect = 'cargo-tools') || n FROM nl
UNION ALL SELECT 4, '## One repository for every package' || n || n || (SELECT says FROM pl WHERE aspect = 'repository') || n FROM nl
UNION ALL SELECT 5, '## The decisions' || n || n
    || (SELECT string_agg('**' || brief || '** (`' || id || '`)' || n || n
        || '<details><summary>the decision, why, and what was rejected</summary>' || n || n
        || replace(decision, chr(10), n || n) || n || n || '*Why.* ' || why || n || n
        || coalesce('*Rejected.* ' || rejected || n || n, '') || '</details>' || n, chr(10) ORDER BY id)
        FROM decisions WHERE about = 'arch-package') FROM nl
UNION ALL SELECT 6, '## The work, in order' || n || n
    || (SELECT string_agg('- **' || id || '** (' || status || ') - ' || title || coalesce(n || '  *Proof:* ' || proof, '')
            || coalesce(n || '  *Waits on:* ' || blocked_by, ''), chr(10) ORDER BY coalesce(blocked_by, ''), opened, id)
        FROM backlog WHERE about = 'arch-package') || n || n
    || (SELECT string_agg('*Proof `' || id || '`* (' || state || ', ' || lives || '): ' || proves, chr(10) ORDER BY id)
        FROM proofs WHERE backlog IN (SELECT id FROM backlog WHERE about = 'arch-package')) || n FROM nl
UNION ALL SELECT 7, '## The author''s words' || n || n
    || (SELECT string_agg('- ' || t."at"::VARCHAR || ': ' || t."text", chr(10) ORDER BY t."at") FROM turns t WHERE t.about = 'arch-package') || n || n
    || '*Research behind it: ' || (SELECT string_agg('`' || id || '`', ', ' ORDER BY id) FROM research WHERE about = 'arch-package') || ' (`tad q row --id ID`).*' || n FROM nl
)
SELECT ord, md FROM blocks WHERE md IS NOT NULL ORDER BY ord
