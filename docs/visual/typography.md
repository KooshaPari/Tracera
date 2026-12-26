# Grapheon Typography System

**Status**: Draft · **Cluster**: C10 · **Priority**: P2  
**Last Updated**: 2026-07-07

## Typeface Selection

| Role         | Typeface                | Fallback                                | Source                     |
| ------------ | ----------------------- | --------------------------------------- | -------------------------- |
| UI (Inter)   | Inter Variable          | system-ui, -apple-system, sans-serif    | Google Fonts / self-hosted |
| UI (Display) | Inter Display           | Inter, sans-serif                       | Google Fonts / self-hosted |
| Monospace    | JetBrains Mono Variable | "Fira Code", "Cascadia Code", monospace | Google Fonts / self-hosted |

## Type Scale

| Token       | Size            | Line Height | Weight | Usage                   |
| ----------- | --------------- | ----------- | ------ | ----------------------- |
| `--fs-xs`   | 0.75rem (12px)  | 1.4         | 400    | Caption, metadata       |
| `--fs-sm`   | 0.875rem (14px) | 1.5         | 400    | Body small, table cells |
| `--fs-base` | 1rem (16px)     | 1.6         | 400    | Body default            |
| `--fs-lg`   | 1.125rem (18px) | 1.5         | 500    | Large body, intro       |
| `--fs-xl`   | 1.25rem (20px)  | 1.4         | 600    | Section heading         |
| `--fs-2xl`  | 1.5rem (24px)   | 1.3         | 600    | H3                      |
| `--fs-3xl`  | 2rem (32px)     | 1.25        | 700    | H2                      |
| `--fs-4xl`  | 2.5rem (40px)   | 1.2         | 700    | H1                      |
| `--fs-5xl`  | 3.25rem (52px)  | 1.15        | 800    | Hero / Display          |

## Font Weights

| Token            | Weight | Usage                |
| ---------------- | ------ | -------------------- |
| `--fw-regular`   | 400    | Body, paragraphs     |
| `--fw-medium`    | 500    | Labels, nav items    |
| `--fw-semibold`  | 600    | Subheadings, buttons |
| `--fw-bold`      | 700    | Headings             |
| `--fw-extrabold` | 800    | Hero / emphasis      |

## Implementation

```css
/* Base typography tokens */
:root {
  --font-sans: "Inter Variable", system-ui, -apple-system, sans-serif;
  --font-mono: "JetBrains Mono Variable", "Fira Code", monospace;

  --fs-xs: 0.75rem;
  --fs-sm: 0.875rem;
  --fs-base: 1rem;
  --fs-lg: 1.125rem;
  --fs-xl: 1.25rem;
  --fs-2xl: 1.5rem;
  --fs-3xl: 2rem;
  --fs-4xl: 2.5rem;
  --fs-5xl: 3.25rem;

  --lh-tight: 1.2;
  --lh-normal: 1.5;
  --lh-relaxed: 1.6;

  --fw-regular: 400;
  --fw-medium: 500;
  --fw-semibold: 600;
  --fw-bold: 700;
  --fw-extrabold: 800;
}
```

## Accessibility

- All text meets WCAG AA contrast (4.5:1 normal, 3:1 large)
- Line lengths limited to ~70-80ch for readability
- No font-size smaller than 12px in UI
- Type scale uses `rem` units (respects user font-size preferences)
