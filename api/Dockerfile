# syntax=docker/dockerfile:1.7

# ---- builder ----------------------------------------------------------------
FROM rust:1.95-bookworm AS builder

WORKDIR /build

# System deps needed to build the crate (openssl for reqwest, pkg-config to find it).
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        pkg-config \
        libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Cache dependencies separately from the source tree.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src target/release/deps/api*

# Build the real binary. Use offline sqlx data so no live DB is needed at build time.
COPY .sqlx ./.sqlx
COPY migrations ./migrations
COPY src ./src
ENV SQLX_OFFLINE=true
RUN cargo build --release --bin api

# ---- runtime ----------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 app

WORKDIR /app

COPY --from=builder /build/target/release/api /usr/local/bin/api

# Persistent data lives here (fjall cache + SQLite db); mount a volume for it.
RUN mkdir -p /app/data && chown -R app:app /app

USER app

ENV BIND_ADDR=0.0.0.0:3000 \
    DATA_DIRECTORY=/app/data \
    DATABASE_URL=sqlite:///app/data/db.sqlite?mode=rwc \
    RUST_LOG=info

EXPOSE 3000

ENTRYPOINT ["/usr/local/bin/api"]
