FROM rust:alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY Cargo.toml Cargo.lock* VERSION build.rs ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release -q && rm -rf src
COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM alpine:3.25
RUN apk add --no-cache ca-certificates tzdata
WORKDIR /app
COPY --from=builder /app/target/release/playmax-tvmsx /app/playmax-tvmsx
COPY public ./public
RUN mkdir -p /app/data
EXPOSE 3080
CMD ["/app/playmax-tvmsx"]
