FROM rust:1.83-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM alpine:3.20
RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/mikrotik-syslog-ingestor /usr/local/bin/mikrotik-syslog-ingestor
EXPOSE 5514/udp 5514/tcp
ENTRYPOINT ["/usr/local/bin/mikrotik-syslog-ingestor"]
