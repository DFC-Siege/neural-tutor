CREATE FUNCTION pg_temp.find_or_insert_category(owner_id uuid, names text[]) RETURNS uuid AS $$
DECLARE
    category_name text;
    deepest_id uuid;
BEGIN
    FOREACH category_name IN ARRAY names LOOP
        INSERT INTO categories (id, user_id, parent_category_id, name)
        VALUES (gen_random_uuid(), owner_id, deepest_id, category_name)
        ON CONFLICT (user_id, parent_category_id, lower(name))
        DO UPDATE SET name = categories.name
        RETURNING id INTO deepest_id;
    END LOOP;
    RETURN deepest_id;
END;
$$ LANGUAGE plpgsql;

CREATE TEMPORARY TABLE category_paths ON COMMIT DROP AS
WITH RECURSIVE paths AS (
    SELECT
        id,
        regexp_split_to_array(trim(name), '\s*[>›]\s*') AS names,
        name ~ '[>›]' AS contains_path
    FROM categories
    WHERE parent_category_id IS NULL
    UNION ALL
    SELECT
        categories.id,
        CASE
            WHEN categories.name ~ '[>›]'
            THEN regexp_split_to_array(trim(categories.name), '\s*[>›]\s*')
            ELSE paths.names || categories.name
        END,
        paths.contains_path OR categories.name ~ '[>›]'
    FROM categories
    JOIN paths ON categories.parent_category_id = paths.id
)
SELECT id, array_remove(names, '') AS names FROM paths WHERE contains_path;

UPDATE subjects
SET category_id = pg_temp.find_or_insert_category(subjects.user_id, category_paths.names)
FROM category_paths
WHERE category_paths.id = subjects.category_id;

DELETE FROM categories WHERE name ~ '[>›]';
