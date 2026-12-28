CREATE TABLE subject_suggestions (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    from_subject_id uuid NOT NULL,
    kind subject_connection_kind NOT NULL,
    title bytea NOT NULL,
    summary bytea NOT NULL,
    category_id uuid,
    fingerprint bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (from_subject_id, fingerprint),
    FOREIGN KEY (user_id, from_subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE,
    FOREIGN KEY (user_id, category_id) REFERENCES categories (user_id, id)
        ON DELETE SET NULL (category_id)
);

CREATE INDEX subject_suggestions_fingerprint ON subject_suggestions (user_id, fingerprint);

CREATE TABLE teaching_places (
    subject_id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    chapter_id uuid REFERENCES chapters (id) ON DELETE CASCADE,
    inquiry_id uuid,
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE,
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE,
    CHECK (num_nonnulls(chapter_id, inquiry_id) = 1)
);

CREATE INDEX teaching_places_user_id ON teaching_places (user_id);
CREATE INDEX teaching_places_chapter_id ON teaching_places (chapter_id);
CREATE INDEX teaching_places_inquiry_id ON teaching_places (inquiry_id);
