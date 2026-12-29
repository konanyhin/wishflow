#!/usr/bin/env sh
set -eu

# Run database migrations automatically on container boot
wishflow migrate --force

# Start the web server
exec wishflow serve
