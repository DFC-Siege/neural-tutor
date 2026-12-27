ALTER TABLE custom_tools ADD COLUMN progress jsonb;

ALTER TABLE custom_tool_uses
    ADD COLUMN progress jsonb,
    ADD COLUMN progress_saved_at timestamptz;
