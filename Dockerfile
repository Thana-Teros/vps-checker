FROM rust:bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked &&     mkdir -p /data && chown 65532:65532 /data

FROM gcr.io/distroless/cc-debian12:nonroot
LABEL org.opencontainers.image.source="https://github.com/Thana-Teros/vps-checker"
COPY --from=build /build/target/release/vps-checker /usr/local/bin/vps-checker
COPY --from=build --chown=65532:65532 /data /data
ENV STATE_FILE=/data/state.json
USER 65532:65532
HEALTHCHECK --interval=60s --timeout=5s --start-period=180s --retries=3 CMD ["/usr/local/bin/vps-checker","--health"]
ENTRYPOINT ["/usr/local/bin/vps-checker"]

