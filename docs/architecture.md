# Architecture

A Rust backend with PostgreSQL, and a Vue frontend that shows the graph.

## Domains

| Domain | Owns |
| --- | --- |
| `accounts` | Users, passwords and sessions |
| `knowledge_graph` | Subjects, their connections and nested categories |
| `language_models` | The connection each user chose, and the providers |
| `learning` | Inquiries, the why chain and saving lessons into the graph |
| `server` | Configuration, encryption, errors and shared state |

Dependencies point one way: `router` → `learning` → `knowledge_graph` and `language_models` → `accounts` → `server`.

The frontend follows the same domains, with `user_interface` for shared components and `application` for routing and styling.

## Styling

The frontend uses Tailwind. Change colors, rounding, padding, widths and the font in `frontend/src/application/theme.css`. `--spacing` scales the remaining distances. The graph uses the same colors.

## Learning

1. The learner names a subject or asks a question.
2. The tutor receives the why chain so far, the known subjects and the known categories.
3. It answers with a lesson: an explanation, how deep it goes, a summary, a category path and related subjects.
4. The lesson is saved in one transaction. Related subjects appear in the graph as discovered.

An inquiry either goes deeper or reaches a foundation: a definition, axiom, empirical fact or open question.

## Database changes

Queries are checked at compile time against the saved schema data in `backend/.sqlx`. After changing a query or migration, run this in `backend`:

```sh
cargo install sqlx-cli --no-default-features --features rustls,postgres
sqlx migrate run
cargo sqlx prepare -- --all-targets
```

## Next steps

1. Sources and citations
2. Quizzes, mastery and review
3. MCP server
4. Media
