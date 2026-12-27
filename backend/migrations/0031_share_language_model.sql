CREATE TABLE shared_language_model (
    is_only_row boolean PRIMARY KEY DEFAULT true CHECK (is_only_row),
    connection jsonb NOT NULL,
    monthly_request_limit integer NOT NULL CHECK (monthly_request_limit > 0)
);

ALTER TABLE users ADD COLUMN may_use_shared_model boolean NOT NULL DEFAULT false;

CREATE TABLE shared_model_usage (
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    month date NOT NULL,
    request_count integer NOT NULL,
    PRIMARY KEY (user_id, month)
);
