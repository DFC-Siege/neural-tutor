CREATE TYPE mastery_level AS ENUM (
    'unfamiliar',
    'learning',
    'familiar',
    'proficient',
    'mastered'
);

CREATE TABLE quizzes (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    questions jsonb NOT NULL,
    state jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);

CREATE INDEX quizzes_subject_id ON quizzes (subject_id);

CREATE UNIQUE INDEX quizzes_one_in_progress ON quizzes (subject_id)
WHERE state ->> 'status' = 'in_progress';

CREATE TABLE subject_masteries (
    subject_id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    level mastery_level NOT NULL,
    next_review_at timestamptz NOT NULL,
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);
