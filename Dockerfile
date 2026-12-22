FROM rust:1.86-slim-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY assets ./assets
COPY src ./src
RUN cargo build --release --no-default-features

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ffmpeg ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home --shell /usr/sbin/nologin movieserver

COPY --from=builder /src/target/release/movieserver /usr/local/bin/movieserver
RUN mkdir -p /media /data && chown -R movieserver:movieserver /data

USER movieserver
EXPOSE 8080
VOLUME ["/media", "/data"]

ENTRYPOINT ["/usr/local/bin/movieserver", "--headless", "--media-dir", "/media", "--data-dir", "/data"]
