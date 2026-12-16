FROM rust:1-slim AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src src
RUN cargo build --locked --release --no-default-features --bin strata-json
FROM debian:stable-slim
COPY --from=builder /build/target/release/strata-json /usr/local/bin/
USER 65532:65532
ENTRYPOINT ["strata-json"]
CMD ["-"]
