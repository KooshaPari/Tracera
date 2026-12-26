# Grapheon Motion Design System

**Status**: Draft · **Cluster**: C10 · **Priority**: P2  
**Last Updated**: 2026-07-07

## Principles

1. **Purposeful** — Every animation communicates state change, hierarchy, or feedback
2. **Subtle** — Duration ≤ 300ms for functional, ≤ 600ms for celebratory
3. **Accessible** — Respects `prefers-reduced-motion` at all times
4. **Consistent** — Shared easing curves and durations across all components

## Timing

| Token             | Duration | Usage                             |
| ----------------- | -------- | --------------------------------- |
| `--dur-instant`   | 0ms      | No animation                      |
| `--dur-fast`      | 100ms    | Micro-interactions (hover, focus) |
| `--dur-normal`    | 200ms    | Standard transitions (color, bg)  |
| `--dur-slow`      | 300ms    | Layout / position changes         |
| `--dur-xslow`     | 500ms    | Page transitions, modals          |
| `--dur-celebrate` | 800ms    | Success animations                |

## Easing

| Token           | Curve            | Usage                                             |
| --------------- | ---------------- | ------------------------------------------------- |
| `--ease-linear` | `0, 0, 1, 1`     | Color / opacity only                              |
| `--ease-in`     | `0.4, 0, 1, 1`   | Exit — accelerates away (standard for dismissals) |
| `--ease-out`    | `0, 0, 0.2, 1`   | Enter — decelerates in (standard)                 |
| `--ease-in-out` | `0.4, 0, 0.2, 1` | Emphasis transitions                              |
| `--ease-bounce` | Custom spring    | Celebratory / playful                             |

## CSS Custom Properties

```css
:root {
  /* Duration */
  --dur-instant: 0ms;
  --dur-fast: 100ms;
  --dur-normal: 200ms;
  --dur-slow: 300ms;
  --dur-xslow: 500ms;
  --dur-celebrate: 800ms;

  /* Easing */
  --ease-linear: cubic-bezier(0, 0, 1, 1);
  --ease-in: cubic-bezier(0.4, 0, 1, 1);
  --ease-out: cubic-bezier(0, 0, 0.2, 1);
  --ease-in-out: cubic-bezier(0.4, 0, 0.2, 1);
}
```

## Component Motion Specs

| Component       | Trigger    | Animation               | Duration | Easing               |
| --------------- | ---------- | ----------------------- | -------- | -------------------- |
| Button hover    | :hover     | Background color        | 100ms    | `var(--ease-out)`    |
| Modal open      | trigger    | Opacity + scale(0.95→1) | 200ms    | `var(--ease-out)`    |
| Modal close     | close      | Opacity + scale(1→0.95) | 150ms    | `var(--ease-in)`     |
| Page transition | route      | Fade + slide(0, -8px)   | 300ms    | `var(--ease-out)`    |
| Toast enter     | dispatch   | Slide in from right     | 200ms    | `var(--ease-out)`    |
| Toast exit      | dismiss    | Opacity fade            | 150ms    | `var(--ease-in)`     |
| Skeleton pulse  | loading    | Opacity 0.3↔1.0        | 1500ms   | `var(--ease-in-out)` |
| Success check   | completion | Scale pulse + color     | 400ms    | `var(--ease-out)`    |

## Reduced Motion

```css
@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
  }
}
```

## Implementation Notes

- Use CSS transitions/animations over JS-driven animation where possible
- Prefer animating `transform` and `opacity` for GPU-accelerated, layout-thrashing-free motion. Short `color` / `background-color` transitions remain allowed for immediate state feedback (hover, success) at `--dur-fast` (100ms) or below - they do not trigger layout, and the component table below uses them.
- Avoid animating `width`, `height`, `top`, `left`, `margin`, `padding`
- All interactive elements should have visible focus transitions (not just color)
