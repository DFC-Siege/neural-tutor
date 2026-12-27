CREATE TYPE language_model_purpose AS ENUM ('web_search', 'lesson_review');

CREATE TABLE language_model_purposes (
    user_id uuid NOT NULL,
    purpose language_model_purpose NOT NULL,
    connection_id uuid NOT NULL,
    selected_at timestamptz NOT NULL DEFAULT now(),
    paused_until timestamptz,
    PRIMARY KEY (user_id, purpose),
    FOREIGN KEY (user_id, connection_id)
        REFERENCES language_model_connections (user_id, id) ON DELETE CASCADE
);

INSERT INTO language_model_purposes (user_id, purpose, connection_id)
SELECT user_id, 'web_search', connection_id FROM web_search_selections;

DROP TABLE web_search_selections;

CREATE TYPE lesson_review_outcome AS ENUM ('failed', 'no_mistakes', 'corrected');

CREATE TABLE lesson_reviews (
    inquiry_id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    outcome lesson_review_outcome NOT NULL,
    attempt_count integer NOT NULL DEFAULT 1,
    reviewed_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE
);

CREATE TABLE lesson_corrections (
    inquiry_id uuid PRIMARY KEY REFERENCES lesson_reviews (inquiry_id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    previous_explanation text NOT NULL,
    corrections jsonb NOT NULL,
    is_seen boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX lesson_corrections_user_id ON lesson_corrections (user_id);
