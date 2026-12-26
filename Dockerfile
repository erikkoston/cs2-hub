# ── Stage 1: chef (dependency layer caching) ──────────────────────────────────
FROM lukemathwalker/cargo-chef:latest-rust-1 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ── Stage 2: builder ───────────────────────────────────────────────────────────
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json

# Cache dependencies
RUN cargo chef cook --release --recipe-path recipe.json

# Install dx CLI for bundling
RUN cargo install dioxus-cli --locked

# Build the app
COPY . .
ENV SQLX_OFFLINE=true
RUN dx bundle --package server --release --platform web

# ── Stage 3: runtime ───────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

# dx bundle outputs a self-contained directory; adjust path if needed
COPY --from=builder /app/target/dx/server/release/web/ .

EXPOSE 8080
CMD ["./server"]
