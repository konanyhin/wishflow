#!/usr/bin/env sh
set -eu

# Run database migrations automatically on container boot
wishflow migrate --force

# Run scheduled tasks (daily exchange rates, demo reset) alongside the server
(
    while :; do
        wishflow schedule:work || true
        sleep 5
    done
) &

# Start the web server bound to all interfaces inside the container
exec wishflow serve --host "${APP_HOST:-0.0.0.0}" --port "${APP_PORT:-8000}"
