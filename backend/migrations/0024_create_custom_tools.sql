ALTER TYPE language_model_purpose ADD VALUE 'tool_building';

CREATE TYPE custom_tool_state AS ENUM ('requested', 'built', 'crashed', 'repaired', 'broken');

CREATE TABLE custom_tools (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    purpose text NOT NULL,
    inputs jsonb NOT NULL,
    state custom_tool_state NOT NULL DEFAULT 'requested',
    name text,
    description text,
    code text,
    crash_message text,
    attempt_count integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, id),
    CHECK (state IN ('requested', 'broken') OR num_nonnulls(name, description, code) = 3),
    CHECK (state <> 'crashed' OR crash_message IS NOT NULL)
);

CREATE TABLE custom_tool_uses (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL,
    inquiry_id uuid NOT NULL,
    tool_id uuid NOT NULL,
    task text NOT NULL,
    input_values jsonb NOT NULL,
    has_failed boolean NOT NULL DEFAULT false,
    FOREIGN KEY (user_id, inquiry_id) REFERENCES inquiries (user_id, id) ON DELETE CASCADE,
    FOREIGN KEY (user_id, tool_id) REFERENCES custom_tools (user_id, id) ON DELETE CASCADE
);

CREATE INDEX custom_tool_uses_inquiry_id ON custom_tool_uses (inquiry_id);
CREATE INDEX custom_tool_uses_tool_id ON custom_tool_uses (tool_id);
