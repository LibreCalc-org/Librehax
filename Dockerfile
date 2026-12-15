## Build Librehax
FROM ubuntu:24.04 AS rust-build

# 1. Install required packages
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        curl ca-certificates build-essential git \
        gcc-arm-none-eabi binutils-arm-none-eabi \
    && rm -rf /var/lib/apt/lists/*

# 2. Install Node.js 22 (for nwlink)
RUN curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \
    && apt-get install -y --no-install-recommends nodejs \
    && rm -rf /var/lib/apt/lists/*

# 3. Install Rustup
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo
ENV PATH="/usr/local/cargo/bin:${PATH}"
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --default-toolchain none

WORKDIR /build/librehax
COPY rust-toolchain.toml .
RUN rustup show
COPY . .
RUN mkdir -p docs/assets
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/librehax/target \
    make build


## Download LibreCalc release assets & build VitePress docs
FROM node:22-slim AS docs-build

RUN corepack enable && corepack prepare pnpm@latest --activate

WORKDIR /build/docs
COPY docs/package.json docs/pnpm-lock.yaml docs/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile

COPY docs/ .

# Copy Librehax NWA from builder
COPY --from=rust-build /build/librehax/docs/assets/librehax-n0120.nwa assets/librehax-n0120.nwa

ARG LIBRECALC_TAG=latest
RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates && rm -rf /var/lib/apt/lists/* \
    && if [ "$LIBRECALC_TAG" = latest ]; then \
           base="https://github.com/LibreCalc-org/OS/releases/latest/download"; \
       else \
           base="https://github.com/LibreCalc-org/OS/releases/download/$LIBRECALC_TAG"; \
       fi \
    && curl -fsSL -o assets/librecalc-firmware.dfu "$base/librecalc-firmware.dfu" \
    && curl -fsSL -o assets/librecalc-bootloader.dfu "$base/librecalc-bootloader.dfu"

RUN pnpm build


# Serve with nginx
FROM nginx:alpine AS runtime

COPY --from=docs-build /build/docs/.vitepress/dist /usr/share/nginx/html

COPY <<'NGINX' /etc/nginx/conf.d/default.conf
server {
    listen 80;
    server_name _;
    root /usr/share/nginx/html;
    index index.html;

    # Hashed assets: immutable cache
    location /assets/ {
        add_header Cache-Control "public, max-age=31536000, immutable";
        try_files $uri =404;
    }

    # HTML: always revalidate
    location ~* \.html$ {
        add_header Cache-Control "public, max-age=0, must-revalidate";
        try_files $uri =404;
    }

    location / {
        try_files $uri $uri.html $uri/index.html =404;
    }

    error_page 404 /404.html;
    location = /404.html {
        internal;
    }

    gzip on;
    gzip_types text/html text/css application/javascript application/json image/svg+xml;
}
NGINX

EXPOSE 80
