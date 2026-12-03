-- Plain words for the rendered design (replaced): one aspect of a subject, a part or the whole (about = design),
-- said for a reader who has never heard of our projects.
-- --about   string  design, a subject or a part
-- --aspect  string  summary | world | problem | example | ... (the document's query names the aspects it reads)
-- --says    string  the words
DELETE FROM plain WHERE about = $about AND aspect = $aspect;
INSERT INTO plain (about, aspect, says) VALUES ($about, $aspect, $says);
