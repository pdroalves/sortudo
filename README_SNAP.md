# Building and Installing the Snap Package

## Prerequisites

1. Install snapcraft:
```bash
sudo snap install snapcraft --classic
```

2. Install build dependencies:
```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libssl-dev \
    tesseract-ocr tesseract-ocr-por libtesseract-dev libleptonica-dev \
    libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
```

## Building the Snap

1. Build the snap package:
```bash
cd snap
snapcraft
```

This will create `loteria-brasil_0.1.0_amd64.snap`

## Installing the Snap

```bash
sudo snap install loteria-brasil_0.1.0_amd64.snap --dangerous
```

Or for development:
```bash
sudo snap install loteria-brasil_0.1.0_amd64.snap --devmode
```

## Running

After installation, you can run the app with:
```bash
loteria-brasil
```

Or find it in your application menu as "Loteria Brasil".

## Data Persistence

All data (database, saved tickets, cached history) is stored in:
- `~/snap/loteria-brasil/current/` (for snap user data)

The app uses browser localStorage for ticket history, which is automatically persisted within the snap's confinement.

