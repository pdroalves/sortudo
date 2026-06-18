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

# Check for required system libraries
MISSING_DEPS=()
for dep in libleptonica-dev libtesseract-dev tesseract-ocr tesseract-ocr-por libclang-dev build-essential pkg-config; do
    if ! dpkg -s "$dep" &> /dev/null; then
        MISSING_DEPS+=("$dep")
    fi
done

if [ ${#MISSING_DEPS[@]} -ne 0 ]; then
    echo -e "${RED}Missing system dependencies: ${MISSING_DEPS[*]}${NC}"
    echo ""
    echo -e "You can install them manually:"
    echo -e "  ${YELLOW}sudo apt-get install -y ${MISSING_DEPS[*]}${NC}"
    echo ""
    echo -e "Or run the full installer which handles all dependencies:"
    echo -e "  ${YELLOW}sudo ./install.sh${NC}"
    exit 1
fi

# Compile the app
echo -e "${BLUE}Compiling backend (this may take a few minutes on first build)...${NC}"
BUILD_LOG=$(mktemp)
if cargo build --release 2>&1 | tee "$BUILD_LOG"; then
    echo -e "${GREEN}Backend build completed successfully!${NC}"
else
    echo ""
    echo -e "${RED}Build failed!${NC}"
    if grep -qi "file not found\|could not find\|cannot find\|pkg-config\|library not found\|not found" "$BUILD_LOG"; then
        echo -e "${YELLOW}It looks like a system library might be missing.${NC}"
        echo -e "Try running the installer to set up all dependencies:"
        echo -e "  ${YELLOW}sudo ./install.sh${NC}"
        echo ""
        echo -e "Or install them manually:"
        echo -e "  ${YELLOW}sudo apt-get install -y tesseract-ocr tesseract-ocr-por libtesseract-dev libleptonica-dev libclang-dev build-essential pkg-config${NC}"
    fi
    rm -f "$BUILD_LOG"
    exit 1
fi
rm -f "$BUILD_LOG"

# Build frontend if Node.js is available
if command -v npm &> /dev/null || [ -s "$HOME/.nvm/nvm.sh" ]; then
    # Load nvm if needed
    if ! command -v npm &> /dev/null && [ -s "$HOME/.nvm/nvm.sh" ]; then
        export NVM_DIR="$HOME/.nvm"
        . "$NVM_DIR/nvm.sh"
    fi

    if [ -f "frontend/package.json" ]; then
        echo -e "${BLUE}Building frontend...${NC}"
        if [ ! -d "frontend/node_modules" ]; then
            npm install --prefix frontend 2>&1 | tail -1
        fi
        if npm run build --prefix frontend 2>&1 | tail -3; then
            echo -e "${GREEN}Frontend build completed!${NC}"
        else
            echo -e "${YELLOW}Frontend build failed, falling back to legacy templates${NC}"
        fi
    fi
else
    echo -e "${YELLOW}Node.js not found, using legacy templates. Install Node.js for the modern UI.${NC}"
fi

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

