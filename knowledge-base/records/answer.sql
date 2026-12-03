-- How one part answers one question (replaced): the answer, its form, the stage it comes from, how it was checked.
-- What a part touches is not an answer: it is a link (ikb link).
-- --part      string        the part (its id)
-- --question  string        which | what | where | whose | ask | whence | why | until | may | proof
-- --answer    string        the answer: a reference to another thing where there is one, never a value typed from memory
-- --form      string        asked | declared | text | nobody | unknown
-- --stage     string        source | lock | build | installed | running | session | none
-- --checked   string        run (tried on the lab) | read (from a source) | designed (what this design makes it)
-- --source    string?       the sources or research it was read from (ids, comma-separated)
-- --day       date = today  when it was checked
DELETE FROM answers WHERE part = $part AND question = $question;
INSERT INTO answers (part, question, answer, form, stage, checked, source, day) VALUES ($part, $question, $answer, $form, $stage, $checked, $source, $day);
