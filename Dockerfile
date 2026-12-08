# syntax=docker/dockerfile:1

# ---------------------------------------------------------------- UI build
FROM node:22-bookworm-slim AS ui
WORKDIR /ui
COPY ui/package.json ui/package-lock.json ./
RUN npm ci
COPY ui/ ./
RUN npm run build

# ---------------------------------------------------------------- Rust build
FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY engine/Cargo.toml engine/Cargo.toml
COPY server/Cargo.toml server/Cargo.toml
# Warm the dependency cache with a throwaway crate, then discard the workspace
# artifacts so the real sources below are always rebuilt (COPY can preserve
# mtimes older than the warm-up build, which would otherwise look fresh).
RUN mkdir -p engine/src server/src \
    && echo "fn main() {}" > server/src/main.rs \
    && touch engine/src/lib.rs \
    && cargo build --release -p simmer-server \
    && rm -rf engine/src server/src target/release/deps/simmer_*
COPY engine/ engine/
COPY server/ server/
# COPY preserves the files' original mtimes; make the real sources newer than
# the warm-up artifacts so Cargo cannot mistake them for the dummy build.
RUN find engine server -type f -name '*.rs' -exec touch {} + \
    && cargo build --release -p simmer-server

# ---------------------------------------------------------------- runtime
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=build /app/target/release/simmer-server /usr/local/bin/simmer-server
COPY --from=ui /ui/dist /app/ui/dist

ENV HOST=0.0.0.0 \
    PORT=3000 \
    SIMMER_UI=/app/ui/dist \
    SIMMER_DATA=/data/state.json

RUN mkdir -p /data
VOLUME ["/data"]
EXPOSE 3000

CMD ["simmer-server"]
