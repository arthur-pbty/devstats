# 1) Compilation : CSS, JS et polices sont embarqués dans le binaire
FROM docker.io/library/rust:1-bookworm AS builder
WORKDIR /usr/src/devstats
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
COPY fonts-ttf ./fonts-ttf
RUN cargo build --release --bin devstats

# 2) Image d'exécution minimale, sans shell ni outil
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /usr/src/devstats/target/release/devstats /usr/local/bin/devstats
# /data appartient à nonroot : le volume nommé hérite de ces droits à sa création
COPY --chown=65532:65532 docker/data /data
ENV BIND_ADDR=0.0.0.0:8080 DATA_DIR=/data
EXPOSE 8080
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/devstats"]
