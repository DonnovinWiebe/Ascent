FROM rust:1-bookworm AS builder
ARG BIN=ascent-server
RUN apt-get update && apt-get install -y cmake clang pkg-config && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY . .
 RUN --mount=type=cache,target=/usr/local/cargo/registry \
     --mount=type=cache,target=/usr/local/cargo/git \
     --mount=type=cache,target=/app/target \
     cargo build --release --locked -p ${BIN} \
  && cp target/release/${BIN} /ascent-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/* \
 && useradd -r -u 10001 ascent && mkdir /data && chown ascent /data
COPY --from=builder /ascent-server /usr/local/bin/ascent-server
ENV ASCENT_DATA_DIR=/data PORT=3587
USER ascent
VOLUME /data
EXPOSE 3587
CMD ["ascent-server"]