# syntax=docker/dockerfile:1

FROM rust:1-bookworm AS build
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app

COPY --from=build /src/target/release/nutrition ./nutrition

# Приложение слушает 0.0.0.0:3000 и пишет uploads/ и nutrition.db в /app.
RUN useradd --system --uid 10001 app \
    && mkdir -p /app/uploads \
    && chown -R app:app /app

EXPOSE 3000

USER app
CMD ["./nutrition"]
