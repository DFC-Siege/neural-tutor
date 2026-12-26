ALTER TABLE vocabulary RENAME TO practice_cards;
ALTER TABLE practice_cards RENAME COLUMN term TO front;
ALTER TABLE practice_cards RENAME COLUMN translation TO back;
ALTER TABLE practice_cards ALTER COLUMN language_code DROP NOT NULL;

DROP INDEX vocabulary_term_unique;
CREATE UNIQUE INDEX practice_cards_front_unique ON practice_cards (subject_id, language_code, lower(front)) NULLS NOT DISTINCT;
