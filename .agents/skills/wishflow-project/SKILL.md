---
name: wishflow-project
description: Wishflow project rules, architecture, and workflow. Activate before planning, coding, reviewing, committing, or opening PRs in this repository.
---

# Wishflow Engineering Rules

## 1. Communication & Clarity

- **Ask before assuming.** When requirements, UX behavior, URL design, or data rules are underspecified, ask concise clarifying questions before writing code.
- Keep user-facing text in clean, plain English tailored to a household budgeting and wishlist app.

## 2. Git, Branches & Pull Requests (TBD)

- Follow **Trunk-Based Development**: create a short-lived Conventional Branch (`feat/`, `fix/`, `chore/`, `refactor/`, `docs/`) from `main`, open a PR, pass CI, and **squash-merge**.
- Every commit message and PR title must pass `commitlint` with a **mandatory lowercase scope**: `<type>(<scope>): <imperative summary>`.
- Keep commits authored with the repository's configured Git user identity and note AI assistance in PR descriptions.

## 3. Backend (Laravel Rust + PostgreSQL)

- Store all monetary values as integer minor units (`i64`, `*_minor`) and use `laravel::numeric::Decimal` for FX and frequency math.
- Keep migrations forward-only under `database/migrations/` and colocate each model with its enums, policy, and factory under `src/models/`.
- Validate request bodies with `Valid<T>` (`#[laravel::input]`) and query strings with `Query<T>` (`#[laravel::query]`). Extract `ChosenHousehold` in handlers to resolve the active household. It has its own cookie, because a slow request saves an old session over a newer one.
- Enforce household isolation on every query (`household_id.eq(household.id)`).

## 4. Frontend (Vue 3 + Inertia v3 + Nuxt UI v4)

- Load `.agents/skills/wishflow-design/SKILL.md` before creating or changing any page, layout, or component, and follow its rules.
- Consult `.agents/skills/nuxt-ui/SKILL.md` and `.agents/skills/vueuse-functions/SKILL.md` before editing UI components or layouts; prefer VueUse composables (`@vueuse/core`, `@vueuse/integrations`) over custom browser/state helpers.
- Configure `@nuxt/ui/vite` with `router: 'inertia'` so `<UButton to="...">` and navigation components use Inertia natively — pass `to` directly instead of wrapping `<Link>` with `as-child`.
- Use Nuxt UI components (`USlider`, `UCard`, `UModal`, `UDashboard*`, `UEmpty`, `UFieldGroup`) and semantic color tokens (`text-default`, `text-muted`, `bg-elevated`, `border-default`).
- Treat Inertia page props as the single source of truth; use local Vue `ref`/`computed` for transient UI state.
- Aim for calm, minimal, high-contrast UI that is intuitive across all age ranges.

## 5. Verification Gate (Completion Criterion)

A change is complete only when all checks pass locally with zero warnings:
1. `cargo fmt --check`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo test`
4. `npm run types:check`
5. `npm run check`
6. `npm run build`
