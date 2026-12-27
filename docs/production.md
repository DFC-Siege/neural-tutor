# Production

The application listens on `127.0.0.1:3000`. Put a reverse proxy with HTTPS in front of it, and rate limit `/api/session` and everything under `/api/account` there.

## Administration

The administration panel listens on `127.0.0.1:3001`, with its own accounts. Create the first administrator:

```sh
docker compose -f compose.production.yml exec application neural_tutor create-administrator you@example.com
```

Use `reset-administrator-password` the same way when someone forgets their password.

A learner who gets a new password from an administrator needs their recovery code to open their lessons, or has to start over. Nobody can open them without it.

In the panel you can turn off registration, add or delete users, reset passwords and add administrators.

Keep port 3001 private. From another computer, use a tunnel and open http://localhost:3001:

```sh
ssh -L 3001:localhost:3001 your-server
```

Over plain HTTP, only `localhost` can log in, because the session cookie requires a secure connection.

## Backups

Lessons are encrypted when a learner first logs in after updating to a version with encryption. Until then an administrator who resets their password can still open them, so ask everyone to log in soon after the update. Everyone chooses a new password at that login. Backups from before that moment stay readable, so delete them when you no longer need them.

## Settings

Set these in `.env`:

| Name | Values |
| --- | --- |
| `AUTOMATIC_SOURCES` | `wikipedia` (default) sends the names of subjects to Wikipedia to find sources, `disabled` sends nothing |
| `WIKIPEDIA_LANGUAGE` | `en` (default), `nl`, `de`… |
| `CLAUDE_CODE` | `disabled` (default), or `enabled` to let every user run the `claude` command with the login of this computer. Only for a server you alone use |
| `SPEECH_URL`, `SPEECH_API_KEY`, `SPEECH_MODEL`, `SPEECH_VOICE` | The [voice engine](voices.md), none by default |
| `LANGUAGE_MODEL_NETWORK_ACCESS` | `public-only` (default), or `unrestricted` to allow a model on your own network |
