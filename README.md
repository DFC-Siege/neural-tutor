# Graph Learning

Learn any subject by asking why. Every subject you meet becomes a node in your own private knowledge graph, taught by the language model you choose.

- [Architecture](docs/architecture.md)
- [Code style](docs/code-style.md)
- [Production](docs/production.md)

## Development

Requires Rust, Node.js and Docker or Podman with Compose.

```sh
docker compose up -d
cp backend/.env.example backend/.env
(cd backend && cargo run)
(cd frontend && npm install && npm run dev)
```

- Application: http://localhost:5173
- Database viewer: http://localhost:8081 (user, password and database: `graph_learning`)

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
