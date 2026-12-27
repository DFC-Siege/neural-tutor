DELETE FROM sessions;
DELETE FROM access_tokens;
ALTER TABLE sessions ADD COLUMN locked_content_key bytea NOT NULL;
ALTER TABLE access_tokens ADD COLUMN locked_content_key bytea NOT NULL;
ALTER TABLE users
    ADD COLUMN content_key_by_password bytea,
    ADD COLUMN content_key_by_recovery_code bytea,
    ADD COLUMN password_is_temporary boolean NOT NULL DEFAULT false,
    ADD COLUMN recovery_code_is_saved boolean NOT NULL DEFAULT false,
    ADD CHECK (content_key_by_password IS NULL OR content_key_by_recovery_code IS NOT NULL);
UPDATE users SET password_is_temporary = true;

DROP INDEX categories_name_unique;
DROP INDEX subjects_title_unique;
DROP INDEX sources_url_unique;
DROP INDEX practice_cards_front_unique;
ALTER TABLE source_passages DROP COLUMN search_vector;
ALTER TABLE practice_cards ALTER COLUMN category DROP DEFAULT;
ALTER TABLE custom_tools ALTER COLUMN example_values DROP DEFAULT, DROP COLUMN reviewed_version;
ALTER TABLE media DROP CONSTRAINT media_image_data_check;

ALTER TABLE citations
    DROP CONSTRAINT citations_pkey,
    ADD COLUMN id uuid PRIMARY KEY DEFAULT gen_random_uuid();
ALTER TABLE citations ALTER COLUMN id DROP DEFAULT;
CREATE INDEX citations_inquiry_id ON citations (inquiry_id);
CREATE INDEX citations_passage_id ON citations (passage_id);

DROP INDEX quizzes_one_in_progress;
ALTER TABLE quizzes ADD COLUMN grades bytea;
UPDATE quizzes SET grades = convert_to((state -> 'grades')::text, 'UTF8')
WHERE state ->> 'status' = 'completed';
ALTER TABLE quizzes DROP COLUMN state;
CREATE UNIQUE INDEX quizzes_one_in_progress ON quizzes (subject_id, chapter_id) NULLS NOT DISTINCT
WHERE grades IS NULL;

ALTER TABLE categories
    ALTER COLUMN name TYPE bytea USING convert_to(to_json(name)::text, 'UTF8');
ALTER TABLE subjects
    ALTER COLUMN title TYPE bytea USING convert_to(to_json(title)::text, 'UTF8'),
    ALTER COLUMN summary TYPE bytea USING convert_to(to_json(summary)::text, 'UTF8');
ALTER TABLE inquiries
    ALTER COLUMN question TYPE bytea USING convert_to(to_json(question)::text, 'UTF8'),
    ALTER COLUMN explanation TYPE bytea USING convert_to(to_json(explanation)::text, 'UTF8');
ALTER TABLE sources
    ALTER COLUMN title TYPE bytea USING convert_to(to_json(title)::text, 'UTF8'),
    ALTER COLUMN origin TYPE bytea USING convert_to(origin::text, 'UTF8');
ALTER TABLE source_passages
    ALTER COLUMN content TYPE bytea USING convert_to(to_json(content)::text, 'UTF8');
ALTER TABLE citations
    ALTER COLUMN quote TYPE bytea USING convert_to(to_json(quote)::text, 'UTF8');
ALTER TABLE quizzes
    ALTER COLUMN questions TYPE bytea USING convert_to(questions::text, 'UTF8');
ALTER TABLE media
    ALTER COLUMN caption TYPE bytea USING convert_to(to_json(caption)::text, 'UTF8'),
    ALTER COLUMN content TYPE bytea USING convert_to(content::text, 'UTF8');
ALTER TABLE notes
    ALTER COLUMN content TYPE bytea USING convert_to(to_json(content)::text, 'UTF8'),
    ALTER COLUMN quote TYPE bytea USING convert_to(to_json(quote)::text, 'UTF8');
ALTER TABLE bookmarks
    ALTER COLUMN quote TYPE bytea USING convert_to(to_json(quote)::text, 'UTF8');
ALTER TABLE tutor_instructions
    ALTER COLUMN instructions TYPE bytea USING convert_to(to_json(instructions)::text, 'UTF8');
ALTER TABLE practice_cards
    ALTER COLUMN category TYPE bytea USING convert_to(to_json(category)::text, 'UTF8'),
    ALTER COLUMN front TYPE bytea USING convert_to(to_json(front)::text, 'UTF8'),
    ALTER COLUMN back TYPE bytea USING convert_to(to_json(back)::text, 'UTF8'),
    ALTER COLUMN pronunciation TYPE bytea USING convert_to(to_json(pronunciation)::text, 'UTF8'),
    ALTER COLUMN example TYPE bytea USING convert_to(to_json(example)::text, 'UTF8'),
    ALTER COLUMN example_translation TYPE bytea USING convert_to(to_json(example_translation)::text, 'UTF8'),
    ALTER COLUMN language_code TYPE bytea
        USING convert_to(coalesce(to_json(language_code)::text, 'null'), 'UTF8'),
    ALTER COLUMN language_code SET NOT NULL;
ALTER TABLE lesson_tools
    ALTER COLUMN tool TYPE bytea USING convert_to(tool::text, 'UTF8');
ALTER TABLE learning_plans
    ALTER COLUMN wish TYPE bytea USING convert_to(to_json(wish)::text, 'UTF8'),
    ALTER COLUMN approach TYPE bytea USING convert_to(to_json(approach)::text, 'UTF8');
ALTER TABLE chapters
    ALTER COLUMN title TYPE bytea USING convert_to(to_json(title)::text, 'UTF8'),
    ALTER COLUMN goal TYPE bytea USING convert_to(to_json(goal)::text, 'UTF8');
ALTER TABLE lesson_exercises
    ALTER COLUMN exercise TYPE bytea USING convert_to(exercise::text, 'UTF8'),
    ALTER COLUMN latest_attempt TYPE bytea USING convert_to(latest_attempt::text, 'UTF8');
ALTER TABLE lesson_corrections
    ALTER COLUMN previous_explanation TYPE bytea USING convert_to(to_json(previous_explanation)::text, 'UTF8'),
    ALTER COLUMN corrections TYPE bytea USING convert_to(corrections::text, 'UTF8');
ALTER TABLE custom_tools
    ALTER COLUMN purpose TYPE bytea USING convert_to(to_json(purpose)::text, 'UTF8'),
    ALTER COLUMN name TYPE bytea USING convert_to(to_json(name)::text, 'UTF8'),
    ALTER COLUMN description TYPE bytea USING convert_to(to_json(description)::text, 'UTF8'),
    ALTER COLUMN code TYPE bytea USING convert_to(to_json(code)::text, 'UTF8'),
    ALTER COLUMN crash_message TYPE bytea USING convert_to(to_json(crash_message)::text, 'UTF8'),
    ALTER COLUMN change_request TYPE bytea USING convert_to(to_json(change_request)::text, 'UTF8'),
    ALTER COLUMN inputs TYPE bytea USING convert_to(inputs::text, 'UTF8'),
    ALTER COLUMN example_values TYPE bytea USING convert_to(example_values::text, 'UTF8'),
    ALTER COLUMN previous_content TYPE bytea USING convert_to(previous_content::text, 'UTF8'),
    ALTER COLUMN progress TYPE bytea USING convert_to(progress::text, 'UTF8');
ALTER TABLE custom_tool_uses
    ALTER COLUMN task TYPE bytea USING convert_to(to_json(task)::text, 'UTF8'),
    ALTER COLUMN input_values TYPE bytea USING convert_to(input_values::text, 'UTF8'),
    ALTER COLUMN progress TYPE bytea USING convert_to(progress::text, 'UTF8');

ALTER TABLE categories ADD COLUMN fingerprint bytea;
ALTER TABLE subjects ADD COLUMN fingerprint bytea;
ALTER TABLE sources ADD COLUMN fingerprint bytea;
ALTER TABLE practice_cards ADD COLUMN fingerprint bytea;
UPDATE categories SET fingerprint = uuid_send(id);
UPDATE subjects SET fingerprint = uuid_send(id);
UPDATE practice_cards SET fingerprint = uuid_send(id);
ALTER TABLE categories ALTER COLUMN fingerprint SET NOT NULL;
ALTER TABLE subjects ALTER COLUMN fingerprint SET NOT NULL;
ALTER TABLE practice_cards ALTER COLUMN fingerprint SET NOT NULL;
CREATE UNIQUE INDEX categories_fingerprint_unique
    ON categories (user_id, parent_category_id, fingerprint) NULLS NOT DISTINCT;
CREATE UNIQUE INDEX subjects_fingerprint_unique ON subjects (user_id, fingerprint);
CREATE UNIQUE INDEX sources_fingerprint_unique ON sources (user_id, fingerprint);
CREATE UNIQUE INDEX practice_cards_fingerprint_unique ON practice_cards (subject_id, fingerprint);

CREATE TABLE offered_tools (
    tool_id uuid PRIMARY KEY REFERENCES custom_tools (id) ON DELETE CASCADE,
    version integer NOT NULL,
    name text NOT NULL,
    description text NOT NULL,
    inputs jsonb NOT NULL,
    example_values jsonb NOT NULL,
    code text NOT NULL,
    offered_at timestamptz NOT NULL DEFAULT now()
);
