# Multi-stage production Dockerfile for Rust Axum API
FROM rust:1.85-slim AS builder
WORKDIR /app

# Cache dependencies first
COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs && cargo build --release || true
RUN rm -rf src

# Build real application
COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
RUN useradd -m -u 10001 appuser
WORKDIR /app
COPY --from=builder /app/target/release/pharmaconnect-api /usr/local/bin/pharmaconnect-api
RUN mkdir -p /app/local_storage && chown -R appuser:appuser /app

USER appuser
ENV API_HOST=0.0.0.0
ENV API_PORT=8080
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/health || exit 1

ENTRYPOINT ["/usr/local/bin/pharmaconnect-api"]
