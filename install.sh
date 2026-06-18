#!/bin/bash
set -e

echo "=== Sortudo Service Installer ==="

# Check if running as root
if [ "$EUID" -ne 0 ]; then
    echo "Please run as root (use sudo)"
    exit 1
fi

# Install dependencies
echo "[1/7] Installing system dependencies..."
apt-get update
apt-get install -y tesseract-ocr tesseract-ocr-por libtesseract-dev libleptonica-dev libclang-dev build-essential pkg-config

# Create sortudo user if it doesn't exist
echo "[2/7] Creating sortudo user..."
if ! id "sortudo" &>/dev/null; then
    useradd --system --no-create-home --shell /usr/sbin/nologin sortudo
fi

# Create directories
echo "[3/7] Creating directories..."
mkdir -p /opt/sortudo
mkdir -p /var/lib/sortudo
mkdir -p /opt/sortudo/static
mkdir -p /opt/sortudo/templates

# Copy binary
echo "[4/7] Copying binary..."
if [ -f "target/release/sortudo" ]; then
    cp target/release/sortudo /opt/sortudo/
else
    echo "Binary not found. Please build first with: cargo build --release"
    exit 1
fi

# Copy templates, static files, and frontend
echo "[5/7] Copying templates, static files, and frontend..."
cp -r templates/* /opt/sortudo/templates/ 2>/dev/null || true
cp -r static/* /opt/sortudo/static/ 2>/dev/null || true
if [ -d "frontend/dist" ]; then
    mkdir -p /opt/sortudo/frontend/dist
    cp -r frontend/dist/* /opt/sortudo/frontend/dist/
fi

# Set permissions
echo "[6/7] Setting permissions..."
chown -R sortudo:sortudo /opt/sortudo
chown -R sortudo:sortudo /var/lib/sortudo
chmod 755 /opt/sortudo/sortudo

# Install systemd service
echo "[7/7] Installing systemd service..."
cp sortudo.service /etc/systemd/system/
systemctl daemon-reload
systemctl enable sortudo.service

echo ""
echo "=== Installation Complete ==="
echo ""
echo "To start the service:"
echo "  sudo systemctl start sortudo"
echo ""
echo "To check status:"
echo "  sudo systemctl status sortudo"
echo ""
echo "To view logs:"
echo "  sudo journalctl -u sortudo -f"
echo ""
echo "The web interface will be available at:"
echo "  http://localhost:3000"
echo ""

