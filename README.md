# Wishflow

A fast, self-hosted household financial planning and waterfall wishlist budgeting app built with **Laravel Rust**, **Vue 3**, **Nuxt UI v4**, **Inertia.js v3**, and **PostgreSQL**.

## Features
- **Automated Waterfall Dashboard**: Track multi-currency savings, recurring monthly cash flow, debt/credit (`+ Кредит`), and live **Months to Goal** ETA.
- **What-If Simulator**: Toggle optional items, toggle debt, or simulate extra monthly savings in real time.
- **Grouped Prioritized Wishlist**: Organize into Must-Have & Optional groups (with optional milestone target dates), paste URLs for best-effort OpenGraph title/image autofill, reorder priority, and deduct purchases directly from savings.
- **Multi-Currency & Auto FX**: Daily automatic NBP exchange rate sync (PLN/USD/EUR/UAH/GBP) with offline fallback and manual rate overrides.
- **Household-First Self-Hosting**: First-run bootstrap creates the admin household; afterwards registration is **invite-link only** (no SMTP server required). Includes optional TOTP 2FA, household activity feed, and PWA support.

## Local Development
```bash
# 1. Run PostgreSQL migrations
laravel migrate

# 2. Start Rust server, queue worker, and Vite dev server
laravel dev
```

## Self-Hosting with Docker Compose
```bash
cp .env.example .env
# Set APP_KEY (e.g., base64:$(openssl rand -base64 32)) and POSTGRES_PASSWORD
docker compose up -d --build
```
Then visit `http://localhost:8000/register` to create the first admin account and household.
