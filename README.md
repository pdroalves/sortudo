# Sortudo - Brazilian Lottery Monitoring Application

A Rust-based application that monitors Brazilian lotteries (Mega-Sena and LotoFácil), providing real-time results, historical data, statistics analysis, OCR-based ticket verification, and manual ticket checking.

## Features

### Dashboard
- View the latest lottery results with winning numbers displayed as lottery balls
- See countdown to the next draw
- Check if the prize accumulated and the estimated next jackpot
- Support for multiple lottery games (Mega-Sena, LotoFácil)

### Historical Results
- Browse all lottery results since the beginning
- Paginated view with search functionality
- Search by contest number or specific numbers
- Client-side caching for faster navigation

### Statistics Analysis
- **Number Heatmap**: Visual representation of number frequency across all draws
- **Most Frequent Numbers**: Top numbers that appear most often
- **Least Frequent Numbers**: Numbers that appear least often
- **Cold Numbers**: Numbers that haven't appeared for the longest time
- **Hot Numbers**: Numbers appearing frequently in recent draws
- **Even/Odd Ratio**: Distribution of even vs odd numbers
- **High/Low Ratio**: Distribution of high vs low numbers
- **Most Common Pairs**: Number pairs that appear together most often

### Ticket Verification
- **OCR Mode**: Upload a photo of your lottery ticket for automatic number extraction
- **Manual Entry**: Enter numbers manually for any contest (past or future)
- Compare your numbers against any historical contest
- Visual feedback showing matched and unmatched numbers
- Save tickets in browser localStorage for future reference
- Automatic checking for future draws when results become available

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Sortudo Application                       │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌───────────────┐  ┌───────────────┐  ┌───────────────┐   │
│  │   Scheduler   │  │  Axum Server  │  │ Tesseract OCR │   │
│  │  (tokio-cron) │  │   (Web UI)    │  │  (leptess)    │   │
│  └───────┬───────┘  └───────┬───────┘  └───────────────┘   │
│          │                  │                               │
│          ▼                  ▼                               │
│  ┌───────────────────────────────────────┐                 │
│  │          SQLite Database              │                 │
│  │  (results, statistics, saved_tickets) │                 │
│  └───────────────────────────────────────┘                 │
│                                                             │
└─────────────────────────────────────────────────────────────┘
          │                           ▲
          ▼                           │
┌─────────────────┐           ┌───────────────┐
│   Caixa API     │           │  Web Browser  │
│ (lottery data)  │           │    (user)     │
└─────────────────┘           └───────────────┘
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| Language | Rust |
| Web Framework | Axum 0.7 |
| Database | SQLite (sqlx) |
| Templates | Askama + HTMX |
| Styling | Tailwind CSS |
| OCR | Tesseract (leptess) |
| Scheduler | tokio-cron-scheduler |
| HTTP Client | reqwest |
| Desktop App | Tauri |
| Packaging | Snapcraft |

## Requirements

### System Dependencies

```bash
# Ubuntu/Debian
sudo apt-get update
sudo apt-get install -y \
    tesseract-ocr \
    tesseract-ocr-por \
    libtesseract-dev \
    libleptonica-dev \
    pkg-config \
    libssl-dev \
    build-essential
```

### Rust

Install Rust via rustup:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

## Building and Running

### Quick Start (Development)

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd Lottery
   ```

2. **Install system dependencies**:
   ```bash
   sudo apt-get install -y tesseract-ocr tesseract-ocr-por libtesseract-dev libleptonica-dev pkg-config libssl-dev build-essential
   ```

3. **Build the project**:
   ```bash
   cargo build --release
   ```

4. **Run the application**:
   ```bash
   # Option 1: Use the run script
   ./run.sh

   # Option 2: Run directly
   ./target/release/sortudo

   # Option 3: Run in development mode
   cargo run
   ```

5. **Access the web interface**:
   Open http://localhost:3000 in your browser

### Building for Production

```bash
# Build release binary
cargo build --release

# The binary will be at: target/release/sortudo
```

### Running as a Systemd Service

1. **Install the service**:
   ```bash
   sudo ./install.sh
   ```

2. **Manage the service**:
   ```bash
   # Start the service
   sudo systemctl start sortudo

   # Stop the service
   sudo systemctl stop sortudo

   # Check status
   sudo systemctl status sortudo

   # View logs
   sudo journalctl -u sortudo -f

   # Enable auto-start on boot
   sudo systemctl enable sortudo
   ```

3. **Uninstall the service**:
   ```bash
   sudo ./uninstall.sh
   ```

### Building as a Snap Package

```bash
# Install snapcraft if not already installed
sudo snap install snapcraft --classic

# Build the snap
cd snap
snapcraft

# Install the snap
sudo snap install sortudo_0.1.0_amd64.snap --dangerous
```

### Building as a Desktop App (Tauri)

```bash
# Install Tauri CLI dependencies
# See: https://tauri.app/v1/guides/getting-started/prerequisites

# Build the desktop app
cd src-tauri
cargo build --release

# The app will be in: src-tauri/target/release/sortudo
```

## Configuration

Environment variables can be set via `.env` file or system environment:

```env
# Database configuration
DATABASE_URL=sqlite:lottery.db?mode=rwc

# Server configuration
SERVER_HOST=127.0.0.1
SERVER_PORT=3000

# Logging level
RUST_LOG=info
```

Default values are used if not specified.

## Project Structure

```
sortudo/
├── Cargo.toml              # Rust dependencies
├── src/
│   ├── main.rs             # Application entry point
│   ├── lib.rs              # Library entry point (for Tauri)
│   ├── config.rs           # Environment configuration
│   ├── scheduler.rs        # Background job scheduler
│   ├── db/
│   │   ├── mod.rs
│   │   ├── models.rs       # Database models (GameType, LotteryResult, etc.)
│   │   └── repository.rs   # Database operations
│   ├── lottery/
│   │   ├── mod.rs
│   │   ├── fetcher.rs      # Caixa API client
│   │   └── statistics.rs  # Statistical calculations
│   ├── ocr/
│   │   ├── mod.rs
│   │   └── ticket_reader.rs # OCR processing
│   └── web/
│       ├── mod.rs
│       ├── handlers.rs     # Request handlers
│       ├── routes.rs       # Route definitions
│       └── templates.rs    # Template structs
├── src-tauri/              # Tauri desktop app
├── templates/              # HTML templates
│   ├── base.html           # Base layout
│   ├── game_selection.html # Game selection landing page
│   ├── index.html          # Dashboard
│   ├── history.html        # Results history
│   ├── statistics.html     # Statistics page
│   ├── ticket.html         # Ticket checker
│   └── contest_detail.html # Contest details
├── snap/                   # Snap package configuration
├── sortudo.service         # systemd unit file
├── install.sh              # Installation script
├── uninstall.sh            # Uninstallation script
└── run.sh                  # Development launch script
```

## API Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/` | GET | Game selection page or dashboard (with `?game=megasena` or `?game=lotofacil`) |
| `/history` | GET | Paginated history (supports `?page=N&search=term&game=...`) |
| `/stats` | GET | Statistics page (requires `?game=...`) |
| `/ticket` | GET | Ticket checker page (requires `?game=...`) |
| `/ticket/check` | POST | Submit ticket for OCR checking |
| `/ticket/check-manual` | POST | Submit manually entered ticket |
| `/api/contest/:game/:id` | GET | Get specific contest details |

## How It Works

### Data Synchronization

1. On first startup, the service backfills all historical results for all supported games
2. The scheduler runs:
   - Every 30 minutes during draw days (game-specific schedules)
   - Daily at 10:00 for catch-up on missed results
3. New results are automatically stored in the SQLite database
4. Statistics are recalculated with each new result

### Ticket Checking

**OCR Mode**:
1. User uploads a photo of their lottery ticket
2. Image is preprocessed (grayscale, thresholding, deskew)
3. Tesseract OCR extracts text from the image
4. Regex patterns find valid lottery numbers and contest ID
5. Numbers are compared against the selected contest
6. Results show matched and unmatched numbers visually

**Manual Entry Mode**:
1. User selects a contest (past or future)
2. User enters numbers manually (6-15 for Mega-Sena, 15-20 for LotoFácil)
3. For past contests: immediate comparison and results
4. For future contests: ticket is saved and automatically checked when results become available

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test module
cargo test db::tests
cargo test lottery::tests
cargo test ocr::tests
cargo test web::tests
```

## License

MIT License - Feel free to use and modify as needed.

## Acknowledgments

- Data provided by Caixa Econômica Federal
- Tesseract OCR by Google
- Built with Rust and love for the Brazilian lottery community

---

## Vibe Coded

This application was vibe coded - built with passion, creativity, and a focus on delivering a great user experience. The development process prioritized intuitive design, smooth interactions, and making lottery monitoring both functional and enjoyable.
