ALTER TABLE practice_cards
    ADD COLUMN inquiry_id uuid,
    ADD FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id)
        ON DELETE SET NULL (inquiry_id);

UPDATE practice_cards
SET inquiry_id = inquiries.id
FROM inquiries
WHERE inquiries.user_id = practice_cards.user_id
    AND inquiries.subject_id = practice_cards.subject_id
    AND inquiries.created_at = practice_cards.created_at;

CREATE INDEX practice_cards_inquiry_id ON practice_cards (inquiry_id);

ALTER TABLE lesson_corrections ADD COLUMN previous_materials bytea;
