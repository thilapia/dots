# Build from the repository root so Cargo can resolve all workspace members.
FROM rust:1.101.0-trixie@sha256:5acc77a1b13f4770295cabb9bec92ad15fea1f773af2e468a26af954b2fb31be AS builder

WORKDIR /workspace
COPY Cargo.toml Cargo.lock README.md ./
COPY crates/ crates/
RUN cargo build --locked --release --package dots --bin dots

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979

LABEL org.opencontainers.image.source="https://github.com/thilapia/dots" \
      org.opencontainers.image.description="Dots, a code forge for small teams" \
      org.opencontainers.image.licenses="Unlicense"

COPY --from=builder /workspace/target/release/dots /usr/local/bin/dots
USER 65534:65534
ENTRYPOINT ["/usr/local/bin/dots"]
