CREATE TYPE inquiry_depth AS ENUM (
    'goes_deeper',
    'definition',
    'axiom',
    'empirical_fact',
    'open_question'
);

CREATE TABLE inquiries (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    parent_inquiry_id uuid,
    question text NOT NULL,
    explanation text NOT NULL,
    depth inquiry_depth NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (subject_id, id),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE,
    FOREIGN KEY (subject_id, parent_inquiry_id) REFERENCES inquiries (subject_id, id) ON DELETE CASCADE
);

CREATE INDEX inquiries_user_id ON inquiries (user_id);
