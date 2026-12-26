CREATE TABLE lesson_tools (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    inquiry_id uuid NOT NULL,
    tool jsonb NOT NULL,
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE
);

CREATE INDEX lesson_tools_inquiry_id ON lesson_tools (inquiry_id);
