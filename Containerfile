FROM rust:1.85-bookworm AS builder
WORKDIR /app
COPY Cargo.toml .
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --create-home app
WORKDIR /app
COPY --from=builder /app/target/release/holiday-card-studio /usr/local/bin/holiday-card-studio
COPY static ./static
RUN mkdir -p /app/data && chown -R app:app /app
USER app
ENV HOST=0.0.0.0 PORT=3000 DATABASE_URL=sqlite:///app/data/holiday-cards.db
EXPOSE 3000
CMD ["holiday-card-studio"]
