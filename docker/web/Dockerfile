# syntax=docker/dockerfile:1

# =========================================================
# 1. FRONTEND BUILD
# =========================================================
FROM node:24-alpine AS build

WORKDIR /app

ARG VITE_API_BASE_URL=""
ARG VITE_SHORT_LINK_BASE_URL=""

ENV VITE_API_BASE_URL=$VITE_API_BASE_URL
ENV VITE_SHORT_LINK_BASE_URL=$VITE_SHORT_LINK_BASE_URL

COPY frontend/package.json frontend/package-lock.json ./

RUN --mount=type=cache,target=/root/.npm \
    npm ci

COPY frontend/ ./

RUN npm run build

# =========================================================
# 2. NGINX STATIC + PROXY RUNTIME (ECS / Compose)
# =========================================================
FROM nginx:alpine AS runtime

COPY docker/web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/dist /usr/share/nginx/html

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget -qO- http://127.0.0.1/nginx-health >/dev/null || exit 1
