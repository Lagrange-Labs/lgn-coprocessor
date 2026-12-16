# syntax=docker/dockerfile:1.3-labs

# Stage 1: Build the binaries
FROM rustlang/rust@sha256:8805767e93e63cd2d1089e6421afcb7d81e0f2cd246b7ab390aad81e45e33674 AS builder

ARG GO_VERSION=1.22.2
ARG INSTRUCTION_SET="x86-64-v3"
ARG BUILD_FLAGS="--release"

RUN apt-get update && apt-get install -y \
    wget \
    libssl-dev \
    git \
    pkg-config \
    libssl3 \
    protobuf-compiler

RUN wget https://golang.org/dl/go${GO_VERSION}.linux-amd64.tar.gz && \
    tar -C /usr/local -xzf go${GO_VERSION}.linux-amd64.tar.gz && \
    rm go${GO_VERSION}.linux-amd64.tar.gz
ENV PATH="/usr/local/go/bin:${PATH}"

WORKDIR /lgn-coprocessor
COPY . .

RUN --mount=type=cache,id=lgn-worker,target=/usr/local/cargo/registry \
    --mount=type=cache,id=lgn-worker,target=/usr/local/cargo/git \
    RUSTFLAGS=-Ctarget-cpu=${INSTRUCTION_SET} cargo build --bin lgn-worker --bin lgn-avs ${BUILD_FLAGS}

# Adjust target directory if not in release mode
RUN if ! echo "$BUILD_FLAGS" | grep -q -- "--release"; then \
        mv ./target/debug ./target/release/; \
    fi

# Stage 2: Final slim runtime image for worker
FROM docker.io/library/ubuntu:22.04

RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get upgrade -y && \
    DEBIAN_FRONTEND=noninteractive apt-get install -y libssl3 ca-certificates && \
    update-ca-certificates && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /lgn-coprocessor/target/release/lgn-worker /usr/local/bin/worker
COPY --from=builder /lgn-coprocessor/target/release/lgn-avs /usr/local/bin/avs

ENV RUST_BACKTRACE=full
ENV CONFIG_FILE="worker.toml"
ENV RUST_MIN_STACK=1048576000

EXPOSE 8080

CMD "/usr/local/bin/worker" "--config" "$CONFIG_FILE"
