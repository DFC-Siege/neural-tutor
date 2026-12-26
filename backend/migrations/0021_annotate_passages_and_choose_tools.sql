ALTER TABLE notes
    ADD COLUMN inquiry_id uuid,
    ADD COLUMN start_position integer CHECK (start_position >= 0),
    ADD COLUMN end_position integer CHECK (end_position > start_position),
    ADD COLUMN quote text,
    ADD FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE,
    ADD CHECK (num_nonnulls(inquiry_id, start_position, end_position, quote) IN (0, 4));

CREATE INDEX notes_inquiry_id ON notes (inquiry_id);

CREATE TABLE subject_tools (
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    tool_kind text NOT NULL,
    PRIMARY KEY (subject_id, tool_kind),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE
);

INSERT INTO subject_tools (user_id, subject_id, tool_kind)
SELECT DISTINCT inquiries.user_id, inquiries.subject_id, lesson_tools.tool ->> 'kind'
FROM lesson_tools
JOIN inquiries ON inquiries.id = lesson_tools.inquiry_id;
