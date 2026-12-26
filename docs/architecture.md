# Architecture

A Rust backend with PostgreSQL, and a Vue frontend that shows the graph.

## Domains

| Domain | Owns |
| --- | --- |
| `accounts` | Users, passwords, sessions, access tokens and whether registration is open |
| `administration` | Administrators and managing users |
| `annotations` | Notes, favorite subjects, and bookmarks on highlighted text |
| `assessment` | Quizzes, mastery and when to review |
| `knowledge_graph` | Subjects, their connections and nested categories |
| `language_models` | The connections each user added, and the providers |
| `learning` | Inquiries, the why chain, learning plans and saving lessons into the graph |
| `mcp` | Tools that let another assistant use the graph |
| `media` | Diagrams, videos and images with a lesson |
| `overview` | Everything the homepage shows at once |
| `practice` | Cards from lessons and when to review them |
| `server` | Configuration, encryption, errors and shared state |
| `sources` | Wikipedia articles, web pages, curricula and published tests, split into passages |

Dependencies point one way:

```
router, mcp → administration, overview → assessment, media, annotations → learning
→ sources, practice → knowledge_graph, language_models → accounts → server
```

The frontend follows the same domains, with `user_interface` for shared components and `application` for routing and styling.

## Styling

The frontend uses Tailwind. Change the defaults in `frontend/src/application/theme.css`, and the presets users can pick in `frontend/src/appearance`. `--spacing` scales the remaining distances. The graph uses the same colors.

## Learning

1. The learner names a subject or asks a question.
2. A whole sentence is first turned into the name of its subject.
3. The subject is looked up on Wikipedia, and on the web when the learner chose a model that searches. The best passages are selected.
4. The tutor receives the passages, the why chain so far, the known subjects and the known categories.
5. It answers with a lesson: an explanation, how deep it goes, a summary, a category path, related subjects, cards to practice and tools to try out. The request decides how it teaches, so languages work like any other subject.
6. Citations are kept only when their quote is literally in the source.
7. The lesson is saved in one transaction. Related subjects appear in the graph as discovered.

The tools (graphs, matrices, formulas, chemical equations) calculate in the browser, in `frontend/src/tools`. The language model only chooses the inputs.

An inquiry either goes deeper or reaches a foundation: a definition, axiom, empirical fact or open question.

A learner can also start with a plan. The planner compares published curricula with what the learner wants, and outlines chapters in an order that leads to understanding. A chapter is taught when it is opened, with the plan and earlier questions as context. The plan is a guide: chapters can be opened in any order, edited or removed, and changing the wish only replaces chapters that were never opened. Passing the test of a chapter marks it as understood.

## Database changes

Queries are checked at compile time against the saved schema data in `backend/.sqlx`. After changing a query or migration, run this in `backend`:

```sh
cargo install sqlx-cli --no-default-features --features rustls,postgres
sqlx migrate run
cargo sqlx prepare -- --all-targets
```

## MCP

Create an access token in the settings, then connect an assistant to `/mcp` with the header `Authorization: Bearer <token>`. It can read the graph, search and add sources, and save lessons.
