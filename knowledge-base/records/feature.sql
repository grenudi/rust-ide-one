-- One feature of a proper IDE, or one language the composition's files need (replaced): the reference's behaviour, what the server, Zed and agents give, where it stands, the gap and its owner.
-- --id       string  a-short-name
-- --area     string  navigation, editing, refactoring, diagnostics, running, project, config, search, vcs, display, agents or language
-- --name     string  the feature, or the language
-- --vs       string  what Visual Studio for C# does (a language row: what is wanted of it)
-- --server   string  what the language's own server or tool gives (rust-analyzer for Rust)
-- --zed      string  what Zed exposes today
-- --agents   string  what agents reach through the bridge and Claude Code's LSP tool
-- --status   string  have, partial, gap, later, not-wanted or not-known
-- --gap      string  what is missing ("none" when nothing)
-- --owner    string  who closes it: the composition, zed, rust-analyzer, the bridge, a language server, or a format owner
-- --backlog  string? the backlog item that carries it
-- --day      date    the day it was looked at
-- --source   string? research or source ids
DELETE FROM features WHERE id = $id;
INSERT INTO features (id, area, name, vs, server, zed, agents, status, gap, owner, backlog, day, source)
VALUES ($id, $area, $name, $vs, $server, $zed, $agents, $status, $gap, $owner, $backlog, $day, $source);
