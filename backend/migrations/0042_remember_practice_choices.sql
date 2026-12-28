CREATE TABLE practice_choices (
    subject_id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    choice bytea NOT NULL,
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);
