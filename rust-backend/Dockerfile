# Stage 1: Recipe planner (cargo-chef)
# We use cargo-chef to heavily cache our Rust dependencies. 
# This turns a 20-minute build into a 1-minute build if only source code changed!
FROM rust:1.77-slim AS chef
RUN cargo install cargo-chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Stage 2: Cacher & Builder
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build dependencies - this is the caching layer!
RUN cargo chef cook --release --recipe-path recipe.json
# Build application
COPY . .
# We pass the service name as an argument so this single Dockerfile can build EVERY microservice
ARG SERVICE_NAME
RUN cargo build --release -p ${SERVICE_NAME}

# Stage 3: Runtime
# We use a tiny base image to keep the final container size under 50MB
FROM debian:bookworm-slim AS runtime
WORKDIR /app
# Install OpenSSL (required for reqwest/HTTPS calls)
RUN apt-get update && apt-get install -y libssl3 ca-certificates && rm -rf /var/lib/apt/lists/*

ARG SERVICE_NAME
# Copy the compiled binary from the builder stage
COPY --from=builder /app/target/release/${SERVICE_NAME} /usr/local/bin/app

# The entrypoint runs our binary
CMD ["app"]
