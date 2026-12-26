FROM docker.io/library/node:26-alpine AS frontend
WORKDIR /frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend ./
RUN npm run build

FROM docker.io/library/rust:1.99-slim-trixie AS backend
RUN apt-get update && apt-get install -y --no-install-recommends build-essential cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /backend
COPY backend ./
ENV SQLX_OFFLINE=true
RUN cargo build --release --locked

FROM docker.io/library/debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=backend /backend/target/release/graph_learning /usr/local/bin/graph_learning
COPY --from=frontend /frontend/dist /frontend
COPY --from=frontend /frontend/dist-administration /frontend-administration
ENV FRONTEND_DIRECTORY=/frontend LISTEN_ADDRESS=0.0.0.0:3000 RUST_LOG=info
ENV ADMINISTRATION_FRONTEND_DIRECTORY=/frontend-administration ADMINISTRATION_LISTEN_ADDRESS=0.0.0.0:3001
USER nobody
EXPOSE 3000 3001
CMD ["graph_learning"]
