# Architecture

A Rust backend with PostgreSQL, and a Vue frontend that shows the subjects as a cloud.

## Domains

| Domain | Owns |
| --- | --- |
| `accounts` | Users, passwords, sessions, access tokens and whether registration is open |
| `administration` | Administrators and managing users |
| `annotations` | Favorite subjects, highlighted text, and notes on a subject or a piece of its text |
| `assessment` | Quizzes, mastery and when to review |
| `custom_tools` | Interactive tools that a language model programs, and the background task that makes them |
| `exercises` | The kinds of questions, and checking their answers |
| `knowledge_graph` | Subjects, their connections, and the nested categories and scope that place them |
| `language_models` | The connections each user added, the shared models, and the providers |
| `learning` | Inquiries, the why chain, learning plans and saving lessons into the graph |
| `lesson_review` | Checking lessons with their cards and exercises for mistakes, and correcting them |
| `mcp` | Tools that let another assistant use the graph |
| `media` | Diagrams, videos, images and files with a lesson, and the search for videos |
| `overview` | Everything the homepage shows at once |
| `practice` | Cards from lessons, their groups, when to review them, and how each learner practises |
| `privacy` | The key of each learner, and encrypting what they write |
| `search` | Finding subjects and lessons despite typing mistakes |
| `server` | Configuration, errors and shared state |
| `speech` | Reading text aloud with a voice engine |
| `sources` | Wikipedia articles, web pages, curricula and published tests, split into passages |

Dependencies point one way:

```
router, mcp → administration, overview → assessment, media, annotations,
search, lesson_review → learning
→ exercises, sources, practice, custom_tools → knowledge_graph, language_models → accounts and privacy → server
```

`speech` only depends on `accounts` and `server`.

The frontend follows the same domains, with `user_interface` for shared components and `application` for routing and styling.

## Languages

The English text is the key of every translation, in `frontend/src/localization/translations`. To add a language, add a file there, its name in `translate.ts`, and a value in `backend/src/accounts/language.rs` with a migration. The compiler reports missing translations. The chosen language is also part of the instructions for new lessons. Without a choice, the interface follows the browser and lessons follow the question.

## Styling

The frontend uses Tailwind. The default theme and the presets users can pick are in `frontend/src/appearance`, and the administration always uses the default. The colors of "Follow my system" are in `frontend/src/application/theme.css`. `--spacing` scales the remaining distances. The cloud reads its background, text and accent from the theme.

## Subject cloud

`frontend/src/subject_cloud` draws the homepage. `map` turns the overview into groups, topics and subjects, `layout` places them by relatedness, `interaction` moves and highlights them, and `drawing` paints them. A WebGL shader colors the cloud, with a plain version for browsers without WebGL 2. The places are kept in the browser, so a new subject leaves the others where they are. The sliders are saved to the account.

## Learning

1. The learner names a subject or asks a question.
2. A whole sentence is first turned into the name of its subject.
3. The subject is looked up on Wikipedia, first in the language the learner chose and then in the language of the server, and on the web when the learner chose a model that searches. The best passages are selected.
4. The tutor receives the passages, the why chain so far, the known subjects and the known categories.
5. It answers with a lesson: an explanation, how deep it goes, a summary, one to three category paths, how broad the subject is, related subjects, cards to practice, exercises and tools to try out. The request decides how it teaches, so languages work like any other subject.
6. Citations are kept only when their quote is literally in the source.
7. The lesson is saved in one transaction. A related concept the learner learns already points to the chapter or lesson that teaches it. A new one stays a suggestion below the lesson, and becomes a subject in the graph when the learner opens it.

A subject that points to another place opens there, until the learner chooses to learn it separately. The tutor decides with a numbered list of chapters and lessons. In the settings the learner can let the model compare all suggestions with that list again.

The tools (graphs, matrices, formulas, chemical equations) calculate in the browser, in `frontend/src/tools`. The language model only chooses the inputs, and which tools are useful for the subject. The others stay hidden.

When the learner chose a model for it, a lesson can also ask for a tool that does not exist yet. A background task lets that model program it, and only sees what the tool is for, not the values of the lesson. The code runs in a sandboxed frame without access to the page, the account or web requests. A tool that stops with an error is repaired once, and after that only stops in the lesson where it fails. Later lessons of the same learner can use the tool again.

A tool can save its progress, such as the row reached in a knitting pattern, at most 50 kB for each lesson that uses it and for its example. The page around the frame stores it, and gives it back at the next start. Progress stays when a tool is changed and is never shared.

Learners can attach images and files to a question. The browser turns PDFs, office documents and text files into text, and scanned pages into images, so files work with every model. The text becomes a source of the subject, and the original file never reaches the server. Follow-up questions see the files of the earlier questions. When they are too long for the model, the passages that fit the question best are chosen. Removing a file keeps only the passages that a lesson quotes.

Every learner has their own list of tools, and can ask for changes, undo the last one or remove a tool. A learner can offer a tool to everyone. That stores a readable copy for the administrators, who can share it. Tools that are not offered stay private. A shared tool is copied to the list of each learner whose lesson uses it, so changes by one learner or a newer shared version never alter the lessons of others.

The first lesson of a subject or chapter also says whether a video would teach something the text cannot. Only then does the search for videos start by itself. Follow-up questions never start it, but the learner can always ask for a video. A model that searches the web then looks on YouTube. The application reads the title, description and length of each one from YouTube, which also shows whether it still exists. The model then keeps at most two that explain this very lesson, and often none.

Exercises appear below the explanation. The server checks most answers itself, and the language model grades the open ones. Quizzes work the same way.

When the learner chose a model for it, a background task checks each lesson once, with its cards and exercises. The learner can also have a lesson checked with a button, which uses the model that teaches when none was chosen. Every paragraph and every text of a card or exercise has a number. The model lists the number and an exact quote with its replacement, and a correction is only applied when the quote appears exactly once in that text and the model confirms it in a second comparison. The old texts are kept, so a correction can be undone. Correcting an exercise clears the answer of the learner. A failed check is tried again later, at most five times or when a model is chosen again, and pauses the checks for a while.

An inquiry either goes deeper or reaches a foundation: a definition, axiom, empirical fact or open question.

A learner can also start with a plan. The planner compares published curricula with what the learner wants, and outlines chapters in an order that leads to understanding. A chapter is taught when it is opened, with the plan and earlier questions as context. The plan is a guide: chapters can be opened in any order, edited or removed, and changing the wish only replaces chapters that were never opened. Passing the test of a chapter marks it as understood.

## Privacy

Every learner has a random key that encrypts what they write and receive: subjects, lessons, sources, notes, images, tools, progress and API keys. The key is only stored locked, once with the password, once with the recovery code, and once with each session and access token. The server knows none of these four, only hashes. A password reset by an administrator therefore opens nothing without the recovery code.

`Private<T>` in `backend/src/privacy` encrypts a column while saving and decrypts it while loading, with the key of the current request. Without a key both fail. Because PostgreSQL only sees encrypted bytes, sorting, searching and ranking happen in Rust, and a keyed fingerprint keeps names unique.

Checking lessons and making tools needs the key too. The server remembers it in memory for an hour after the last request, or until the learner logs out.

The language models that administrators share are the exception: their keys are stored readable, because every allowed learner uses them. Learners add them in their own settings. Adding one does not select it: until a learner chooses a model, lessons use the default of the administrators when the learner added it, and otherwise the first suitable model. The server checks access and the task when work with a model starts, and `RequestAllowance` counts each request before it is sent. When a model also gives lessons, background work stops at half of its limit, so there are requests left for learning.

Emails, dates, results of reviews, the number of subjects and who may use the shared models and how often they did stay readable, as do offered tools. A language model receives the questions, lessons, images and files it needs. Someone who changes the running server can still read what learners do from then on.

## Database changes

Queries are checked at compile time against the saved schema data in `backend/.sqlx`. After changing a query or migration, run this in `backend`:

```sh
cargo install sqlx-cli --no-default-features --features rustls,postgres
sqlx migrate run
cargo sqlx prepare -- --all-targets
```

## MCP

Create an access token in the settings, then connect an assistant to `/mcp` with the header `Authorization: Bearer <token>`. It can read the graph, search and add sources, and save lessons.
