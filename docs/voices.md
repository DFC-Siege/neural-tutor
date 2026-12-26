# Voices

Practice cards and any text you select in a lesson can be read aloud.

```sh
./start_development.sh voices
```

This runs [Kokoro](https://github.com/remsky/Kokoro-FastAPI) in a container on your own computer. It downloads 3.3 GB the first time and uses about 1.6 GB of memory. No graphics card is needed, and no text leaves your computer.

Kokoro speaks English, Spanish, French, Hindi, Italian, Japanese, Portuguese and Chinese. For other languages, or without Kokoro, the browser uses the voices of your computer. macOS and Windows bring their own. On Linux, install `speech-dispatcher` and `espeak-ng` and restart the browser.

## Production

Add this to `.env`:

```sh
COMPOSE_PROFILES=voices
SPEECH_URL=http://voices:8880/v1
```

## Another voice engine

Any engine with an OpenAI-compatible `/audio/speech` works:

| Name | Value |
| --- | --- |
| `SPEECH_URL` | Its address, such as `https://api.openai.com/v1` |
| `SPEECH_API_KEY` | Its key, when it needs one |
| `SPEECH_MODEL` | `kokoro` (default) |
| `SPEECH_VOICE` | One voice for every language. By default, a Kokoro voice is chosen for each language |
