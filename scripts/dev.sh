#!/usr/bin/env bash
# Run the Axum API and the Vite dev server together.
set -euo pipefail

cd "$(dirname "$0")/.."

CARGO="${CARGO:-$(command -v cargo || echo "$HOME/.cargo/bin/cargo")}"

if [ ! -d ui/node_modules ]; then
  echo "→ installing UI dependencies"
  npm --prefix ui install
fi

cleanup() {
  trap - INT TERM EXIT
  kill "$API_PID" 2>/dev/null || true
}
trap cleanup INT TERM EXIT

echo "→ starting API on http://127.0.0.1:3000"
"$CARGO" run -p simmer-server &
API_PID=$!

echo "→ starting Vite on http://127.0.0.1:5173 (proxying /api → :3000)"
npm --prefix ui run dev
