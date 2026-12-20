#!/usr/bin/env bash
# One-command dev stack: builds and starts the server + browser client.
#   scripts/dev.sh             (builds, starts both, opens the browser)
#   NO_OPEN=1 scripts/dev.sh   (same, without opening a browser tab)
#   PORT=3001 VITE_PORT=5175 scripts/dev.sh   (port overrides)
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${PORT:-3001}"
VITE_PORT="${VITE_PORT:-5175}"
LOG_DIR="${TMPDIR:-/tmp}"
# Honor an externally configured cargo target dir; pin the binary path to it.
TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/server/target}"
export CARGO_TARGET_DIR="$TARGET_DIR"

command -v cargo >/dev/null || { echo "error: cargo not in PATH" >&2; exit 1; }
command -v lsof >/dev/null || { echo "error: lsof not in PATH (port cleanup and readiness need it)" >&2; exit 1; }
for p in "$PORT" "$VITE_PORT"; do
  case "$p" in ''|*[!0-9]*) echo "error: '$p' is not a valid TCP port (PORT/VITE_PORT)" >&2; exit 1;; esac
  pnum="$((10#$p))"
  (( 1 <= pnum && pnum <= 65535 )) || { echo "error: '$p' is outside the TCP port range" >&2; exit 1; }
done
[[ "$PORT" != "$VITE_PORT" ]] || { echo "error: PORT and VITE_PORT must differ" >&2; exit 1; }

free_port() {
  local pids pnum i
  pnum="$((10#$1))"
  pids=$(lsof -t -iTCP:"$pnum" -sTCP:LISTEN 2>/dev/null || true)
  # A stale binary still listening would serve old code and lie.
  [[ -n "$pids" ]] && kill $pids 2>/dev/null || true
  for i in $(seq 1 20); do
    lsof -nP -iTCP:"$pnum" -sTCP:LISTEN >/dev/null 2>&1 || return 0
    sleep 0.25
  done
  return 1
}

wait_port() {
  local i
  for i in $(seq 1 120); do
    lsof -nP -iTCP:"$((10#$1))" -sTCP:LISTEN >/dev/null 2>&1 && return 0
    sleep 0.5
  done
  return 1
}

free_port "$PORT" || { echo "error: :$PORT still busy after cleanup" >&2; exit 1; }
free_port "$VITE_PORT" || { echo "error: :$VITE_PORT still busy after cleanup" >&2; exit 1; }

echo "» building server…"
( cd server && cargo build -p rustlands-server )

if [[ ! -d client/node_modules/vite ]]; then
  echo "» installing client deps…"
  npm --prefix client install --no-audit --no-fund
fi

echo "» starting server on :$PORT (log: ${LOG_DIR%/}/rustlands-server.log)"
SERVER_LOG="$(mktemp "$LOG_DIR/rustlands-server.XXXXXXXX")"
( cd server && PORT="$PORT" exec "$TARGET_DIR/debug/rustlands-server" ) >"$SERVER_LOG" 2>&1 &
SERVER_PID=$!
cleanup() {
  [[ -n "${SERVER_PID:-}" ]] && kill "$SERVER_PID" 2>/dev/null || true
  [[ -n "${VITE_PID:-}" ]] && kill "$VITE_PID" 2>/dev/null || true
  free_port "$PORT" || true
  free_port "$VITE_PORT" || true
}
trap cleanup EXIT INT TERM
wait_port "$PORT" || { echo "error: server did not come up on :$PORT (see $SERVER_LOG)" >&2; exit 1; }

echo "» starting client on :$VITE_PORT (WS → ws://localhost:$PORT/ws)"
( cd client && VITE_WS_URL="ws://localhost:$PORT/ws" npx vite --port "$VITE_PORT" --strictPort ) &
VITE_PID=$!

if wait_port "$VITE_PORT"; then
  echo "» ready — server :$PORT · client http://localhost:$VITE_PORT · Ctrl-C stops both"
  if [[ "${NO_OPEN:-0}" != "1" ]]; then
    if command -v open >/dev/null 2>&1; then
      open "http://localhost:$VITE_PORT" || true
    elif command -v xdg-open >/dev/null 2>&1; then
      xdg-open "http://localhost:$VITE_PORT" || true
    else
      echo "(no browser opener found; open http://localhost:$VITE_PORT yourself)" >&2
    fi
  fi
  wait "$VITE_PID"
else
  echo "error: client did not come up on :$VITE_PORT" >&2
  exit 1
fi
