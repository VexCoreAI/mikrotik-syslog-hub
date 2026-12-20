FROM node:22-alpine AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY public ./public
COPY tsconfig.json vite.config.ts ./
RUN npm run build

FROM rust:1.99-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* build.rs rustfmt.toml ./
COPY .cargo ./.cargo
COPY database ./database
COPY src ./src
COPY ingestor ./ingestor
COPY --from=frontend /app/public ./public
RUN cargo build --release --bin mikrotik-syslog-hub

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/mikrotik-syslog-hub /usr/local/bin/mikrotik-syslog-hub
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
EXPOSE 8000
CMD ["sh", "-c", "mikrotik-syslog-hub migrate --force && exec mikrotik-syslog-hub serve --host 0.0.0.0 --port 8000"]
