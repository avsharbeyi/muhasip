# syntax=docker/dockerfile:1.7

# Stage 1: Build release binary for muhasip-api (pure-Rust rustls, zero OpenSSL C dependency)
FROM rust:1.85-bookworm AS builder

WORKDIR /workspace

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY tax-data ./tax-data
COPY migrations ./migrations

RUN cargo build --release --locked -p muhasip-api

# Stage 2: Minimal production runtime image
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 muhasip

WORKDIR /app

COPY --from=builder /workspace/target/release/muhasip-api /app/muhasip-api
COPY --from=builder /workspace/tax-data /app/tax-data
COPY --from=builder /workspace/migrations /app/migrations

RUN mkdir -p /app/data/blobs && chown -R muhasip:muhasip /app

USER muhasip

ENV PORT=8080 \
    TAX_DATA_DIR=/app/tax-data \
    RUST_LOG=info,muhasip_api=info

EXPOSE 8080

ENTRYPOINT ["/app/muhasip-api"]
