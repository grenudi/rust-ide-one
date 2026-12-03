-- Something finite or temporary in the composition (replaced): its owner, its end, its measure, what is known of it.
-- --id       string   a-short-name
-- --part     string   the part it belongs to
-- --finite   string   what is finite or temporary, and its limit
-- --owner    string   who owns it
-- --ends     string   when it ends, and who ends it
-- --measure  string   how the limit is measured
-- --known    string?  what is known of it - always with --day and --source, or left out (not known yet)
-- --day      date?    when that was observed
-- --source   string?  what it was observed from (research or source ids)
DELETE FROM limits WHERE id = $id;
INSERT INTO limits (id, part, finite, owner, ends, measure, known, day, source) VALUES ($id, $part, $finite, $owner, $ends, $measure, $known, $day, $source);
