<div align="center">

<img src="public/favicon.svg" alt="Wishflow Logo" width="68" height="68" />

# Wishflow

**Self-hosted household budgeting and wishlist planner.**

[![CI](https://github.com/konanyhin/wishflow/actions/workflows/ci.yml/badge.svg)](https://github.com/konanyhin/wishflow/actions/workflows/ci.yml)
[![Docker](https://img.shields.io/docker/v/konanyhin/wishflow?sort=semver&label=Docker%20Hub&logo=docker&logoColor=white)](https://hub.docker.com/r/konanyhin/wishflow)
[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](LICENSE.md)

[Demo](https://wishflow.demo.senia.dev) · [Features](#features) · [Local Development](#local-development) · [Self-Hosting](#self-hosting-with-docker-compose) · [Testing](#testing) · [Contributing](#contributing)

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/dashboard-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/dashboard-light.png" />
  <img src="docs/screenshots/dashboard-dark.png" alt="Wishflow Dashboard" width="100%" />
</picture>

</div>

---

## Features

- **Dashboard**: View your total savings, monthly surplus, and how long it will take to afford your wishlist in priority order. Simulate extra monthly savings, toggle debt payoff, or hide optional goals to see how your timeline changes.
- **Wishlist**: Group items into must-have and optional lists with optional target dates. Paste a product URL to pull in its title, price, and image, mark items that require another item first, and deduct purchases from your savings when bought.
- **Public Gift Lists**: Make individual items public to share a gift list at `/u/<username>` with friends and family.
- **Cash Flow**: Track recurring income and expenses (weekly, monthly, or yearly) in any currency to calculate your monthly surplus.
- **Savings**: Track bank accounts, cash, piggy banks, and investments in multiple currencies, and choose which accounts count toward your goals.
- **Multi-Currency & Households**: Share workspaces with family or partners using private invite links (no email server required), automatically convert across 160+ currencies with optional manual rates, and secure accounts with two-factor authentication.

## Screenshots

| Wishlist | Item Details |
| :---: | :---: |
| ![Wishflow Wishlist](docs/screenshots/wishlist-dark.png) | ![Wishflow Item Details](docs/screenshots/item-details-dark.png) |
| **Cash Flow** | **Savings** |
| ![Wishflow Cash Flow](docs/screenshots/cashflow-dark.png) | ![Wishflow Savings](docs/screenshots/savings-dark.png) |
| **Public Gift List** | **Household Settings** |
| ![Wishflow Public Gift List](docs/screenshots/gift-list-dark.png) | ![Wishflow Household Settings](docs/screenshots/settings-dark.png) |

## Local Development

### Prerequisites

- **Rust** (stable) & **Laravel Rust CLI** (`laravel`)
- **Node.js** 22+ & **npm**
- **PostgreSQL** 16+

### Setup

```bash
# 1. Copy environment config and set DATABASE_URL and APP_KEY
cp .env.example .env

# 2. Install frontend dependencies
npm install

# 3. Run database migrations
laravel migrate

# 4. (Optional) Seed demo data (login: test@example.com / password)
cargo run -- db:seed demo --force

# 5. Start the development servers
laravel dev
```

## Self-Hosting with Docker Compose

Prebuilt multi-arch images (`linux/amd64` and `linux/arm64`) are published to [Docker Hub](https://hub.docker.com/r/konanyhin/wishflow) on every release — no need to clone the repository:

```bash
# 1. Download docker-compose.yml
curl -fsSLO https://raw.githubusercontent.com/konanyhin/wishflow/main/docker-compose.yml

# 2. Generate .env with APP_KEY and POSTGRES_PASSWORD (or set them directly in docker-compose.yml)
cat <<EOF > .env
APP_KEY=base64:$(openssl rand -base64 32)
POSTGRES_PASSWORD=$(openssl rand -hex 24)
APP_URL=http://localhost:8000
EOF

# 3. Start Wishflow
docker compose up -d
```

Open `http://localhost:8000/register` to create your first account and household. After the first user registers, public registration closes automatically and additional members join via invite links from **Settings**.

### Forgotten passwords

Wishflow never sends email. Household owners can create a reset link for a member in **Settings** and send it to them.

If an owner forgets their password, run this next to your `docker-compose.yml` and send them the link it prints:

```bash
docker compose exec app wishflow user:reset-link you@example.com
```

Links work once, for 24 hours. Links from the command open at your `APP_URL`, so set that to the address people use to open Wishflow.

## Testing

### Backend

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

### Frontend

```bash
npm run build
npm run types:check
npm run check
```

### End-to-end

Needs a migrated, demo-seeded database:

```bash
npm run build && cargo build
npx playwright install chromium
npm run test:e2e
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the workflow, commit conventions, and local checks.

## License

Wishflow is open-source software licensed under the [MIT License](LICENSE.md).
