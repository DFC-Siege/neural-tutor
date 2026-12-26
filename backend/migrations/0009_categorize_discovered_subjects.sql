UPDATE subjects
SET category_id = nearest.category_id
FROM (
    SELECT DISTINCT ON (connections.to_subject_id)
        connections.to_subject_id AS subject_id,
        explored.category_id
    FROM subject_connections AS connections
    JOIN subjects AS explored ON explored.id = connections.from_subject_id
    WHERE explored.category_id IS NOT NULL
    ORDER BY connections.to_subject_id, explored.created_at
) AS nearest
WHERE subjects.id = nearest.subject_id AND subjects.category_id IS NULL;
