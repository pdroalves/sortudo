#!/bin/sh
set -e

# Seed the SQLite database on first run so the UI has history immediately.
# The app also self-populates from the Caixa API, and creates the schema
# (CREATE TABLE IF NOT EXISTS) on startup either way.
if [ ! -f /data/lottery.db ] && [ -f /app/seed/lottery.db ]; then
    echo "Seeding /data/lottery.db from bundled snapshot..."
    cp /app/seed/lottery.db /data/lottery.db
fi

exec "$@"
