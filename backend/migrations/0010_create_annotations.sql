CREATE TABLE notes (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    content text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);

CREATE INDEX notes_subject_id ON notes (subject_id);

CREATE TABLE bookmarks (
    inquiry_id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE
);

CREATE INDEX bookmarks_user_id ON bookmarks (user_id);
