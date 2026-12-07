# The browser build as a container: PdfCraft on nginx, installable and usable offline.
#
#   docker build -f packaging/web/Dockerfile -t pdfcraft-web .      (from the repository root)
#   docker run --rm -p 8080:80 pdfcraft-web                         then open http://localhost:8080/
#
# Dokploy and similar hosts: Build Type "Dockerfile", Dockerfile path `packaging/web/Dockerfile`,
# Docker context `.`, container port 80. Nixpacks cannot build this repository (it needs Rust
# 1.95 and Trunk), and a service worker needs HTTPS: put the domain behind the host's TLS.
#
# The build is heavy: a release WebAssembly build takes tens of minutes and several GB of memory.
ARG RUST_VERSION=1.95
FROM rust:${RUST_VERSION}-bookworm AS build
ARG TRUNK_VERSION=0.21.14
RUN apt-get update \
 && apt-get install -y --no-install-recommends clang pkg-config cmake git curl ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && rustup target add wasm32-unknown-unknown \
 && curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-gnu.tar.gz" | tar -xz -C /usr/local/bin trunk
WORKDIR /src
COPY . .
# The translations come from storytold/craft-i18n at the commit in craft-i18n.rev. If that checkout
# fails the interface is English only, and the build says so.
RUN set -eu; \
    if git clone --quiet https://github.com/storytold/craft-i18n /craft-i18n && git -C /craft-i18n checkout --quiet "$(tr -d '[:space:]' < craft-i18n.rev)"; then \
      export CRAFT_I18N_DIR=/craft-i18n; \
    else \
      echo "warning: craft-i18n not available; the interface is English only" >&2; \
    fi; \
    (cd apps/pdfcraft-web && trunk build --release) \
 && cargo xtask models dist/web/models \
 && rm -f dist/web/models/*.part

FROM nginx:1.27-alpine
COPY packaging/web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /src/dist/web /usr/share/nginx/html
EXPOSE 80
