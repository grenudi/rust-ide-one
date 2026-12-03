-- A test that proves a part does what the design says (replaced): the stage it asks, where it lives, how it stands.
-- --id       string        a-short-name
-- --proves   string        what it shows, in a line
-- --part     string        the part it proves
-- --stage    string        source | lock | build | installed | running | session
-- --lives    string        its owner's repository and path
-- --state    string        passing | failing | ignored | not-written
-- --backlog  string?       the backlog item it proves done
-- --day      date = today  when its state was read
DELETE FROM proofs WHERE id = $id;
INSERT INTO proofs (id, proves, part, stage, lives, state, backlog, day) VALUES ($id, $proves, $part, $stage, $lives, $state, $backlog, $day);
