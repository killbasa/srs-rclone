# srs uses ubuntu focal
FROM rust:1.94.1-slim-bullseye AS builder

WORKDIR /temp

COPY ./src ./src/
COPY ./Cargo.toml ./Cargo.lock ./

RUN cargo build --locked --release

FROM ossrs/srs:v6.0.184

LABEL org.opencontainers.image.title="srs-rclone"
LABEL org.opencontainers.image.authors="killbasa <contact@killbasa.com>"
LABEL org.opencontainers.image.source=https://github.com/killbasa/srs-rclone
LABEL org.opencontainers.image.licenses=MIT

RUN apt-get update -y && \
	apt-get install -y supervisor rclone && \
	apt clean && \
	rm -rf /var/lib/apt/lists/*

RUN mkdir /recordings && \
	mkdir -p /var/log/supervisor && \
	mkdir -p /var/run/supervisor && \
	touch /root/supervisord.pid

COPY configs/supervisord.conf /etc/supervisord.conf
COPY --from=builder /temp/target/release/srs-rclone /etc/srs-rclone/app

ENV SRS_VHOST_HTTP_HOOKS_ON_DVR=http://localhost:4800/dvr

CMD ["/usr/bin/supervisord"]
