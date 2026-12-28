CREATE TYPE subject_scope AS ENUM ('broad', 'medium', 'narrow');

ALTER TABLE subjects ADD COLUMN scope subject_scope;
ALTER TABLE subject_suggestions ADD COLUMN scope subject_scope;

CREATE TABLE subject_categories (
    user_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    category_id uuid NOT NULL,
    position smallint NOT NULL,
    PRIMARY KEY (subject_id, category_id),
    FOREIGN KEY (user_id, subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE,
    FOREIGN KEY (user_id, category_id) REFERENCES categories (user_id, id) ON DELETE CASCADE
);

CREATE INDEX subject_categories_category_id ON subject_categories (user_id, category_id);

CREATE TABLE suggestion_categories (
    user_id uuid NOT NULL,
    suggestion_id uuid NOT NULL REFERENCES subject_suggestions (id) ON DELETE CASCADE,
    category_id uuid NOT NULL,
    position smallint NOT NULL,
    PRIMARY KEY (suggestion_id, category_id),
    FOREIGN KEY (user_id, category_id) REFERENCES categories (user_id, id) ON DELETE CASCADE
);

CREATE INDEX suggestion_categories_category_id ON suggestion_categories (user_id, category_id);

INSERT INTO subject_categories (user_id, subject_id, category_id, position)
SELECT user_id, id, category_id, 1 FROM subjects WHERE category_id IS NOT NULL;

INSERT INTO suggestion_categories (user_id, suggestion_id, category_id, position)
SELECT user_id, id, category_id, 1 FROM subject_suggestions WHERE category_id IS NOT NULL;

ALTER TABLE subjects DROP COLUMN category_id;
ALTER TABLE subject_suggestions DROP COLUMN category_id;
