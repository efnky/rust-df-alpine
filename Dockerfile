# multi-stage: rust:alpine (musl native) -> alpine (musl)
FROM rust:1.83-alpine AS builder
WORKDIR /src
RUN apk add --no-cache musl-dev
COPY . .
RUN cargo build --release

FROM alpine:3.21
COPY --from=builder /src/target/release/rust-df-alpine /app
EXPOSE 8080
CMD ["/app"]
