# Graph Learning

Learn any subject by asking why. Every subject you meet becomes a node in your own private knowledge graph, taught by the language model you choose.

- [Architecture](docs/architecture.md)
- [Code style](docs/code-style.md)
- [Production](docs/production.md)

## Development

Requires Rust, Node.js and Docker or Podman with Compose.

```sh
./start_development.sh
```

To include a free [local model](docs/local-model.md):

```sh
./start_development.sh local-model
```

When [Claude Code](https://claude.com/claude-code) is installed, you can choose it as a language model in the settings.

To hear practice cards on Linux, install `speech-dispatcher` and `espeak-ng` and restart the browser. Other systems bring their own voices.

- Application: http://localhost:5173
- Administration: http://localhost:5174
- Database viewer: http://localhost:8081 (user, password and database: `graph_learning`)

Create an administrator:

```sh
(cd backend && cargo run -- create-administrator you@example.com)
```

Run the checks:

```sh
(cd backend && cargo test)
(cd frontend && npm test && npm run check)
```

## Production

```sh
echo "DATABASE_PASSWORD=$(openssl rand -hex 32)" >> .env
echo "ENCRYPTION_KEY=$(openssl rand -hex 32)" >> .env
docker compose -f compose.production.yml up -d --build
```

## License

[GPL-3.0](LICENSE)
