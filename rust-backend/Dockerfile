# Stage 1: Recipe planner (cargo-chef)
FROM rust:1.83-slim-bookworm AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Stage 2: Cacher & Builder
FROM chef AS builder
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
ARG SERVICE_NAME
RUN cargo build --release -p ${SERVICE_NAME}

# Stage 3: Minimal Non-Root Runtime
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends libssl3 ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 appuser \
    && useradd --system --uid 10001 --gid appuser --home-dir /app --shell /usr/sbin/nologin appuser
WORKDIR /app
ARG SERVICE_NAME
ARG SERVICE_PORT=3007
ENV SERVICE_PORT=${SERVICE_PORT}
COPY --from=builder /app/target/release/${SERVICE_NAME} /usr/local/bin/app
RUN chown -R appuser:appuser /app
USER appuser
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:${SERVICE_PORT}/healthz || exit 1
CMD ["app"]
