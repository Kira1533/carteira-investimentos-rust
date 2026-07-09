# Estágio de build
FROM rust:1.80-slim-bookworm AS builder

# Instalar dependências de sistema necessárias para compilar dependências C (incluindo SSL)
RUN apt-get update && apt-get install -y     pkg-config     libssl-dev     build-essential     && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY . .

# Compilar a aplicação
RUN cargo build --release

# Estágio final
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libssl3 && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/wallet_live /app/wallet_live
COPY --from=builder /app/templates /app/templates

EXPOSE 3000
CMD ["./wallet_live"]
