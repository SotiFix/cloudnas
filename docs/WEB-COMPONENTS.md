# Material 3 Expressive component contract

All components consume shared semantic tokens, locale keys and accessibility primitives. Rust/Leptos candidate for behavior and component composition; native HTML/CSS; minimal audited JS interop only for browser APIs, chart/canvas or drag operations if necessary. Do not import entire Android Compose library into web. Google @material/web is currently in maintenance mode; it may be evaluated for individual accessible components but must not be a mandatory dependency or described as complete Expressive coverage. Prefer small own reusable components, test WAI-ARIA patterns; do not reinvent proven accessibility behavior needlessly. No runtime CDN, no online fonts, no external analytics; serve from appliance with matching versioned API. Dependencies reviewed and locked.

## Component inventory

Shell components: DesktopCanvas, DesktopShortcut, AppLauncher, Taskbar, TaskButton, WindowFrame, WindowControls, ResizeHandle, WindowSwitcher, DesktopContextMenu, WidgetPanel, WallpaperPicker. See WEB-DESKTOP.md for state and interaction contract.
| Component | Contract |
|---|---|
| AppShell, TopAppBar, NavDrawer, NavRail, NavBar | Adaptive navigation, current route, search, jobs, notifications, profile; keyboard and focus |
| PageHeader, Breadcrumbs, Tabs | Hierarchy, title/subtitle, one primary action, route deep links |
| Button (filled/tonal/outlined/text/elevated), IconButton, FAB | M3 roles; disabled/loading states; only one dominant action; FAB for create where appropriate, never destructive |
| SplitButton, ButtonGroup, SegmentedButton | Related commands, main action distinct from menu; accessible pressed state |
| Card, Hero, ListGroup, ListItem, Divider | Tonal containers, shape grouping, actionable vs static semantics |
| TextField, PasswordField, SearchBar, Select, Combobox | Visible labels, helper/error, validation, autocomplete; never placeholder only |
| Checkbox, Radio, Switch, Slider | Native semantics; switch only immediate reversible setting or clearly staged |
| Chip, FilterChip, StatusChip, Badge | Filter/selection separate from static state; icon/text not color alone |
| Table, Pagination, SortHeader, BulkToolbar | Stable IDs, server sort/filter/paging, selection scope, sticky headers; empty and error |
| ListDetail, Inspector, SideSheet, BottomSheet | Adaptive details, focus handling and responsive behavior |
| Dialog, ConfirmDialog, Wizard, Stepper | Explicit primary/cancel, review, irreversible warning; trap focus only modal |
| Menu, Tooltip, Popover | Keyboard, escape, focus restoration; no essential info solely tooltip |
| Snackbar, Banner, Alert, NotificationCenter | Brief reversible feedback; persistent warning/critical alerts; no only-toast for errors |
| ProgressBar, LoadingIndicator, Skeleton, JobRow | Real determinate progress or indeterminate, screen reader state, cancel only if backend supports |
| Metric, TimeSeries, CapacityBar, DiskGrid, Topology | Actual units, timestamp, legends, accessible alternative, missing data |
| FileList, FileTree, TransferQueue | Virtualization after measurement; paths and ACL safety; keyboard alternative to drag |
| ErrorBoundary, EmptyState, PermissionState, OfflineBanner | Actionable guidance, retry and correlation ID, no fake values |

Component states: enabled/hover/focus/pressed/selected/disabled/loading, invalid and read-only where relevant. All interactive elements show focus and support native keyboard semantics. Buttons do not fire twice while pending; submit state not success until confirmed. Menus and drawers close predictably; ESC never cancels irreversible running jobs. Document slots/props/events, do not spread privileged raw API into feature components. Test each in both themes, reduced motion, compact/expanded and Ukrainian with long labels. Provide local development-only component gallery with fixtures explicitly marked; no demo route/fixtures in production build.

## Application route tree (proposed; inside desktop shell)
Root / redirects to login, required setup, or /desktop. /desktop is the authenticated landing shell; /overview opens the optional Overview app; /setup for authenticated initial setup; /storage/{overview,pools,volumes,disks,cache,spares,jobs}; /files/{shares,browse,transfers}; /control/{general,network,users,groups,permissions,services,certificates,time,updates,power}; /monitor/{overview,cpu,memory,network,storage,processes}; /protection/{snapshots,backups,restore,ups}; /security/{overview,firewall,sessions,audit}; /logs; /packages; /containers; /virtual-machines; /notifications; /jobs; /settings/appearance; /help. Stable resource IDs in paths, no raw device path in authorization. Feature routes only exposed after implemented and authorized, otherwise contextual unavailable message, not simulated controls. Preserve deep link through login only after validating same-origin path and permissions. Back/forward, refresh and resizing preserve safe state; no sensitive query params.

## Desktop and application layout
Global shell: top taskbar, Show Desktop, app launcher, pinned/running app buttons, jobs, external devices when supported, notifications, search, account and widget toggle. Wallpaper workspace with shortcuts, optional right widget column and movable/resizable application windows. No permanent global drawer. Each app may use internal rail, sidebar, tabs and list/detail. Overview is an optional app/widget, not mandatory landing dashboard. Real health, metrics and jobs only; stale/unknown explicit. Compact viewports use full-screen app windows and switcher. See WEB-DESKTOP.md.

## Implementation layout (target, create incrementally)
web/
  design-system/ (Rust components, tokens, icon/font assets, component tests)
  shell/ (desktop, wallpaper, taskbar, launcher, shortcuts, widgets, app registry, window manager, router, adaptive layouts, theme)
  features/ (auth, setup, overview, storage, files, control, monitor, protection, security, logs, packages, containers, virt)
  api-client/ (typed API DTOs, cancellation, jobs/events, safe errors)
  locales/ (en, uk, lint translation keys)
  styles/ (tokens, base, utilities, motion, density)
  tests/ (browser, accessibility, visual)
  assets/ (licensed local static files)

Exact Cargo workspace boundaries decided after FND-01; avoid stub packages. Single token source with generated CSS or reviewed typed mapping, lint hardcoded colors in feature code, public component API and examples. Version design tokens alongside UI and API. Use semantic CSS vars e.g. --cn-sys-color-primary, --cn-sys-color-on-primary, --cn-sys-shape-large, --cn-sys-motion-short. No style duplication per app. Frontend build produces local static versioned assets served by unprivileged Axum service; fallback static error page for WASM load failure. Offline NAS must render UI even if WAN blocked.
