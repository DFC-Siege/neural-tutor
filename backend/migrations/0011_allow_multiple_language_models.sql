ALTER TABLE language_model_connections
    DROP CONSTRAINT language_model_connections_pkey,
    ADD COLUMN id uuid NOT NULL DEFAULT gen_random_uuid(),
    ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(),
    ADD PRIMARY KEY (id),
    ADD UNIQUE (user_id, id);

ALTER TABLE language_model_connections ALTER COLUMN id DROP DEFAULT;

CREATE TABLE language_model_selections (
    user_id uuid PRIMARY KEY,
    connection_id uuid NOT NULL,
    FOREIGN KEY (user_id, connection_id)
        REFERENCES language_model_connections (user_id, id) ON DELETE CASCADE
);

CREATE TABLE tutor_instructions (
    user_id uuid PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    instructions text NOT NULL
);
