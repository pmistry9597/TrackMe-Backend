# Stage 1: build with rust image
FROM rust:1 AS builder
WORKDIR /app
# So an external db connection isn't required for compilation of SQLx macros
ENV SQLX_OFFLINE=true
COPY . .
RUN cargo build --release

# Stage 2: run output app from builder
FROM debian:bookworm-slim
RUN apt update \
    && apt install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists*
RUN useradd --system --no-create-home appuser
COPY --from=builder /app/target/release/trackme-backend /usr/local/bin/app
USER appuser
CMD ["app"]