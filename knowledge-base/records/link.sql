-- What one part touches - uses, starts, reads, is built from (replaced): the question "what do you touch", typed once.
-- --part     string  the part (its id)
-- --touches  string  the part it touches (its id)
-- --how      string  how, in a few words
DELETE FROM links WHERE part = $part AND touches = $touches;
INSERT INTO links (part, touches, how) VALUES ($part, $touches, $how);
