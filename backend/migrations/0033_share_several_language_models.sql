DROP TABLE shared_language_model;
DROP TABLE shared_model_usage;
ALTER TABLE users DROP COLUMN may_use_shared_model;

CREATE TYPE model_task AS ENUM ('lessons', 'web_search', 'lesson_review', 'tool_building');

CREATE TABLE shared_models (
    id uuid PRIMARY KEY,
    name text,
    connection jsonb NOT NULL,
    tasks model_task[] NOT NULL CHECK (cardinality(tasks) > 0),
    monthly_request_limit integer NOT NULL CHECK (monthly_request_limit > 0)
);

CREATE TABLE shared_model_access (
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    shared_model_id uuid NOT NULL REFERENCES shared_models (id) ON DELETE CASCADE,
    monthly_request_limit integer CHECK (monthly_request_limit > 0),
    PRIMARY KEY (user_id, shared_model_id)
);

CREATE TABLE shared_model_usage (
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    shared_model_id uuid NOT NULL REFERENCES shared_models (id) ON DELETE CASCADE,
    month date NOT NULL,
    request_count integer NOT NULL,
    PRIMARY KEY (user_id, shared_model_id, month)
);
