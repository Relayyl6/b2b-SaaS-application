FROM rust:1.83-slim-bookworm AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY rust-backend/ ./rust-backend/
WORKDIR /app/rust-backend
RUN cargo build --release -p analytics

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 appuser \
    && useradd --system --uid 10001 --gid appuser --home-dir /app --shell /usr/sbin/nologin appuser
WORKDIR /app
COPY --from=builder /app/rust-backend/target/release/analytics /usr/local/bin/analytics
RUN chown -R appuser:appuser /app
USER appuser
EXPOSE 3007
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:3007/healthz || exit 1
CMD ["analytics"]
