# Wishflow

A fast, self-hosted household financial planning and waterfall wishlist budgeting app built with **Laravel Rust**, **Vue 3**, **Nuxt UI v4**, **Inertia.js v3**, and **PostgreSQL**.

## Features

- **Waterfall Dashboard**: Track multi-currency household savings, recurring monthly cash flow, debt/credit, and a live **Months to Goal** timeline across your prioritized wishlist.
- **What-If Simulator**: Toggle optional items, toggle debt, or simulate extra monthly savings to see how purchasing ETAs shift in real time.
- **Grouped Prioritized Wishlist**: Organize wishes into Must-Have and Optional groups (with optional milestone target dates), autofill titles/thumbnails from product URLs, reorder priority, and optionally deduct purchases directly from savings.
- **Multi-Currency & Automatic FX**: Daily NBP exchange rate sync (`PLN`, `USD`, `EUR`, `UAH`, `GBP`) with offline fallback and manual rate overrides.
- **Self-Hosted First**: First-run registration creates the initial admin account and household; afterwards registration is **invite-link only** (no SMTP server required). Includes optional TOTP 2FA, household activity feed, and PWA support.

## Tech Stack

- **Backend**: Rust 1.99+, Laravel Rust (`0.7`), Axum, Tokio, PostgreSQL
- **Frontend**: Vue 3, TypeScript, Inertia.js v3, Nuxt UI v4, Tailwind CSS v4, Vite Plus

## Local Development

```bash
# 1. Install frontend dependencies
npm install

# 2. Run PostgreSQL migrations
laravel migrate

# 3. Start Rust server, queue worker, and Vite dev server
laravel dev
```

## Self-Hosting with Docker Compose

```bash
cp .env.example .env
# Set APP_KEY (e.g., base64:$(openssl rand -base64 32)) and POSTGRES_PASSWORD
docker compose up -d --build
```

Open `http://localhost:8000/register` to create your first admin account and household.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for our Trunk-Based Development workflow, Conventional Commits rules, and local verification checks.
