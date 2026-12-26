DROP TABLE bookmarks;

CREATE TABLE bookmarks (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    inquiry_id uuid NOT NULL,
    start_position integer NOT NULL CHECK (start_position >= 0),
    end_position integer NOT NULL CHECK (end_position > start_position),
    quote text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE
);

CREATE INDEX bookmarks_user_id ON bookmarks (user_id);
CREATE INDEX bookmarks_inquiry_id ON bookmarks (inquiry_id);
