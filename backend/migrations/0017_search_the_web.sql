CREATE TABLE web_search_selections (
    user_id uuid PRIMARY KEY,
    connection_id uuid NOT NULL,
    FOREIGN KEY (user_id, connection_id)
        REFERENCES language_model_connections (user_id, id) ON DELETE CASCADE
);

CREATE TYPE source_purpose AS ENUM ('explanation', 'practice_test');

ALTER TABLE subject_sources ADD COLUMN purpose source_purpose NOT NULL DEFAULT 'explanation';
ALTER TABLE subject_sources ALTER COLUMN purpose DROP DEFAULT;
