LOCK TABLE subjects IN EXCLUSIVE MODE;

CREATE TEMPORARY TABLE unopened_subjects ON COMMIT DROP AS
SELECT subjects.*
FROM subjects
WHERE EXISTS (SELECT FROM subject_connections WHERE to_subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM subject_connections WHERE from_subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM inquiries WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM learning_plans WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM favorites WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM notes WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM quizzes WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM subject_masteries WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM practice_cards WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM subject_sources WHERE subject_id = subjects.id)
    AND NOT EXISTS (SELECT FROM subject_tools WHERE subject_id = subjects.id);

INSERT INTO subject_suggestions
    (id, user_id, from_subject_id, kind, title, summary, category_id, fingerprint, created_at)
SELECT
    gen_random_uuid(),
    unopened_subjects.user_id,
    subject_connections.from_subject_id,
    subject_connections.kind,
    unopened_subjects.title,
    unopened_subjects.summary,
    unopened_subjects.category_id,
    unopened_subjects.fingerprint,
    unopened_subjects.created_at
FROM unopened_subjects
JOIN subject_connections ON subject_connections.to_subject_id = unopened_subjects.id;

DELETE FROM subjects USING unopened_subjects WHERE subjects.id = unopened_subjects.id;
