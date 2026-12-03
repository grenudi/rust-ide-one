-- What makes rust-ide-one a proper IDE, as one document in Markdown, every line made from the rows: plain words first
-- (plain, about features), the features table at a glance with Visual Studio for C# as the reference, then each
-- area's rows folded, the languages, and the five questions the author asked (schemas, scale, fonts, languages, agents)
-- with the decisions proposed and the work that carries them. One row per block, in order; the document is the md column:
--   tad q features-doc --format json | jq -r '.[].md' > FEATURES.md
WITH
nl AS (SELECT chr(10) AS n),
ar AS (SELECT * FROM (VALUES ('navigation', 1, 'Finding your way'), ('editing', 2, 'Writing'), ('refactoring', 3, 'Changing safely'),
        ('diagnostics', 4, 'Seeing mistakes'), ('running', 5, 'Running and finding out'), ('project', 6, 'The project'),
        ('config', 7, 'Configuration files'), ('search', 8, 'Searching'), ('vcs', 9, 'Version control'), ('display', 10, 'The screen'),
        ('agents', 11, 'Agents'), ('language', 12, 'Languages')) a(id, pos, name)),
st AS (SELECT * FROM (VALUES ('have', 1, 'have'), ('partial', 2, 'partial'), ('gap', 3, 'GAP'), ('later', 4, 'later'), ('not-known', 5, 'not known yet'),
        ('not-wanted', 6, 'not wanted')) s(id, pos, mark)),
f AS (SELECT f.*, a.pos AS apos, a.name AS aname, s.pos AS spos, s.mark FROM features f JOIN ar a ON a.id = f.area JOIN st s ON s.id = f.status),
dec AS (SELECT * FROM decisions WHERE about IN ('ide-features', 'ide-schemas', 'ide-scale', 'ide-fonts', 'ide-languages', 'ide-agents-use')
          AND id NOT IN (SELECT supersedes FROM decisions WHERE supersedes IS NOT NULL)),
work AS (SELECT b.*, row_number() OVER (ORDER BY (b.blocked_by IS NOT NULL), b.id) AS pos FROM backlog b
          WHERE b.status IN ('open', 'in-progress') AND b.about IN ('ide-features', 'ide-schemas', 'ide-scale', 'ide-fonts', 'ide-languages', 'ide-agents-use')),
blocks AS (
SELECT 0 AS ord, '# rust-ide-one: what makes it a proper IDE' || n || n
    || '*For the author''s review; nothing here is built. Every line is made from the rows of this repository''s knowledge base by one named query (`tad q features-doc`); to change the document, change the rows. Visual Studio for C# is the reference.*' || n || n
    || '**In short.** ' || (SELECT says FROM plain WHERE about = 'features' AND aspect = 'summary') || n || n
    || '*For example.* ' || (SELECT says FROM plain WHERE about = 'features' AND aspect = 'example') || n || n
    || '**For the review.** ' || (SELECT says FROM plain WHERE about = 'features' AND aspect = 'review') || n AS md FROM nl
-- 1: the count
UNION ALL SELECT 1, '## Where it stands' || n || n
    || '| Status | How many | What it means |' || n || '|---|---|---|' || n
    || (SELECT string_agg('| ' || s.mark || ' | ' || (SELECT count(*) FROM features x WHERE x.status = s.id) || ' | '
          || CASE s.id WHEN 'have' THEN 'works, for the author and as far as it matters for agents' WHEN 'partial' THEN 'works for some of the people or kinds of file; the gap is named'
              WHEN 'gap' THEN 'missing; an owner and an item exist' WHEN 'later' THEN 'wanted, after the gaps' WHEN 'not-known' THEN 'not looked at yet - the work is to look'
              ELSE 'does not apply to Rust or to our files' END || ' |', chr(10) ORDER BY s.pos) FROM st s) || n FROM nl
-- 2: the table at a glance
UNION ALL SELECT 2, '## The features at a glance' || n || n
    || '| Area | Feature | Stands | Who closes the gap | Item |' || n || '|---|---|---|---|---|' || n
    || (SELECT string_agg('| ' || aname || ' | ' || name || ' | ' || mark || ' | ' || CASE WHEN status IN ('have', 'not-wanted') THEN '-' ELSE replace(owner, '|', '/') END
          || ' | ' || coalesce('`' || backlog || '`', '-') || ' |', chr(10) ORDER BY apos, spos, id) FROM f) || n FROM nl
-- 3..: each area folded
UNION ALL SELECT 3 + a.pos / 100.0, '### ' || a.name || n || n
    || (SELECT string_agg('<details><summary><b>' || f.name || '</b> - ' || f.mark || '</summary>' || n || n
         || '- *Visual Studio:* ' || f.vs || n || '- *The language''s server:* ' || f.server || n || '- *Zed today:* ' || f.zed || n || '- *Agents:* ' || f.agents || n
         || '- *Gap:* ' || f.gap || n || '- *Owner:* ' || f.owner || coalesce('; item `' || f.backlog || '`', '') || n || '- *Looked at:* ' || f.day::VARCHAR || n || n || '</details>' || n, chr(10) ORDER BY f.spos, f.id)
        FROM f WHERE f.area = a.id) || n
    FROM ar a, nl WHERE a.id <> 'language' AND EXISTS (SELECT 1 FROM features x WHERE x.area = a.id)
-- 4: the five questions
UNION ALL SELECT 4 + v.o / 100.0, '## ' || v.title || n || n
    || (SELECT says FROM plain WHERE about = 'features' AND aspect = v.aspect) || n || n
    || coalesce((SELECT string_agg('**' || d.brief || '** (`' || d.id || '`)' || n || n || '<details><summary>the decision, why, and what was rejected</summary>' || n || n
        || replace(d.decision, chr(10), n || n) || n || n || '*Why.* ' || d.why || n || n
        || coalesce('*Rejected.* ' || replace(d.rejected, chr(10), n || n) || n || n, '') || '</details>' || n, chr(10) ORDER BY d.id) FROM dec d WHERE d.about = v.subject), '') || n
    FROM (VALUES (1, 'TOML and schemas', 'schemas', 'ide-schemas'), (2, 'Scale', 'scale', 'ide-scale'), (3, 'Fonts', 'fonts', 'ide-fonts'),
          (4, 'The languages we use', 'languages', 'ide-languages'), (5, 'Does every agent use the IDE?', 'agents', 'ide-agents-use')) v(o, title, aspect, subject), nl
-- 4.6: agents inside Zed
UNION ALL SELECT 4.6, '### Agents inside Zed: the two topics' || n || n || (SELECT says FROM plain WHERE about = 'features' AND aspect = 'topics') || n FROM nl
-- 5: the languages
UNION ALL SELECT 4.9, '### The languages, one by one' || n || n
    || '| Language | Stands | Best free server | In Zed today | Gap |' || n || '|---|---|---|---|---|' || n
    || (SELECT string_agg('| ' || replace(name, '|', '/') || ' | ' || mark || ' | ' || replace(server, '|', '/') || ' | ' || replace(zed, '|', '/') || ' | ' || replace(gap, '|', '/') || ' |', chr(10) ORDER BY spos, id)
         FROM f WHERE area = 'language') || n FROM nl
-- 6: the work
UNION ALL SELECT 6, '## The work, first the ones nothing waits on' || n || n
    || (SELECT string_agg(pos::VARCHAR || '. **`' || id || '`** - ' || title || coalesce(n || '   *Proof:* ' || proof, '') || coalesce(n || '   *Waits on:* ' || blocked_by, '')
          || coalesce(n || '   *Waits for:* ' || waits, '') || CASE WHEN witness IS NOT NULL THEN n || '   *Witness:* the author must see it' ELSE '' END, chr(10) ORDER BY pos) FROM work) || n FROM nl
-- 7: sources
UNION ALL SELECT 7, '## Sources and research' || n || n
    || (SELECT string_agg('- `' || r.id || '` - ' || r.brief, chr(10) ORDER BY r.id) FROM research r WHERE r.about IN ('ide-features', 'ide-schemas', 'ide-scale', 'ide-fonts', 'ide-languages', 'ide-agents-use')) || n || n
    || (SELECT string_agg('- [' || title || '](' || url || ')', chr(10) ORDER BY id) FROM sources WHERE id IN
          ('zed-linux-docs', 'zed-default-settings', 'zed-fonts-readme', 'zed-toml-docs', 'zed-yaml-docs', 'zed-markdown-docs', 'zed-makefile-docs', 'tombi-json-schema', 'taplo-directives',
           'zed-agent-panel-docs', 'fonts-comparison-favtutor', 'fonts-list-dracula', 'lilex', 'osfact-readme', 'kmscon-scale-design', 'zed-cli-help', 'zed-external-agents', 'acp-pr-2154-lsp-proxy')) || n FROM nl
)
SELECT ord, md FROM blocks WHERE md IS NOT NULL ORDER BY ord
