# ---------- Build Stage ----------
FROM rust:1.89 as builder

WORKDIR /usr/src/rust_api

# Install musl target and musl C toolchain
RUN rustup target add x86_64-unknown-linux-musl
RUN apt-get update && apt-get install -y musl-tools pkg-config build-essential

# Copy Cargo files
COPY ../Cargo.toml ../Cargo.lock ./

# Dummy main to pre-build dependencies
RUN mkdir src
RUN echo "fn main() {}" > src/main.rs
RUN cargo build --release --target x86_64-unknown-linux-musl
RUN rm -rf src

# Copy full source code
COPY ../src ./src

# Build the release binary statically
RUN cargo build --release --target x86_64-unknown-linux-musl
