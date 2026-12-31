# Multi-stage Dockerfile for sorrynot CLI and pinned verification toolchain.
# Pins match toolchain.lock:
#   Rust:   nightly-2026-11-25
#   Charon: nightly-2026.12.15 (bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9)
#   Aeneas: nightly-2026.12.31-f06cd91 (f06cd91e15348b9f52dd41a932ba96f5c3cfbb95)
#   Lean:   leanprover/lean4:v4.38.0-rc2

FROM rust:1.83-bookworm AS builder

WORKDIR /src

# Install pinned Rust nightly (matching rust-toolchain.toml / toolchain.lock)
ENV RUST_CHANNEL=nightly-2026-11-25
RUN rustup toolchain install "${RUST_CHANNEL}" --profile minimal \
        --component rustc-dev --component llvm-tools --component rust-src --component miri \
    && rustup default "${RUST_CHANNEL}"

COPY Cargo.toml Cargo.lock* rust-toolchain.toml toolchain.lock ./
COPY crates ./crates

RUN cargo build --release --workspace --bin sorrynot

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        git \
        build-essential \
        pkg-config \
        libssl3 \
        z3 \
    && rm -rf /var/lib/apt/lists/*

# Pinned verification toolchain versions (see toolchain.lock)
ENV RUST_CHANNEL=nightly-2026-11-25 \
    CHARON_RELEASE=nightly-2026.12.15 \
    CHARON_PIN=bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9 \
    AENEAS_RELEASE=nightly-2026.12.31-f06cd91 \
    AENEAS_COMMIT=f06cd91e15348b9f52dd41a932ba96f5c3cfbb95 \
    LEAN_TOOLCHAIN=leanprover/lean4:v4.38.0-rc2 \
    ELAN_HOME=/usr/local/elan \
    CARGO_HOME=/usr/local/cargo \
    RUSTUP_HOME=/usr/local/rustup \
    PATH="/usr/local/elan/bin:/usr/local/cargo/bin:/usr/local/bin:${PATH}"

LABEL org.opencontainers.image.title="sorrynot" \
      org.opencontainers.image.description="Kernel-checked Lean 4 proofs about existing Rust code" \
      org.sorrynot.toolchain.rust="${RUST_CHANNEL}" \
      org.sorrynot.toolchain.charon="${CHARON_RELEASE}" \
      org.sorrynot.toolchain.aeneas="${AENEAS_RELEASE}" \
      org.sorrynot.toolchain.lean="${LEAN_TOOLCHAIN}"

# Install elan and pinned Lean 4 toolchain
RUN curl -sSfL https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh \
        | sh -s -- -y --no-modify-path --default-toolchain "${LEAN_TOOLCHAIN}" \
    && lean --version

# Install rustup and pinned Rust nightly
RUN curl -sSf https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "${RUST_CHANNEL}" \
    && rustc --version

# Copy sorrynot CLI, lockfiles, and demo examples
COPY --from=builder /src/target/release/sorrynot /usr/local/bin/sorrynot
COPY toolchain.lock rust-toolchain.toml /opt/sorrynot/
COPY examples /opt/sorrynot/examples

WORKDIR /opt/sorrynot

CMD ["sorrynot", "demo"]
