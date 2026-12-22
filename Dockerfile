FROM rust:1.86-slim-bookworm AS builder
WORKDIR /src
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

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

ENTRYPOINT ["/usr/local/bin/movieserver", "--no-open", "--media-dir", "/media", "--data-dir", "/data"]
