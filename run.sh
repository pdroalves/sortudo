#!/bin/bash

# Loteria Brasil - Launch Script
# This script builds and launches the lottery monitoring service

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Get the script directory
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd "$SCRIPT_DIR"

echo -e "${BLUE}╔════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║   Sortudo - Launch Script               ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════╝${NC}"
echo ""

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Error: Rust/Cargo is not installed!${NC}"
    echo "Please install Rust first: https://rustup.rs/"
    exit 1
fi

# Compile the app
cargo build --release
if [ $? -ne 0 ]; then
    echo -e "${RED}Build failed!${NC}"
    exit 1
fi
echo -e "${GREEN}Build completed successfully!${NC}"

# Check if app is already running
if pgrep -f "target/release/sortudo" > /dev/null; then
    echo -e "${YELLOW}Warning: Sortudo appears to be already running!${NC}"
    read -p "Do you want to kill the existing process and start a new one? (y/N): " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        pkill -f "target/release/sortudo" || true
        sleep 1
    else
        echo "Exiting. Please stop the existing process first."
        exit 0
    fi
fi

# Set default environment variables if not set
export DATABASE_URL="${DATABASE_URL:-sqlite:lottery.db?mode=rwc}"
export SERVER_HOST="${SERVER_HOST:-127.0.0.1}"
export SERVER_PORT="${SERVER_PORT:-3000}"
export RUST_LOG="${RUST_LOG:-info}"

echo -e "${GREEN}Starting Sortudo...${NC}"
echo -e "  Database: ${DATABASE_URL}"
echo -e "  Server: http://${SERVER_HOST}:${SERVER_PORT}"
echo -e "  Log Level: ${RUST_LOG}"
echo ""
echo -e "${BLUE}Press Ctrl+C to stop the server${NC}"
echo ""

# Launch the application
exec ./target/release/sortudo

