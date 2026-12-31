#!/usr/bin/env sh
set -eu

# Run database migrations automatically on container boot
wishflow migrate --force

# Start the web server bound to all interfaces inside the container
exec wishflow serve --host "${APP_HOST:-0.0.0.0}" --port "${APP_PORT:-8000}"
