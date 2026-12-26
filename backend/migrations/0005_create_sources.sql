CREATE TABLE sources (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title text NOT NULL,
    origin jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, id)
);

CREATE UNIQUE INDEX sources_url_unique ON sources (user_id, (origin ->> 'url'));

CREATE TABLE source_passages (
    id uuid PRIMARY KEY,
    source_id uuid NOT NULL REFERENCES sources (id) ON DELETE CASCADE,
    position integer NOT NULL,
    content text NOT NULL,
    search_vector tsvector NOT NULL GENERATED ALWAYS AS (to_tsvector('english', content)) STORED,
    UNIQUE (source_id, position)
);

CREATE TABLE subject_sources (
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    source_id uuid NOT NULL,
    PRIMARY KEY (subject_id, source_id),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE,
    FOREIGN KEY (user_id, source_id) REFERENCES sources (user_id, id) ON DELETE CASCADE
);

CREATE TABLE citations (
    inquiry_id uuid NOT NULL REFERENCES inquiries (id) ON DELETE CASCADE,
    passage_id uuid NOT NULL REFERENCES source_passages (id) ON DELETE CASCADE,
    number integer NOT NULL,
    quote text NOT NULL,
    PRIMARY KEY (inquiry_id, passage_id, quote)
);
