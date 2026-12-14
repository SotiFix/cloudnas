# CloudNAS Design System — Material 3 Expressive
Revision 1 | 2026-12-14 | Design specification, not implemented.
Binding direction CN-016: Material 3 Expressive is the Web UI style. DSM remains a NAS functionality reference only. ESXi-style DCUI/boot/installer/recovery and their exact colors are unchanged. All first-party web applications, authentication, setup, errors and administration screens share this design system. Independent assets and no Google branding. This is an adaptation for a professional storage appliance, not a pixel-copy of Android.

## Visual character
Use bold hierarchy, tonal surfaces, expressive shapes, asymmetrical but aligned dashboard composition, grouped controls, variable typography and purposeful motion. A hero health summary is the main expressive moment. Operational tables, logs, forms and destructive actions remain calm, dense and predictable. No decorative glassmorphism, gradient-heavy dashboards, neon, fake gauges, tiny labels, excessive nested cards or mandatory animations. No Windows-style floating-window desktop as a prerequisite. Proposed primary UX is a route-based adaptive workspace with persistent navigation, tabs and list/detail panels; optional multi-document workspace later, never mandatory for mobile.

## Color system
Brand constants --cn-brand-dark #003B7E and --cn-brand-light #0093D1 remain exact. They are seeds/identity accents, not required text-background pairings on every Web control. Generate and review full Material tonal palettes (primary/secondary/tertiary/neutral/neutral variant/error); dynamic wallpaper/OS color is not required on a browser, brand is the default. User may select light/dark/system and later approved accent variants; semantic statuses never change meaning. No personal data/telemetry to choose a theme. Apply semantic CSS variables instead of raw hex in feature views.

Provisional starting role pairs (CloudNAS-specific, not official generated Material palette; verify contrast and interaction layers before adoption):
| Role | Light | Dark |
|---|---|---|
| primary | #005EA8 | #A6C8FF |
| on-primary | #FFFFFF | #00315D |
| primary-container | #D5E3FF | #00467E |
| on-primary-container | #001B3C | #D5E3FF |
| secondary | #455F78 | #ADC9E5 |
| on-secondary | #FFFFFF | #19334A |
| secondary-container | #CDE5FF | #304B63 |
| on-secondary-container | #102A40 | #CDE5FF |
| tertiary | #006A64 | #80D5CC |
| on-tertiary | #FFFFFF | #003733 |
| tertiary-container | #A5F2E8 | #00504A |
| on-tertiary-container | #00201E | #A5F2E8 |
| surface | #F8FAFF | #111720 |
| on-surface | #181C24 | #E2E5EE |
| surface-container-lowest | #FFFFFF | #0B111A |
| surface-container-low | #F0F4FB | #191F29 |
| surface-container | #E8EDF6 | #1D2430 |
| surface-container-high | #E1E7F0 | #27303C |
| surface-container-highest | #D9E0EB | #323B47 |
| on-surface-variant | #414956 | #C2CAD8 |
| outline | #707987 | #929BAA |
| outline-variant | #C3CAD5 | #414956 |
| error | #BA1A1A | #FFB4AB |
| on-error | #FFFFFF | #690005 |
| error-container | #FFDAD6 | #93000A |
| on-error-container | #410002 | #FFDAD6 |

Additional semantic roles success, warning, info, neutral/unknown, each with foreground/container pairs and icons; keep error distinct from warning and offline distinct from failed. Define success light #14633F on #C8F5DB; dark #9CE8BC on #12462F; warning light #704700 on #FFE2A8; dark #FFDB91 on #523300; info use primary container; neutral use on-surface-variant. Every state includes localized text/icon; charts use patterns/dashes and labels. Exact brand blue #0093D1 should not be paired with small white text without verified contrast. Use contrast-safe on-colors; measure composited state layers and focus outlines too. Dark theme uses tonal surfaces, not inverted colors. No pure black requirement for web.

## Typography and icons
Self-host licensed Roboto Flex variable font candidate with Ukrainian Cyrillic coverage verified; fallback system sans-serif. Roboto Mono or system monospace for hashes, IP, UUID, code and logs; use tabular numerals in metrics/tables. Font licenses and subsets in manifest; no runtime Google Fonts/CDN. Material Symbols Outlined or independently licensed icon set candidate; consistent optical size and stroke; local SVG sprites or subset, no arbitrary remote SVG. Icons alone only for familiar actions with accessible names and tooltips.

Role scale in CSS rem (base 16px, user zoom respected): display 3.5/2.8125/2.25; headline 2/1.75/1.5; title 1.375/1/0.875; body 1/0.875/0.75; label 0.875/0.75/0.6875. Regular body 14–16px, critical labels >=14px, dense secondary data 12px only if readable; no critical info in tiny labels. Use line-height 1.2 headings, 1.4–1.6 body. Weight 400 normal, 500 labels, 600–700 titles/hero. Avoid variable font animation on changing metrics; no layout shift from numbers.

## Shape, density, layout
Proposed token scale: 0, 4, 8, 12, 16, 20, 24, 28, 32, full pill. Hero 28–32px, cards 20–24px, grouped list outer 20–24px/inner 4–8px, menus 12–16px, dialogs 28px; table rows remain aligned not each a pill. Buttons can morph between pill and rounded rectangle on selection/press without shifting geometry. Use 4px base spacing, common 8/12/16/24/32/48. Tonal elevation: use surface tiers, shadows mainly transient overlays. State layers proposed hover 8%, focus/press 12%, review contrast; keyboard focus ring >=2px with offset; disabled state explained where relevant. Comfortable hit area >=48px for touch; desktop compact table visual rows 36–44px with separate comfortable mode and accessible targets. Never rely on hover to expose essential actions.

## Adaptive layout (CSS viewport, not physical pixels)
| Width | Navigation | Layout |
|---|---|---|
| <600px | bottom bar (Home, Storage, Files, More); top app bar | single pane, sheets/fullscreen dialogs, safe-area insets |
| 600–839px | compact rail 80–96px | one or two panes as space allows |
| 840–1199px | expanded rail or collapsible drawer | 2-pane list/detail where viable |
| 1200–1599px | 248–280px persistent drawer / collapsible rail | 12-column dashboard; list/detail |
| >=1600px | persistent/collapsed navigation plus optional inspector | 12-column max-width content; 2–3 panes when useful |

Adapt based on actual available space, pointer and keyboard, not UA. Use container queries for embedded components where practical. Keep stable route and selection when resizing. Dashboard cards can reflow; tables allow local horizontal scroll only when necessary, mobile summary with full details; no whole-page horizontal scroll at 320 CSS px except intrinsically wide data regions. Dialogs use responsive max width (560px ordinary, 720–960 complex), fullscreen on compact; safe area and scrollable body. Drawer must not trap focus unless modal. Sticky table headers/action toolbars must not obscure focused items.

## Motion
Proposed tokens: instant 0, short 100/150ms, standard 200/250ms, emphasized 350/450ms. Use CSS transitions or bounded spring-like easing for selected navigation, button shapes, expanding groups, panels and snackbars. Animate transform/opacity where possible; no continuous decorative animation, no heavy blur, no motion that delays confirmation or conceals errors. Progress only real measured values, indeterminate when unknown; no fabricated wave or percentage. Loading indicator may be expressive but nonessential. Respect prefers-reduced-motion and app setting, remove movement/shape morphing, maintain state feedback; critical health state immediately visible. No layout animation for live charts/tables. Test lower powered mobile.

## Theme and accessibility
Light/dark/system, density comfortable/compact (desktop), locale Ukrainian/English, reduced motion system/override, text zoom via browser. Persist non-sensitive local prefs with validated server profile sync optional; no auth tokens in localStorage. WCAG 2.2 AA target: 4.5:1 normal text, 3:1 large text and meaningful non-text UI, keyboard access, focus visible/not obscured, labels, error suggestions, no color-only status, 200% zoom and 320px reflow, live announcements only meaningful state changes, correct language. Use native semantic HTML first; ARIA only where needed. Dialog focus trap/restore, Escape when safe, no destructive default focus. Screen reader tables headers/captions, sortable labels, chart textual summary and downloadable data, no hover-only tooltip. Full keyboard paths, touch target tests, high contrast/forced colors. No screen reader spam from telemetry.
