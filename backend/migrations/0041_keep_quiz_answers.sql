ALTER TABLE quizzes
    ADD COLUMN answers bytea,
    ADD COLUMN completed_at timestamptz;

UPDATE quizzes SET completed_at = created_at WHERE grades IS NOT NULL;

ALTER TABLE quizzes
    ADD CONSTRAINT quizzes_completed_with_grades CHECK ((grades IS NULL) = (completed_at IS NULL));
