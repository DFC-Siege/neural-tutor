CREATE TABLE administrators (
    id uuid PRIMARY KEY,
    email text NOT NULL,
    password_hash text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX administrators_email_unique ON administrators (lower(email));

CREATE TABLE administrator_sessions (
    token_hash bytea PRIMARY KEY,
    administrator_id uuid NOT NULL REFERENCES administrators (id) ON DELETE CASCADE,
    expires_at timestamptz NOT NULL
);

CREATE TYPE registration_policy AS ENUM ('open', 'closed');

CREATE TABLE registration_settings (
    is_only_row boolean PRIMARY KEY DEFAULT true CHECK (is_only_row),
    policy registration_policy NOT NULL
);

INSERT INTO registration_settings (policy) VALUES ('open');
