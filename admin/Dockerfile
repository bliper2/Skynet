FROM rust:1-bookworm@sha256:49b7b30d7c9511319995d1d5f6ad7a1859588064d6d8cb67dac487c548d71d86 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY public public
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target \
    cargo test --locked --release && cargo build --locked --release && cp target/release/skynet-admin /skynet-admin
FROM debian:bookworm-slim
COPY --from=build /skynet-admin /usr/local/bin/skynet-admin
USER 65532:65532
ENTRYPOINT ["skynet-admin"]
