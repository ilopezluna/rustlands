#!/usr/bin/env bash
# One-command dev stack: builds and starts the server + browser client.
#   scripts/dev.sh             (builds, starts both, opens the browser)
#   NO_OPEN=1 scripts/dev.sh   (same, without opening a browser tab)
#   PORT=3001 VITE_PORT=5175 scripts/dev.sh   (port overrides)
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${PORT:-3001}"
VITE_PORT="${VITE_PORT:-5175}"

command -v cargo >/dev/null || { echo "error: cargo not in PATH" >&2; exit 1; }
wait_port() {
  local i
  for i in $(seq 1 120); do
    lsof -nP -iTCP:"$1" -sTCP:LISTEN >/dev/null 2>&1 && return 0
    sleep 0.5
  done
  return 1
}
kill_port() {
  local pids
  pids=$(lsof -t -iTCP:"$1" -sTCP:LISTEN 2>/dev/null || true)
  # A stale binary still listening would serve old code and lie; clear both ports.
  [[ -n "$pids" ]] && kill $pids 2>/dev/null || true
}

kill_port "$PORT"
kill_port "$VITE_PORT"

echo "» building server…"
( cd server && cargo build -p rustlands-server )

if [[ ! -d client/node_modules/vite ]]; then
  echo "» installing client deps…"
  npm --prefix client install --no-audit --no-fund
fi

echo "» starting server on :$PORT (log: ${TMPDIR}/rustlands-server.log)"
( cd server && PORT="$PORT" exec ./target/debug/rustlands-server ) >"${TMPDIR}/rustlands-server.log" 2>&1 &
SERVER_PID=$!
cleanup() {
  kill "$SERVER_PID" "${VITE_PID:-0}" 2>/dev/null || true
  kill_port "$PORT"
  kill_port "$VITE_PORT"
}
trap cleanup EXIT INT TERM
wait_port "$PORT" || { echo "error: server did not come up on :$PORT (see ${TMPDIR}/rustlands-server.log)" >&2; exit 1; }

echo "» starting client on :$VITE_PORT (WS → ws://localhost:$PORT/ws)"
( cd client && VITE_WS_URL="ws://localhost:$PORT/ws" npx vite --port "$VITE_PORT" --strictPort ) &
VITE_PID=$!

if wait_port "$VITE_PORT"; then
  echo "» ready — server :$PORT · client http://localhost:$VITE_PORT · Ctrl-C stops both"
  [[ "${NO_OPEN:-0}" == "1" ]] || { command -v open >/dev/null 2>&1 && open "http://localhost:$VITE_PORT" || true; }
  wait "$VITE_PID"
else
  echo "error: client did not come up on :$VITE_PORT" >&2
  exit 1
fi
