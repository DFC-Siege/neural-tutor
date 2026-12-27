ALTER TYPE custom_tool_state ADD VALUE 'changing';

CREATE TABLE shared_tools (
    id uuid PRIMARY KEY,
    name text NOT NULL,
    description text NOT NULL,
    inputs jsonb NOT NULL,
    example_values jsonb NOT NULL,
    code text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE dismissed_shared_tools (
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    shared_tool_id uuid NOT NULL REFERENCES shared_tools (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, shared_tool_id)
);

ALTER TABLE custom_tools
    ADD COLUMN version integer NOT NULL DEFAULT 1,
    ADD COLUMN reviewed_version integer,
    ADD COLUMN shared_tool_id uuid REFERENCES shared_tools (id) ON DELETE SET NULL,
    ADD COLUMN example_values jsonb NOT NULL DEFAULT '[]',
    ADD COLUMN change_request text,
    ADD COLUMN previous_content jsonb;

CREATE UNIQUE INDEX custom_tools_shared_tool_unique ON custom_tools (user_id, shared_tool_id);
CREATE INDEX custom_tools_shared_tool_id ON custom_tools (shared_tool_id);
