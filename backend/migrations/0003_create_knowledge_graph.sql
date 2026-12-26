CREATE TYPE subject_connection_kind AS ENUM (
    'prerequisite',
    'explained_by',
    'part_of',
    'related_to'
);

CREATE TABLE categories (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    parent_category_id uuid,
    name text NOT NULL,
    UNIQUE (user_id, id),
    FOREIGN KEY (user_id, parent_category_id) REFERENCES categories (user_id, id) ON DELETE CASCADE,
    CHECK (parent_category_id <> id)
);

CREATE UNIQUE INDEX categories_name_unique
    ON categories (user_id, parent_category_id, lower(name)) NULLS NOT DISTINCT;

CREATE TABLE subjects (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title text NOT NULL,
    summary text NOT NULL,
    category_id uuid,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, id),
    FOREIGN KEY (user_id, category_id) REFERENCES categories (user_id, id)
        ON DELETE SET NULL (category_id)
);

CREATE UNIQUE INDEX subjects_title_unique ON subjects (user_id, lower(title));

CREATE TABLE subject_connections (
    user_id uuid NOT NULL,
    from_subject_id uuid NOT NULL,
    to_subject_id uuid NOT NULL,
    kind subject_connection_kind NOT NULL,
    PRIMARY KEY (from_subject_id, to_subject_id),
    FOREIGN KEY (user_id, from_subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE,
    FOREIGN KEY (user_id, to_subject_id) REFERENCES subjects (user_id, id) ON DELETE CASCADE,
    CHECK (from_subject_id <> to_subject_id)
);

CREATE INDEX subject_connections_user_id ON subject_connections (user_id);
