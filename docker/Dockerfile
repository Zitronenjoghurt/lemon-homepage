FROM lukemathwalker/cargo-chef:latest-rust-1.93 AS chef
WORKDIR /app

FROM chef AS planner
COPY server/ .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS server-builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY server/ .
RUN cargo build --release

FROM node:20-slim AS ui-builder
WORKDIR /app/ui
COPY ui/package*.json ./
RUN npm ci
COPY ui/ ./
RUN npm run build

FROM gcr.io/distroless/cc-debian13 AS runtime
WORKDIR /app

COPY --from=server-builder /app/target/release/server /app/server
COPY --from=ui-builder /app/ui/dist /app/static

ENTRYPOINT ["/app/server"]