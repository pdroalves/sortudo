# syntax=docker/dockerfile:1

# ---- Frontend build stage ----
# Builds frontend/dist from source so the image is reproducible in CI
# (frontend/dist is gitignored and not present in a clean checkout).
FROM node:22-bookworm-slim AS frontend
WORKDIR /fe
COPY frontend/package.json ./
RUN npm install
COPY frontend/ ./
RUN npm run build

# ---- Rust build stage ----
FROM rust:1-bookworm AS builder

# Build deps for leptess (Tesseract/Leptonica bindings via bindgen) and reqwest (OpenSSL)
RUN apt-get update && apt-get install -y --no-install-recommends \
        libleptonica-dev \
        libtesseract-dev \
        clang \
        libclang-dev \
        pkg-config \
        libssl-dev \
        build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Cache dependencies: copy manifests, build a stub, then the real sources.
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs \
    && echo '' > src/lib.rs \
    && cargo build --release 2>/dev/null || true
RUN rm -rf src

COPY src ./src
# Askama reads template files at compile time (default dir: ./templates).
COPY templates ./templates
# Touch sources so cargo rebuilds the real binary after the stub.
RUN touch src/main.rs src/lib.rs && cargo build --release

# ---- Runtime stage ----
FROM debian:bookworm-slim

# Runtime libs: Tesseract + Portuguese language data, Leptonica, OpenSSL, CA certs.
RUN apt-get update && apt-get install -y --no-install-recommends \
        tesseract-ocr \
        tesseract-ocr-por \
        libtesseract5 \
        libleptonica-dev \
        libssl3 \
        ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Application binary and the assets it serves (paths are relative to WORKDIR).
COPY --from=builder /build/target/release/sortudo /usr/local/bin/sortudo
COPY templates ./templates
COPY --from=frontend /fe/dist ./frontend/dist
# /static is served via ServeDir but ships empty; ensure the dir exists.
RUN mkdir -p static

# Seed database — copied into the data volume on first start if none exists.
COPY lottery.db /app/seed/lottery.db
COPY docker-entrypoint.sh /usr/local/bin/docker-entrypoint.sh
RUN chmod +x /usr/local/bin/docker-entrypoint.sh

ENV DATABASE_URL="sqlite:/data/lottery.db?mode=rwc" \
    SERVER_HOST="0.0.0.0" \
    SERVER_PORT="3000" \
    RUST_LOG="info"

EXPOSE 3000
VOLUME ["/data"]

ENTRYPOINT ["/usr/local/bin/docker-entrypoint.sh"]
CMD ["sortudo"]
