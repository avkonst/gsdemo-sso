FROM rust:1.78 AS builder
WORKDIR /app
COPY apps/sso-server/ .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/sso-server /usr/local/bin/
EXPOSE 3001
CMD ["sso-server"]
