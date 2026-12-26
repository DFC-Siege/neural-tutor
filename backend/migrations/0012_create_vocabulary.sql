CREATE TABLE vocabulary (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    language_code text NOT NULL,
    term text NOT NULL,
    translation text NOT NULL,
    pronunciation text NOT NULL,
    example text NOT NULL,
    example_translation text NOT NULL,
    level mastery_level NOT NULL DEFAULT 'unfamiliar',
    next_review_at timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);

CREATE UNIQUE INDEX vocabulary_term_unique ON vocabulary (user_id, language_code, lower(term));
