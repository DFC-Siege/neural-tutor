pub struct PrivateTable {
    pub name: &'static str,
    pub key: &'static str,
    pub owner_condition: &'static str,
    pub columns: &'static [&'static str],
}

const OWNED: &str = "user_id = $1";

const fn owned_table(
    name: &'static str,
    key: &'static str,
    columns: &'static [&'static str],
) -> PrivateTable {
    PrivateTable {
        name,
        key,
        owner_condition: OWNED,
        columns,
    }
}

pub const PRIVATE_TABLES: [PrivateTable; 20] = [
    owned_table("categories", "id", &["name"]),
    owned_table("subjects", "id", &["title", "summary"]),
    owned_table("subject_suggestions", "id", &["title", "summary"]),
    owned_table("inquiries", "id", &["question", "explanation"]),
    owned_table("sources", "id", &["title", "origin"]),
    PrivateTable {
        name: "source_passages",
        key: "id",
        owner_condition: "source_id IN (SELECT id FROM sources WHERE user_id = $1)",
        columns: &["content"],
    },
    PrivateTable {
        name: "citations",
        key: "id",
        owner_condition: "inquiry_id IN (SELECT id FROM inquiries WHERE user_id = $1)",
        columns: &["quote"],
    },
    owned_table("quizzes", "id", &["questions", "grades"]),
    owned_table("media", "id", &["caption", "content", "image_data"]),
    owned_table("notes", "id", &["content", "quote"]),
    owned_table("bookmarks", "id", &["quote"]),
    owned_table("tutor_instructions", "user_id", &["instructions"]),
    owned_table(
        "practice_cards",
        "id",
        &[
            "language_code",
            "category",
            "front",
            "back",
            "pronunciation",
            "example",
            "example_translation",
        ],
    ),
    owned_table("lesson_tools", "id", &["tool"]),
    owned_table("learning_plans", "subject_id", &["wish", "approach"]),
    owned_table("chapters", "id", &["title", "goal"]),
    owned_table("lesson_exercises", "id", &["exercise", "latest_attempt"]),
    owned_table(
        "lesson_corrections",
        "inquiry_id",
        &["previous_explanation", "corrections"],
    ),
    owned_table(
        "custom_tools",
        "id",
        &[
            "purpose",
            "inputs",
            "name",
            "description",
            "code",
            "crash_message",
            "example_values",
            "change_request",
            "previous_content",
            "progress",
        ],
    ),
    owned_table(
        "custom_tool_uses",
        "id",
        &["task", "input_values", "progress"],
    ),
];
