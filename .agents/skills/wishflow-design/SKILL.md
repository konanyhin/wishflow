---
name: wishflow-design
description: Wishflow design system — page structure, spacing, type scale, control sizes, radii, dialogs, lists, empty states, and long data. Use when creating, changing, or reviewing any page, layout, component, or style under resources/js/, resources/css/, or the Nuxt UI theme in vite.config.ts.
---

# Wishflow Design System

Every page follows the rules below, so the same kind of element looks and behaves the same everywhere. Build with Nuxt UI components and Tailwind CSS, and add a component only when Nuxt UI lacks it. For component APIs, see `.agents/skills/nuxt-ui/SKILL.md`.

Shared looks live in the `ui` theme in `vite.config.ts`, and colors in `resources/css/app.css`. Change a rule there, not on one page. Do not pass a prop that only repeats a default, such as `size="md"` or `variant="subtle"` on a badge.

## Page structure

| Page | Layout | Order |
| --- | --- | --- |
| Household pages | `AppLayout` | Navbar → page header → stat cards → toolbar → sections |
| Landing and public wishlist | `GuestLayout` | Header → content → footer |
| Sign-in, register, reset, errors | `AuthLayout` | Logo → title and subtitle → one card |

- `RootLayout` holds the only `UApp`, so toasts survive page changes. Never add another one.
- **Navbar** (`#actions`): one primary action. A second action comes before it, outlined, and shows only its icon on phones.
- **Page header**: `heading`, `description`, and view controls such as tabs in `#controls`.
- All content is centered at `--ui-container`, and the navbar lines up with it.

## Scales

| Aspect | Rule |
| --- | --- |
| Gaps | 24px (`gap-6`) between sections, 16px (`gap-4`) in card grids and forms, 12px (`gap-3`) between columns of a row, 8px (`gap-2`) between buttons and badges |
| Controls | 36px (default) everywhere, 28px (`size="sm"`) for actions inside a row and filter pills, `size="xl"` only for calls to action on the landing page. Page-header tabs are 40px |
| Radius | `rounded-xl` for cards and dialogs, `rounded-lg` for controls and icon tiles, `rounded-md` for badges |
| Borders | `border-default`, `ring-default`, and `divide-default` only |
| Colors | Semantic only: `primary`, `success`, `warning`, `error`, `info`, `neutral`. No palette classes such as `emerald-500` |

| Text | Classes |
| --- | --- |
| Page heading | `text-xl font-semibold` |
| Navbar, section, and dialog title | `text-lg font-semibold` |
| Row title | `text-base font-medium` |
| Amount | `text-base font-semibold tabular-nums` |
| Total above a list of amounts | The amount classes with `text-primary`, after a muted "Total" label |
| Secondary text | `text-sm text-muted` |
| Badges, `sm` buttons, and scale hints | `text-xs` |

Regular text is weight 450 and `font-medium` is 550, set in `resources/css/app.css`. Do not use `antialiased`: it makes text thinner on macOS.

Never use an arbitrary font size. The landing page and the public wishlist have larger headings.

## Badges

A badge shows a status, and its color says which kind. There are no `neutral` badges: if it has no status, it is a fact.

| Color | Meaning | Used for |
| --- | --- | --- |
| `success` | Done or going to plan | Funded, Purchased, On track |
| `secondary` (violet) | Priority | Must Have |
| `info` | A setting someone chose | Public, Archived, Excluded, Manual, Paused |
| `warning` | Needs attention | Requires 1, No surplus, Late |

Badges come first in a line, then facts, then the person.

## Patterns

- **Section**: `SectionCard` with a title, a description, and optional `#actions` and `#footer`. Never put a card inside a card: separate a second part with `border-t border-default pt-6` and an `h3` in `text-base font-semibold`.
- **Number at the top of a page**: `StatCard`, always with an icon and a subtitle.
- **List**: rows in a `SectionCard`, never a grid of cards under the stat cards. Use `divide-y divide-default`, with `py-4 first:pt-0 last:pb-0` on each row. Lists that start shortened end with `ShowMoreButton`.
- **Row actions**: one `i-lucide-ellipsis-vertical` menu at every screen size, labelled `<Kind> actions for <name>`. A row with a single action shows that action instead.
- **Person**: `HouseholdUser`, which shows the `UUser` avatar, name, and email of a household member. Use `compact` inside rows and small text. In a line of badges, the person comes last. People are round; products and icon tiles are rounded squares. In a select, give each option the same avatar. Never show an email address on a public page.
- **Bundle** (public wishlist): gifts that need the same listed item share one `WishlistBundleCard`. Its dialog lists each item with its own price and store link.
- **Link to another item**: a badge that opens a `UPopover` with the item's basic facts and one button that goes to it, as in `RequiredItemBadge`.
- **Fact** (a date, count, note, category, or type): muted text with an optional icon, `ItemFact`. Never a badge.
- **Collapse**: a `UButton` with `disclosureButton` from `lib/ui.ts` (a chevron that turns when open) and `UCollapsible` for the content.
- **Dialog**: a title and a description, the form in the body, and the buttons in the footer: Cancel first, the primary action last. Use `UModal` for up to three fields, `USlideover` with `inset` for longer forms, and `ConfirmModal` before anything destructive.
- **Form in a card**: submit from the card footer with "Save". When a page has several, give each an `aria-label` such as "Save Household". A destructive button goes on the left of the footer.
- **Empty state**: `UEmpty` with an icon, a title, a description, and a soft primary action when there is one. Use `variant="naked"` inside a card.
- **Optional field**: `hint="Optional"`. Required fields are not marked.

## Text and long data

- Title Case for titles, buttons, and field labels. Sentence case for descriptions, menu items, and switches.
- A long name is truncated and carries its full text in `title`.
- An amount is never truncated. It may break after its currency code (`wrappable` in `lib/money.ts`), but not inside the number.
- When a row is too narrow, the amount moves below the name.

## Checking a change

Look at the page with no data, normal data, and very long names and amounts, at 320, 390, 768, 1024, 1440, and 1920px, in light and dark mode. Nothing may scroll sideways except the category pills on phones. `npm run test:e2e` checks WCAG AA in both modes.
