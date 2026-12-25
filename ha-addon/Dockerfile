FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends jq libudev1 \
    && rm -rf /var/lib/apt/lists/*

COPY --chmod=755 teller /usr/local/bin/teller
COPY --chmod=755 run.sh /run.sh

ENTRYPOINT ["/run.sh"]
