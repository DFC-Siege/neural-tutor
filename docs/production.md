# Production

## NixOS

Add the flake to the configuration of your server:

```nix
{
  inputs.neural-tutor.url = "github:DFC-Siege/neural-tutor";

  outputs = { nixpkgs, neural-tutor, ... }: {
    nixosConfigurations.your-server = nixpkgs.lib.nixosSystem {
      modules = [
        ./configuration.nix
        neural-tutor.nixosModules.default
        {
          services.neural-tutor = {
            enable = true;
            domain = "learn.example.com";
          };
          security.acme = {
            acceptTerms = true;
            defaults.email = "you@example.com";
          };
          networking.firewall.allowedTCPPorts = [ 80 443 ];
        }
      ];
    };
  };
}
```

This sets up the application, PostgreSQL, and nginx with HTTPS and rate limits. Leave out `domain` to use your own reverse proxy. Then create an administrator:

```sh
sudo neural-tutor create-administrator you@example.com
```

| Option | Meaning |
| --- | --- |
| `settings` | The [settings](#settings) below, such as `settings.WIKIPEDIA_LANGUAGE = "nl"` |
| `environmentFile` | A file with secret settings, such as `SPEECH_API_KEY` |
| `createDatabase` | `true` by default, and needs PostgreSQL 15 or newer. When `false`, set `DATABASE_URL` in the `environmentFile` |
| `claudeCode.enable` | Lets every user run `claude` with the login of the server. Needs `nixpkgs.config.allowUnfree`. Log in once with `sudo -u neural-tutor env HOME=/var/lib/neural-tutor claude`, with `claude` installed |

## Reverse proxy

The application listens on `127.0.0.1:3000`. Put a reverse proxy with HTTPS in front of it, and rate limit `/api/session` and everything under `/api/account` there. Allow requests of 32 MB, for attached files, and answers that take 15 minutes. The NixOS module does all of this when you set a `domain`.

## Administration

The administration panel listens on `127.0.0.1:3001`, with its own accounts. Create the first administrator, on NixOS as shown above and otherwise with:

```sh
docker compose -f compose.production.yml exec application neural_tutor create-administrator you@example.com
```

Use `reset-administrator-password` the same way when someone forgets their password.

A learner who gets a new password from an administrator needs their recovery code to open their lessons, or has to start over. Nobody can open them without it.

Registration is closed on a new installation. Open it under Settings in the panel, or add your own learner account under Users: administrators and learners have separate accounts. In the panel you can also delete users, reset passwords, review tools and add administrators.

You can also share language models with users who have no key of their own. For each model you choose what it may be used for: lessons, searching the web, checking lessons or making tools. Nobody can use a model until you allow it for them on the page with users. Every model has its own monthly limit of requests per user, which you can change for one user. When a model also gives lessons, checking lessons and making tools use at most half of that limit. One model that gives lessons can be the default: learners who added it start with it, until they choose another one.

Everything users ask goes through your account at the provider, and they are told so. These keys cannot be locked with a password, because the server uses them while you are logged out. Anyone with full access to the server, the database or a backup can read them, so use a separate key with a low spending limit.

Keep port 3001 private. From another computer, use a tunnel and open http://localhost:3001:

```sh
ssh -L 3001:localhost:3001 your-server
```

Over plain HTTP, only `localhost` can log in, because the session cookie requires a secure connection.

## Backups

Lessons are encrypted when a learner first logs in after updating to a version with encryption. Until then an administrator who resets their password can still open them, so ask everyone to log in soon after the update. Everyone chooses a new password at that login. Backups from before that moment stay readable, so delete them when you no longer need them.

## Settings

Set these in `.env`, or in `services.neural-tutor.settings` on NixOS:

| Name | Values |
| --- | --- |
| `AUTOMATIC_SOURCES` | `wikipedia` (default) sends the names of subjects to Wikipedia to find sources, `disabled` sends nothing |
| `WIKIPEDIA_LANGUAGE` | `en` (default), `nl`, `de`…, for learners who did not choose a language, and when Wikipedia has nothing in the language they chose |
| `CLAUDE_CODE` | `disabled` (default), or `enabled` to let every user run the `claude` command with the login of the server. Only for a server you alone use |
| `SPEECH_URL`, `SPEECH_API_KEY`, `SPEECH_MODEL`, `SPEECH_VOICE` | The [voice engine](voices.md), none by default |
| `LANGUAGE_MODEL_NETWORK_ACCESS` | `public-only` (default), or `unrestricted` to allow a model on your own network |
