<div align="center">

<img src="public/favicon.svg" alt="Wishflow Logo" width="68" height="68" />

# Wishflow

**Self-hosted household budgeting and wishlist planner.**

[![CI](https://github.com/konanyhin/wishflow/actions/workflows/ci.yml/badge.svg)](https://github.com/konanyhin/wishflow/actions/workflows/ci.yml)
[![Docker](https://img.shields.io/docker/v/konanyhin/wishflow?sort=semver&label=Docker%20Hub&logo=docker&logoColor=white)](https://hub.docker.com/r/konanyhin/wishflow)
[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](LICENSE.md)

[Demo](https://wishflow.demo.senia.dev) · [Features](#features) · [Local Development](#local-development) · [Self-Hosting](#self-hosting-with-docker-compose) · [Contributing](#contributing)

Try the demo with `test@example.com` / `password`. Built with [Laravel Rust](https://laravel.com/rust), Vue 3, Inertia, Nuxt UI, and PostgreSQL.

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
- **Wishlist**: Group items into must-have and optional lists, and see whether your savings will meet each list's target date. Paste a product URL to pull in its title, price, and image, mark items that require another item first, deduct purchases from your savings when bought, and archive items you no longer plan to buy.
- **Public Gift Lists**: Make individual items public to share a gift list at `/u/<username>` with friends and family.
- **Cash Flow**: Track recurring income and expenses (weekly, monthly, or yearly) in any currency to calculate your monthly surplus.
- **Savings**: Track bank accounts, cash, piggy banks, and investments in multiple currencies, and choose which accounts count toward your goals.
- **Multi-Currency & Households**: Share workspaces with family or partners using private invite links (no email server required), hand a household over to another member, automatically convert across 160+ currencies with optional manual rates (amounts keep at most two decimals, so currencies with three, such as the Kuwaiti dinar, are rounded), and secure accounts with two-factor authentication.
- **Activity**: See recent changes by everyone in your household on the dashboard.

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

- **Rust** 1.99+ and the [**Laravel CLI**](https://laravel.com/rust/docs/installation#installing-the-laravel-cli) (`laravel`)
- **Node.js** 22.18+, 24.11+, or 26+, with **npm**
- **PostgreSQL** 16+

### Setup

```bash
# 1. Clone the repository
git clone https://github.com/konanyhin/wishflow.git
cd wishflow

# 2. Create .env with a new APP_KEY, then set DATABASE_URL in it
laravel key:generate

# 3. Install frontend dependencies
npm install

# 4. Run database migrations
laravel migrate

# 5. (Optional) Seed demo data (login: test@example.com / password)
laravel db:seed demo

# 6. Start the development servers
laravel dev
```

Open `http://localhost:8000`. Without the `laravel` CLI, use `cargo run -- <command>` for the commands above and `npm run dev` instead of `laravel dev`.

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

### Configuration

Set these in `.env` next to your `docker-compose.yml`:

| Variable | Required | Description |
| --- | :---: | --- |
| `APP_KEY` | Yes | Encryption key. Keep it the same across updates. |
| `POSTGRES_PASSWORD` | Yes | Database password, set when the database is first created. |
| `APP_URL` | No | Address people use to open Wishflow. Defaults to `http://localhost:8000`. |
| `APP_PORT` | No | Port to publish on the host. Defaults to `8000`. |

### Updating

```bash
docker compose pull
docker compose up -d
```

Database migrations run automatically on start.

### Backups

```bash
docker compose exec -T postgres pg_dump -U wishflow wishflow > wishflow.sql
```

Keep a copy of `.env` with the backup, because it holds your `APP_KEY`.

### Outside connections

Wishflow fetches exchange rates from `open.er-api.com` every day. When you paste a product URL, your server also requests that page to read its details.

For household members without an uploaded photo, your server asks `gravatar.com` for a picture, using a SHA-256 hash of their email address. Their browsers never contact Gravatar. If you block the host, Wishflow shows their initials instead.

### Forgotten passwords

> [!NOTE]
> Requires a release newer than v0.1.2.

Wishflow never sends email. Household owners can create a reset link for a member in **Settings** and send it to them.

If an owner forgets their password, run this next to your `docker-compose.yml` and send them the link it prints:

```bash
docker compose exec app wishflow user:reset-link you@example.com
```

Links work once, for 24 hours. Links from the command open at your `APP_URL`, so set that to the address people use to open Wishflow.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the workflow, commit conventions, and how to run the tests. To report a vulnerability, see [SECURITY.md](SECURITY.md).

## License

Wishflow is open-source software licensed under the [MIT License](LICENSE.md).
