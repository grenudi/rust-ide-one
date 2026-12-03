-- An open question of the design (replaced): what is asked, for whom, how it is settled cheaply.
-- --id      string         a-short-name
-- --asks    string         the question
-- --about   string         the subject, part or backlog item it is about
-- --for     string         author | build | research
-- --settle  string         how it is settled, cheaply
-- --state   string = open  open | answered
-- --answer  string?        its answer, once it has one
-- --opened  date = today   when it was asked
DELETE FROM questions WHERE id = $id;
INSERT INTO questions (id, asks, about, "for", settle, state, answer, opened) VALUES ($id, $asks, $about, $for, $settle, $state, $answer, $opened);
