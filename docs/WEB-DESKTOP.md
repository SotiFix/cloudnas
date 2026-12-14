# CloudNAS Desktop — DSM interaction, Material 3 Expressive appearance
CN-016, CN-017 | 2026-12-14 | Specification only.

## Product direction
After login/setup open actual browser desktop like DSM 7/Xpenology: top taskbar, wallpaper, shortcuts, app launcher, overlapping floating application windows, widgets, notifications and profile. Material 3 Expressive shapes, typography, semantic tokens and motion apply to chrome and app contents. Exact brand seeds #003B7E and #0093D1, contrast-safe tonal roles. Independent code/assets. All windows inside one browser tab; no native window manager or browser popups for normal apps. No permanent global sidebar. Earlier route-based shell superseded; app routes remain deep links. Detailed dimensions and mechanics below are proposed pending owner review.

## Desktop composition
- Top taskbar, proposed 56 CSS px: Show Desktop, Main Menu, brand/hostname, pinned/running apps, active indicator, overflow; right contextual external devices (system device never ejectable), upload queue, storage/jobs, notifications, search, account, widget toggle, optional time. Group less-used items on narrow view.
- Desktop canvas: independent licensed brand wallpaper, solid color or user-uploaded local image, grid-aligned shortcuts, readable captions. Proposed 64px normal/48px compact icons. Pointer and keyboard selection/move. Context menu Open, Pin, Remove shortcut, Arrange, Personalize. Removal never uninstalls or deletes data. Drag launcher item onto desktop, provide non-drag equivalent.
- Launcher: searchable authorized installed app grid, categories, icon/name; pin/open/create shortcut. Anchored tonal panel or full-screen preference. Keyboard, Escape, focus restore. Unavailable app not functional; explain disabled reason. API enforces permissions.
- Widgets: togglable right column, compact sheet, reorder/hide with keyboard alternative. Health, CPU/RAM/network, pool capacity, uptime, hostname, alerts and jobs; real timestamped data, stale/unknown/error states.
- Account: appearance, locale, password/security, logout, authorized shutdown/restart with reauth and confirmation. Search installed apps/help first; permission-filtered data search later. No sensitive results leaked.

## Registry and lifecycle
Stable app ID, localized name/description, licensed icon, route, capability requirements, singleton/multi-instance policy, default/min bounds, compact support and version. Built-ins: Storage Manager, File Manager, Control Panel, Resource Monitor, Security Center, Backup Center, Package Center, Log Center, Task Scheduler, Help, Overview; later Containers, VMs, Drive, Photos, Surveillance only when implemented. Registry trusted bundle + authorized package state, never arbitrary HTML/JS or root access. Singleton focuses/restores existing instance; multi-instance (File Manager proposed) separate session IDs, navigation and draft state. Lazy load, app-local error boundary. Open via desktop/launcher/taskbar/search/notification/deep link; same-origin validated routes and server auth. Back/forward must not reopen stale destructive forms. Minimize preserves UI state, close cancels reads not durable jobs; unsaved edit confirmation. Logout clears private data.

## Window manager
Central deterministic Rust reducer, Leptos presentation candidate. State: WindowId, AppId, route/context, x/y/w/h, restore rect, Normal/Maximized/Minimized mode, prior mode, z-order, active ID, dirty flag, scoped modal stack. Work area from actual viewport minus taskbar/safe area. Events Open, Focus, Move, Resize, Minimize, Maximize, Restore, Close, ShowDesktop, ResizeWorkspace, Switch; optional Snap. One active nonminimized window; bounded z-order/renormalization. Scoped modal above parent, critical/global session overlay above shell.
- Open centered/cascaded, clamp to work area, min size app-specific (420x300 proposed when possible). Title reachable. Focus inactive window without destructive click-through. Active task button may minimize, minimized restores prior mode, multiple instances chooser.
- Title bar icon/title/minimize/maximize/restore/close. Double-click toggles maximize. Drag title not controls, resize edges/corners, pointer capture and cancel on loss; visual transform during drag, commit geometry at end. Accessible keyboard move/resize menu; no required drag or overriding browser shortcuts.
- Maximize work area, preserve normal rect, restore clamped. Optional explicit half-screen snap later. Show Desktop minimizes visible set, second action restores same set; if windows opened/closed meanwhile update set deterministically. No server jobs interrupted.
- Close checks dirty form; irreversible running job not canceled. Destructive modal cannot hide behind unrelated windows. Focus trap and restore scoped to modal; ordinary windows nonmodal labeled regions. Visible switcher and taskbar, keyboard access. Escape only dismisses safe transient UI.
- Resize/zoom/orientation preserves app state and clamps bounds. <600 CSS px fullscreen apps, 600–839 maximized default, 840+ float if work area permits. Switcher and desktop always reachable. Internal layout uses window container width. Touch targets >=48px where feasible and safe areas.

## Personalization
Light/dark/system, wallpaper, icon size/positions, pinned apps, widgets, locale, density, reduced motion. Versioned validated per-user/per-device layout preferences. No auth token/password/key/private paths/mutation drafts/confirmation token in localStorage. Optional opt-in restoration of nonsensitive app IDs and geometry only; never restore privileged modal or stale private data. Logout clears caches/window state; approved non-sensitive appearance only retained per policy. Wallpaper upload validates type/size/dimensions, safe raster decode/re-encode, no active SVG/HTML, approved user data pool (not arbitrary boot disk uploads). Built-in wallpaper/solid available without pool. Debounced bounded writes. Reset appearance independent of OS reset.

## Engineering
web/shell/{desktop,taskbar,launcher,window_manager,app_registry,widgets,preferences,router}; shared design system provides window chrome and controls. App-local sidebar allowed. Pure reducer unit tests, browser visual fixtures and real API integration. Rounded 20–28px frames proposed, tonal active/inactive distinction, restrained shadow and motion; reduced motion. Local resources, no mandatory unmaintained window library. Third-party packages later sandbox/isolated origins and capabilities, no privilege from registration. Never claim fixture is live data.

## Acceptance matrix
| ID | Pass condition |
|---|---|
| D-001 | Login/setup ends at actual desktop; no permanent global sidebar |
| D-002 | Launcher search/open permitted apps, unauthorized denied |
| D-003 | Shortcut creation/removal/reorder, keyboard alternative, no uninstall |
| D-004 | Multiple simultaneous windows, deterministic focus/z-order |
| D-005 | Drag/resize/clamp; title/controls reachable after zoom/resize |
| D-006 | Minimize/maximize/restore/close correct geometry and state |
| D-007 | Taskbar pins, running state, instance chooser, Show Desktop/restore |
| D-008 | Singleton/multi-instance and validated deep links |
| D-009 | Dirty forms/modal focus; no destructive click-through |
| D-010 | Closing/minimizing/reload does not cancel jobs or repeat mutations |
| D-011 | Widgets real/stale/unknown, reorder/hide |
| D-012 | Notifications/jobs/search/profile authorization and logout cleanup |
| D-013 | Per-user preferences; safe wallpaper; no secrets in storage |
| D-014 | Compact full-screen apps/switcher; state retained on resize |
| D-015 | Keyboard switch/move/resize, reduced motion, WCAG review |
| D-016 | Owner-approved empty desktop, launcher, overlapping apps, widgets, light/dark/mobile screenshots; offline assets |

All NOT RUN; visual review and backend safety tests required.
