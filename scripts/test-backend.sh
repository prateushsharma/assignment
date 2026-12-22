#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT/backend"

for command_name in cargo docker curl openssl python3; do
    command -v "$command_name" >/dev/null || {
        echo "Missing dependency: $command_name"
        exit 1
    }
done

docker info >/dev/null

cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked

PG_ID=""
REDIS_ID=""
API_PID=""

cleanup() {
    if [[ -n "$API_PID" ]]; then
        kill -TERM "$API_PID" 2>/dev/null || true
        wait "$API_PID" 2>/dev/null || true
    fi

    if [[ -n "$PG_ID" ]]; then
        docker rm -fv "$PG_ID" >/dev/null 2>&1 || true
    fi

    if [[ -n "$REDIS_ID" ]]; then
        docker rm -fv "$REDIS_ID" >/dev/null 2>&1 || true
    fi
}

trap cleanup EXIT

PG_ID=$(docker run -d \
    -e POSTGRES_USER=assignment \
    -e POSTGRES_PASSWORD=assignment_test \
    -e POSTGRES_DB=assignment_test \
    -p 127.0.0.1::5432 \
    postgres:17-alpine </dev/null)

REDIS_ID=$(docker run -d \
    -p 127.0.0.1::6379 \
    redis:7-alpine </dev/null)

PG_PORT=$(docker port "$PG_ID" 5432/tcp | awk -F: '{print $NF}')
REDIS_PORT=$(docker port "$REDIS_ID" 6379/tcp | awk -F: '{print $NF}')

PG_READY=false

for attempt in $(seq 1 60); do
    if docker exec "$PG_ID" \
        pg_isready -h 127.0.0.1 \
        -U assignment -d assignment_test \
        >/dev/null 2>&1; then
        PG_READY=true
        break
    fi

    sleep 1
done

[[ "$PG_READY" == "true" ]] || {
    echo "Temporary PostgreSQL failed to start."
    exit 1
}

API_PORT=$(python3 -c '
import socket
with socket.socket() as sock:
    sock.bind(("127.0.0.1", 0))
    print(sock.getsockname()[1])
')

export APP_ADDR="127.0.0.1:$API_PORT"
export TEST_API_URL="http://$APP_ADDR"
export APP_ENV=development

export DATABASE_URL="postgres://assignment:assignment_test@127.0.0.1:$PG_PORT/assignment_test"
export DATABASE_MAX_CONNECTIONS=5
export REDIS_URL="redis://127.0.0.1:$REDIS_PORT/"

export ADMIN_PASSWORD='Admin@12345'
export STAFF_PASSWORD='James@12345'

JWT_SECRET="$(openssl rand -hex 32)"
OTP_SECRET="$(openssl rand -hex 32)"

export JWT_SECRET OTP_SECRET
export RUST_LOG=warn

TARGET_DIR=$(cargo metadata \
    --format-version 1 \
    --no-deps |
    python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')

"$TARGET_DIR/debug/backend" </dev/null &
API_PID=$!

READY=false

for attempt in $(seq 1 30); do
    if ! kill -0 "$API_PID" 2>/dev/null; then
        echo "Test backend exited during startup."
        exit 1
    fi

    if curl -fsS --max-time 4 \
        "$TEST_API_URL/ready" \
        >/dev/null 2>&1; then
        READY=true
        break
    fi

    sleep 1
done

[[ "$READY" == "true" ]] || {
    echo "Test backend failed its readiness check."
    exit 1
}

python3 tests/workflow.py

echo
echo "All backend checks passed."
