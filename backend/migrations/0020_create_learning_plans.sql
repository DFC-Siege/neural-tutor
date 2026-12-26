ALTER TYPE source_purpose ADD VALUE 'curriculum';

CREATE TABLE learning_plans (
    subject_id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    wish text NOT NULL,
    approach text NOT NULL,
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);

CREATE TYPE chapter_state AS ENUM ('open', 'understood');

CREATE TABLE chapters (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL REFERENCES learning_plans (subject_id) ON DELETE CASCADE,
    position integer NOT NULL,
    title text NOT NULL,
    goal text NOT NULL,
    state chapter_state NOT NULL DEFAULT 'open',
    UNIQUE (subject_id, id),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);

ALTER TABLE inquiries
    ADD COLUMN chapter_id uuid,
    ADD FOREIGN KEY (subject_id, chapter_id) REFERENCES chapters (subject_id, id)
        ON DELETE SET NULL (chapter_id);

CREATE INDEX inquiries_chapter_id ON inquiries (chapter_id);

ALTER TABLE quizzes
    ADD COLUMN chapter_id uuid,
    ADD FOREIGN KEY (subject_id, chapter_id) REFERENCES chapters (subject_id, id) ON DELETE CASCADE;

CREATE INDEX quizzes_chapter_id ON quizzes (chapter_id);

DROP INDEX quizzes_one_in_progress;

CREATE UNIQUE INDEX quizzes_one_in_progress ON quizzes (subject_id, chapter_id) NULLS NOT DISTINCT
WHERE state ->> 'status' = 'in_progress';
