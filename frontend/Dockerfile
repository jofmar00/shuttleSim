# --------- BUILDER ----------
FROM node:22 AS builder
WORKDIR /app

# Build dependencies
COPY package*.json ./
RUN npm install

# Build app
COPY . .
RUN npm run build

# --------- RUNNER ----------
FROM nginx:1.13.12-alpine AS runner
COPY --from=builder /app/dist /usr/share/nginx/html
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]

