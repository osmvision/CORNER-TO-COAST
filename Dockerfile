FROM rust:1-bookworm AS build
RUN rustup target add wasm32-unknown-unknown \
 && curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
 && cargo binstall -y cargo-leptos@0.3.13
WORKDIR /app
COPY . .
# The game's files carry their print in their name, so browsers keep them until they change.
ENV LEPTOS_HASH_FILES=true
RUN cargo leptos build --release --precompress

FROM debian:bookworm-slim
# Render lets group 1000 read the secret files it puts in /etc/secrets.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --gid 1000 secrets \
 && useradd --system --uid 10001 --groups secrets game
WORKDIR /app
COPY --from=build /app/target/release/server /app/target/release/hash.txt ./
COPY --from=build /app/target/site ./site
ENV LEPTOS_OUTPUT_NAME=corner-to-coast \
    LEPTOS_SITE_ROOT=site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=0.0.0.0:10000 \
    LEPTOS_HASH_FILES=true \
    LEPTOS_ENV=PROD
USER game
EXPOSE 10000
CMD ["./server"]
