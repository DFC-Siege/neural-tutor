# Neural Tutor

Learn any subject by asking why. Every subject you meet becomes a node in your own private knowledge graph, taught by the language model you choose.

- [Architecture](docs/architecture.md)
- [Code style](docs/code-style.md)
- [Production](docs/production.md)
- [Android app](docs/android.md)

## Development

| Dependency | Needed for |
| --- | --- |
| [Rust](https://rustup.rs) | The backend |
| [Node.js](https://nodejs.org) | The frontend |
| [Docker](https://docs.docker.com/get-docker/) or [Podman](https://podman.io), with Compose | The database, local model and voices |
| [Claude Code](https://claude.com/claude-code) | Optional: use it as a language model |
| [Kokoro](docs/voices.md) | Optional: natural voices, 3.3 GB, started by the script |
| `speech-dispatcher` and `espeak-ng` | Optional, only on Linux: basic voices for other languages, such as Dutch |

```sh
./start_development.sh
```

To include a free [local model](docs/local-model.md), natural [voices](docs/voices.md), or both:

```sh
./start_development.sh local-model voices
```

When Claude Code is installed, you can choose it as a language model in the settings.

- Application: http://localhost:5173
- Administration: http://localhost:5174
- Database viewer: http://localhost:8081 (user, password and database: `neural_tutor`)

Create an administrator:

```sh
(cd backend && cargo run -- create-administrator you@example.com)
```

Registration starts closed. Open it under Settings in the administration, or add a user there.

Run the checks:

```sh
./check_code_style.sh
(cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
(cd frontend && npm run format:check && npm run lint && npm run check && npm test)
```

GitHub runs the same checks on `main` and on every pull request. It also looks for vulnerable dependencies, leaked secrets and unsafe code, every week as well.

## Production

```sh
echo "DATABASE_PASSWORD=$(openssl rand -hex 32)" >> .env
docker compose -f compose.production.yml up -d --build
```

On NixOS, use the [flake](docs/production.md#nixos).

## License

[GPL-3.0](LICENSE)
