CREATE TABLE language_model_connections (
    user_id uuid PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    encrypted_connection bytea NOT NULL
);
