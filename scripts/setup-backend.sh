#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

for command_name in cargo docker openssl; do
    command -v "$command_name" >/dev/null || {
        echo "Missing dependency: $command_name"
        exit 1
    }
done

if [[ ! -e backend/.env ]]; then
    umask 077

    JWT_SECRET="$(openssl rand -hex 32)"
    OTP_SECRET="$(openssl rand -hex 32)"

    sed \
        -e "s/^JWT_SECRET=.*/JWT_SECRET=$JWT_SECRET/" \
        -e "s/^OTP_SECRET=.*/OTP_SECRET=$OTP_SECRET/" \
        backend/.env.example > backend/.env

    echo "Created backend/.env with development secrets."
else
    echo "Preserving existing backend/.env."
fi

docker compose up -d --wait --wait-timeout 180 </dev/null

cd backend

cargo build --locked

echo
echo "Backend dependencies are ready."
echo "Start the API with:"
echo "cd backend && cargo run --locked"
