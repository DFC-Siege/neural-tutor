ALTER TABLE inquiries ADD UNIQUE (user_id, id);

CREATE TABLE media (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    inquiry_id uuid NOT NULL,
    caption text NOT NULL,
    content jsonb NOT NULL,
    image_data bytea,
    created_at timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE,
    CHECK ((content ->> 'kind' = 'image') = (image_data IS NOT NULL))
);

CREATE INDEX media_inquiry_id ON media (inquiry_id);
