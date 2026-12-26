# Production

The application listens on `127.0.0.1:3000`. Put a reverse proxy with HTTPS in front of it, and rate limit `/api/session` and `/api/account` there.

Keep a backup of `ENCRYPTION_KEY`. Without it, saved language model connections cannot be read.

| Variable | Default | Meaning |
| --- | --- | --- |
| `DATABASE_PASSWORD` | required | Password of the database |
| `ENCRYPTION_KEY` | required | 64 hexadecimal characters that encrypt API keys |
| `LANGUAGE_MODEL_NETWORK_ACCESS` | `public-only` | Use `unrestricted` to allow models on your own network. Only do this when you trust every user |
| `SESSION_COOKIE_SECURITY` | `https-only` | Use `allow-http` to run without HTTPS |
