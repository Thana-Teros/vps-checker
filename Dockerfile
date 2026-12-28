FROM rust:bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked &&     mkdir -p /data /data-kimsufi /data-dedicated /config && chown 65532:65532 /data /data-kimsufi /data-dedicated /config

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
LABEL org.opencontainers.image.source="https://github.com/Thana-Teros/vps-checker"
COPY --from=build /build/target/release/vps-checker /usr/local/bin/vps-checker
COPY LICENSE THIRD-PARTY-NOTICES.txt /usr/share/doc/vps-checker/
COPY --from=build --chown=65532:65532 /data /data
COPY --from=build --chown=65532:65532 /data-kimsufi /data-kimsufi
COPY --from=build --chown=65532:65532 /data-dedicated /data-dedicated
COPY --from=build --chown=65532:65532 /config /config
ENV BOT_STATE_FILE=/config/bot-state.json
ENV STATE_FILE=/data/state.json
ENV KIMSUFI_STATE_FILE=/data-kimsufi/state.json
ENV DEDICATED_STATE_FILE=/data-dedicated/state.json
USER 65532:65532
HEALTHCHECK --interval=60s --timeout=5s --start-period=180s --retries=3 CMD ["/usr/local/bin/vps-checker","--health"]
ENTRYPOINT ["/usr/local/bin/vps-checker"]

