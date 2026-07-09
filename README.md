# Carteira de Investimentos Fullstack (Rust)

Esta é uma aplicação Fullstack para gerenciamento de carteira de investimentos, desenvolvida como um desafio para conectar Back-End (Axum), banco de dados (PostgreSQL), autenticação (JWT) e interface web (Askama).

## O que o projeto faz
O projeto permite que usuários se cadastrem, autentiquem e gerenciem seus investimentos. A versão evoluída inclui controle de transações (compra/venda) e cálculo automático de patrimônio (portfólio).

## Tecnologias Usadas
- **Linguagem:** Rust
- **Framework Web:** Axum
- **Banco de Dados:** PostgreSQL
- **Persistência:** SQLx
- **Template Engine:** Askama
- **Frontend:** Tailwind CSS
- **Infraestrutura:** Docker & Docker Compose

## Como executar a aplicação
Certifique-se de ter o Docker instalado e rodando em sua máquina.

1. Clone o repositório: `git clone <seu-repo>`
2. Suba o ambiente com Docker:
   ```bash
   docker compose up -d
   ```
3. A aplicação estará disponível em `http://localhost:3000`.

## Como testar sua versão
- Acesse `http://localhost:3000/login` para realizar o cadastro/login.
- Após logar, você será redirecionado para o dashboard onde poderá visualizar seu portfólio de ativos atualizado com base nas suas transações.

## O que aprendi durante o desafio
Durante o desafio, aprendi a integrar o ecossistema Rust (Axum/SQLx) com infraestrutura em containers. Entendi profundamente como manipular estados de banco de dados relacionais e como construir uma interface web eficiente utilizando templates renderizados no servidor e autenticação via JWT/Cookies.

## Melhorias implementadas
- Implementação de tabela de transações (`transactions`).
- Lógica de cálculo de portfólio (Preço médio, Quantidade e Valor Atual).
- Interface dashboard responsiva com Tailwind CSS.
