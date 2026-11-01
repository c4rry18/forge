FROM rust:1.85-slim

WORKDIR /usr/src/app

COPY . .


CMD ["cargo", "run"]
