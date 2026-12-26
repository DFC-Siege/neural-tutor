CREATE TABLE favorites (
    subject_id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);

CREATE INDEX favorites_user_id ON favorites (user_id);
