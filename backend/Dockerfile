# ------------ BUILDER ------------
FROM rust:1.90.0 AS builder
WORKDIR /usr/src/app

# Build dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release

# Build source code
COPY src ./src
RUN touch src/main.rs
RUN cargo build --release

# ------------ RUNNER ------------
FROM debian:bookworm-slim
WORKDIR /usr/src/app

COPY --from=builder /usr/src/app/target/release/shuttleSim_backend /usr/local/bin/shuttleSim_backend
EXPOSE 3030 5502 5503 5504
CMD ["/bin/sh", "-c", "RUST_LOG=DEBUG /usr/local/bin/shuttleSim_backend"]
