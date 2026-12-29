FROM lukemathwalker/cargo-chef:latest-rust-1-alpine AS chef
RUN apk add --no-cache musl-dev
WORKDIR /app

FROM chef AS planner
COPY Cargo.toml Cargo.lock* build.rs ./
COPY src ./src
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN RUSTFLAGS="-Awarnings" cargo chef cook --release --recipe-path recipe.json
COPY Cargo.toml Cargo.lock* VERSION build.rs ./
COPY src ./src
RUN cargo build --release

FROM alpine:3.25
RUN apk add --no-cache ca-certificates tzdata
WORKDIR /app
COPY --from=builder /app/target/release/playmax-tvmsx /app/playmax-tvmsx
COPY public ./public
RUN mkdir -p /app/data
EXPOSE 3080
CMD ["/app/playmax-tvmsx"]
