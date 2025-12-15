#!/bin/bash
set -e

echo "=== Sortudo Service Uninstaller ==="

# Check if running as root
if [ "$EUID" -ne 0 ]; then
    echo "Please run as root (use sudo)"
    exit 1
fi

# Stop and disable service
echo "[1/4] Stopping service..."
systemctl stop sortudo.service 2>/dev/null || true
systemctl disable sortudo.service 2>/dev/null || true

# Remove systemd service
echo "[2/4] Removing systemd service..."
rm -f /etc/systemd/system/sortudo.service
systemctl daemon-reload

# Remove files
echo "[3/4] Removing files..."
rm -rf /opt/sortudo

# Ask about data
read -p "Remove Sortudo data in /var/lib/sortudo? (y/N) " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    rm -rf /var/lib/sortudo
    echo "Data removed."
fi

# Ask about user
read -p "Remove sortudo user? (y/N) " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    userdel sortudo 2>/dev/null || true
    echo "User removed."
fi

echo ""
echo "=== Uninstallation Complete ==="

