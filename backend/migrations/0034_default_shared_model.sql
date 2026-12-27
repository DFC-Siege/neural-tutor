ALTER TABLE shared_models
    ADD COLUMN is_default boolean NOT NULL DEFAULT false,
    ADD CHECK (NOT is_default OR 'lessons' = ANY (tasks));

CREATE UNIQUE INDEX ON shared_models (is_default) WHERE is_default;
