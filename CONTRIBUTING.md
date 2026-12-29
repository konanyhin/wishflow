# Contributing to Wishflow

Thank you for contributing to **Wishflow**! We follow **Trunk-Based Development (TBD)**, **Conventional Branches**, and **Conventional Commits** with mandatory scopes so `main` stays clean, deployable, and easy to audit.

## Development Workflow (Trunk-Based Development)

1. **Always branch off `main`** with short-lived, focused branches (1 PR = 1 cohesive change). Never push features or fixes directly to `main`.
2. **Name branches using Conventional Branches**:
   - `feat/<short-kebab-description>` — new features
   - `fix/<short-kebab-description>` — bug fixes
   - `chore/<short-kebab-description>` — tooling, docs, dependencies, CI
   - `refactor/<short-kebab-description>` — code restructuring without behavior changes
   - `docs/<short-kebab-description>` — documentation-only updates
3. **Open a Pull Request** targeting `main` with a Conventional Commit PR title (e.g. `feat(wishlist): add public user wishlist`).
4. **Pass all CI checks** (`Commitlint`, `Rust`, `Frontend`).
5. **Squash and merge** into `main` so each PR lands as a single atomic commit. Delete the branch after merge.

## Commit Messages (Conventional Commits)

Every commit and every PR title must follow [Conventional Commits](https://www.conventionalcommits.org/) **with a required lowercase scope**:

```text
<type>(<scope>): <imperative lowercase summary>
```

- **Allowed types**: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`
- **Scope**: required, lowercase (examples: `ui`, `wishlist`, `cashflow`, `savings`, `dashboard`, `auth`, `settings`, `db`, `ci`, `docs`, `agents`, `infra`)
- **Enforced in CI**: `commitlint` validates both the PR title and every commit in the PR.

Examples:
```text
feat(wishlist): add public gift list toggle and /u/{username} page
fix(ui): replace raw range input with Nuxt UI USlider
chore(ci): enforce conventional commits with commitlint
docs(repo): add Trunk-Based Development contributing guide
```

## AI Agent Attribution

Transparency matters: when an AI coding agent authors commits, it commits under its own agent Git identity (e.g. `Antigravity <antigravity-agent@users.noreply.github.com>`) rather than impersonating a human maintainer. Human maintainers review and squash-merge PRs.

## Local Quality Checks

Run these before opening or updating a PR:

```bash
# Rust formatting, lints, and integration tests
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Frontend typecheck, lint/format, and production build
npm run types:check
npm run check
npm run build
```
