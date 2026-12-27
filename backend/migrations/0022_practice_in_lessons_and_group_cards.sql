CREATE TABLE lesson_exercises (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    inquiry_id uuid NOT NULL,
    exercise jsonb NOT NULL,
    latest_attempt jsonb,
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE
);

CREATE INDEX lesson_exercises_inquiry_id ON lesson_exercises (inquiry_id);

ALTER TABLE practice_cards ADD COLUMN category text NOT NULL DEFAULT '';

UPDATE practice_cards
SET category = CASE
    WHEN char_length(front) = 1 THEN 'Characters'
    WHEN front ~ '\s|[?!。？！]' THEN 'Phrases'
    ELSE 'Words'
END
WHERE language_code IS NOT NULL;
