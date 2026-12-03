-- A part of the composition (a part of that id is replaced): a thing of one nature, about one subject.
-- --id      string   a-short-name
-- --pos     integer  its place in the order the design tells the parts
-- --name    string   what it is called
-- --nature  string   at-rest | runs | arrives | actor | place | intent | evidence
-- --what    string   what it is, in a line
-- --about   string   the subject it belongs to (tad q about lists them)
DELETE FROM parts WHERE id = $id;
INSERT INTO parts (id, pos, name, nature, what, about) VALUES ($id, $pos, $name, $nature, $what, $about);
