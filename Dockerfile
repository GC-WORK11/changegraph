# Changegraph — prebuilt-binary image: rust compile happens before push, not on Render.
# build context: repo root. expects target/release/changegraph-api committed in deploy-binary/
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY deploy-binary/changegraph-api /app/changegraph-api
COPY web-dist /app/web-dist
ENV CG_STATIC=/app/web-dist
ENV PORT=7676
EXPOSE 7676
CMD ["/app/changegraph-api"]
