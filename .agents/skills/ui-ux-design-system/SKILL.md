---
name: ui-ux-design-system
description: Design system, color tokens, component selection, naming, and DataTable UI/UX standards for this Laravel for Rust starter kit. Load whenever designing, creating, or modifying UI components, pages, colors, badges, toasts, alerts, dialogs, sheets, filters, tables, or layout styles under resources/js/ or resources/css/.
---

# UI/UX Design System

This starter kit follows a calm, utilitarian engineering aesthetic inspired by Stripe, Radix UI, and Linear. Every visual decision should feel intentional, restrained, and consistent across light and dark modes.

## Design Philosophy

- **No translucent "vibe-coder" surfaces.** Avoid alpha-tinted backgrounds such as `bg-amber-500/15`, `bg-orange-500/10`, `bg-destructive/10`, or `dark:bg-destructive/50` for badges, alerts, banners, or toasts. Use 100% opaque surfaces.
- **No raw neon RGB primaries.** Never use harsh saturated fills like `#dc2626`, `#2563eb`, or `#f59e0b` for semantic surfaces. Use the harmonized soft solid pastel palette below.
- **No double borders or redundant separators.** Do not place a `<Separator />` directly beneath an element that already has `border-b`.
- **No stacked boxed badges in the same row.** Keep at most one semantic `<Badge>` per logical cluster. Render technical identifiers (event names, routes, IPs, IDs) as plain `font-mono text-xs` text instead of wrapping them in bordered badges.
- **Prefer calm hierarchy.** Let ~90% of any page use the neutral tokens (`background`, `card`, `muted`, `border`, `foreground`, `muted-foreground`) defined in `resources/css/app.css`. Reserve semantic colors strictly for status, severity, alerts, and toast feedback.

## Semantic Color System (Soft Solid Pastel, 100% Opaque)

Keep all semantic colors defined in shared primitives (`resources/js/components/ui/badge.tsx` and `resources/css/app.css`) rather than hardcoding one-off color utilities in individual pages.

| Role | Light mode (bg / border / text) | Dark mode (bg / border / text) |
| --- | --- | --- |
| `destructive` / `error` / `critical` | `rose-100` / `rose-200` / `rose-800` (`#ffe4e6` / `#fecdd3` / `#9f1239`) | `rose-950` / `rose-800` / `rose-300` (`#4c0519` / `#9f1239` / `#fda4af`) |
| `high` | `orange-100` / `orange-200` / `orange-800` | `orange-950` / `orange-800` / `orange-300` |
| `warning` | `amber-100` / `amber-200` / `amber-900` (`#fef3c7` / `#fde68a` / `#78350f`) | `amber-950` / `amber-800` / `amber-300` (`#451a03` / `#92400e` / `#fcd34d`) |
| `info` | `sky-100` / `sky-200` / `sky-800` (`#e0f2fe` / `#bae6fd` / `#075985`) | `sky-950` / `sky-800` / `sky-300` (`#082f49` / `#075985` / `#7dd3fc`) |
| `success` | `emerald-100` / `emerald-200` / `emerald-800` (`#d1fae5` / `#a7f3d0` / `#065f46`) | `emerald-950` / `emerald-800` / `emerald-300` (`#022c22` / `#065f46` / `#6ee7b7`) |

Always verify WCAG AA contrast (>= 4.5:1) in both light and dark modes whenever introducing or adjusting a token.

## Component Selection & Naming Discipline

- **Never use native `<select>` or `<input type="date">`.** Use `<Combobox>` for searchable dropdowns, `<DatePicker>` for single dates, and `<DateRangePicker>` for `from`–`to` date ranges.
- **Unify date range filters.** When a page filters by a date interval (`from` and `to`), use a single `<DateRangePicker>` with a combined calendar view, clear range highlight, and quick presets — not two disconnected date inputs.
- **Confirm destructive and high-impact actions.** Always wrap deletes, permanent force-deletes, soft-deletes (trash), config resets, and user impersonation in `<ConfirmDialog>` (`AlertDialog`).
- **Distinguish `Dialog` from `Sheet` in names.** Use `<Sheet>` for side drawers, previews, and multi-field configuration panels, and name those wrapper components `*Sheet` (for example, `SecuritySeveritySheet`). Reserve `*Dialog` for centered modal dialogs (`ConfirmDialog`).
- **Consistent feedback channels.** Use Sonner flash toasts for mutation results (configured in `resources/css/app.css` and `resources/js/lib/flash-toast.ts`), `<InputError>` for field-level validation errors, and `<ConfirmDialog>` for pre-action confirmation.

## DataTable, Forms & Typography

- **Key rows by stable ID.** Always pass or rely on `getRowId` (`row.id`) in `DataTable` so row expansion and local state never jump to adjacent rows after deletes or reloads.
- **Keep search state synced with the URL.** External navigation (such as switching tabs) must reset or sync the search input rather than re-submitting stale search terms.
- **Clamp empty pages after deletes.** When deleting the last record on `page > 1`, navigate back to the last non-empty page and never render broken ranges like `Showing 11–10 of 10` or `Page 2 of 1`.
- **Match search placeholders to real backend queries.** Only list fields in `searchPlaceholder` that the server handler actually filters on.
- **Use `tabular-nums` for KPIs and counters.** Apply `tabular-nums` to numeric summary cards so values align cleanly on reload.
- **Use plain monospace for identifiers.** Event keys, route patterns, IPs, and slugs belong in `font-mono text-xs` without unnecessary boxes.
- **Give icon-only buttons an `aria-label`.** Keep clear labels on pagination, close, clear, and expand controls.

## Verification Checklist for UI Changes

Before finishing any UI task:

1. Check light mode and dark mode styling (all opaque, readable contrast).
2. Check responsive behavior (mobile stack vs desktop grid, popovers clamped to viewport width).
3. Run:
   ```sh
   npm run check:fix
   npm run types:check
   npm run check
   npm run build
   npm run build:ssr
   npm run build:pages
   ```
