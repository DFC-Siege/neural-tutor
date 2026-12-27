# Code style

## Naming

- Prefer verbose, literal names over short or cute ones: `find_subject_by_title`, not `lookup`.
- Do not abbreviate: `connection`, not `conn`.

## Structure

- Split modules by domain. A domain owns its models, queries and routes.
- Keep dependencies between domains few and in one direction.
- Keep files well under 300 lines, excluding tests.
- Keep directories small. Add a submodule instead of a long list of files.

## Simplicity

- Write the simplest code that solves the current problem.
- No interfaces with one implementation, no factories, no layers that only forward calls.
- Add an abstraction when a second real use exists.

## State

- Model states with enums that carry their own data, so invalid states cannot be represented.
- Avoid boolean flags and optional fields that are only valid in some combinations.
- Parse input into domain types at the edge.

## Formatting

- `cargo fmt` formats the backend, and `npm run format` the frontend.
- `check_code_style.sh` checks the length of files and finds comments.

## Comments

- Do not write comments. Rename or restructure until the code is clear.
- The rare exception is a choice that looks wrong but is not, or truly esoteric code.

## Documentation

- Keep it short and simple. The README only describes, links to `docs/` and lists commands.
