#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

find_compose() {
  if docker compose version >/dev/null 2>&1; then
    compose=(docker compose)
  elif podman-compose --version >/dev/null 2>&1; then
    compose=(podman-compose)
  elif podman compose version >/dev/null 2>&1; then
    compose=(podman compose)
  else
    echo "Install Docker or Podman with Compose first" >&2
    exit 1
  fi
}

start_local_model() {
  local model_name="$1"
  local options=(-f compose.yml --profile local-model)
  if command -v nvidia-ctk >/dev/null; then
    options=(-f compose.yml -f compose.nvidia.yml --profile local-model)
  fi
  "${compose[@]}" "${options[@]}" up -d --wait language_model
  "${compose[@]}" "${options[@]}" exec language_model ollama pull "$model_name"
}

find_compose

case "${1:-}" in
  "") ;;
  local-model) start_local_model "${2:-qwen3.5:4b}" ;;
  *)
    echo "Usage: ./start_development.sh [local-model [model name]]" >&2
    exit 1
    ;;
esac

"${compose[@]}" up -d --wait database database_viewer
[ -f backend/.env ] || cp backend/.env.example backend/.env
npm --prefix frontend install --no-audit --no-fund

if command -v claude >/dev/null; then
  export CLAUDE_CODE="${CLAUDE_CODE:-enabled}"
fi

trap 'kill $(jobs -p) 2>/dev/null' EXIT
(cd backend && exec cargo run) &
backend_process_id=$!
(cd frontend && exec npm run dev) &
frontend_process_id=$!
(cd frontend && exec npm run dev:administration) &

while kill -0 "$backend_process_id" 2>/dev/null && kill -0 "$frontend_process_id" 2>/dev/null; do
  sleep 1
done
