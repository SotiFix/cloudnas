# Direct Console User Interface and visual standard
CN-002/003/007/009/015

## Reference and design
ESXi 8.0 independent visual reference, not code reuse. Collect lawful screenshots by version/build and owner approval; record viewport and state in tests/visual/manifest. Do not redistribute proprietary images or fonts without rights. Base canvas 800x600 (proposed), 4:3 aspect, integer scale/letterbox where possible; test 640x480, 1024x768, 1920x1080 and IPMI KVM. Exact RGB replacements: dark blue #003B7E, light blue #0093D1. Black #000000, white #FFFFFF; preserve reference contrast and highlight behavior. English text, licensed monospaced bitmap-like font, no gradients/rounded cards/animations/new decorative menu icons. Use CloudNAS name/logo and authentic version/build. No fabricated hardware values.

## Screen catalogue
- Loader: black field, component list, real progress, boot options/recovery hints.
- Boot splash: top dark blue, lower light blue, product/build, actual CPU/RAM, status/progress. Errors show reason and diagnostic shortcut.
- Installer: centered bordered dialog, title bar, consistent selection, footer key hints; all states in BOOT-INSTALLER.
- Welcome DCUI: top dark section with product/build, CPU count/model, memory; lower light section with management URLs (DHCP/static), F2 Customize System/View Logs and F12 Shut Down/Restart. No URL until listener/address available; display network/API failure and recovery hint. IPv6 URL bracket syntax; multiple addresses handled without overlap.
- Auth: centered dialog over background, login, masked password, Enter/Esc; rate limit; generic errors; clear on cancel/timeout.
- System Customization: light-blue left menu, dark-blue right detail pane, thin divider, black/white selection and footer. Keyboard focus and scroll, disabled options explain reason.
- Network submenu, adapter list, VLAN, IPv4, IPv6, DNS, DNS suffixes; actual persisted/current values; modal editing, apply/discard and rollback.
- Keyboard selection; troubleshooting (shell/SSH/management agents); logs; support info; reset config confirmation.
- Power auth + shutdown/restart choice with active workload warning; progress screen.
- Recovery slot selection, restore config, diagnostics; kernel failure display best effort (firmware/kernel hard failure may prevent renderer).
- Shutdown/reboot: service stop, sync, unmount progress; no fake completion.

## Menu behavior
| Item | Behavior |
|---|---|
| Configure Password | PAM-authenticated change; confirm; invalidate relevant sessions |
| Configure Management Network | Adapter selection, VLAN, IPv4, IPv6, DNS, suffixes |
| Restart Management Network | Confirm restart, no arbitrary shell, report result |
| Test Management Network | Link, gateway, configured DNS, hostname resolution; bounded |
| Network Restore Options | Restore last confirmed config; explicit confirmation |
| Configure Keyboard | List and preview layout; commit only after confirmation |
| Troubleshooting Options | Enable/disable shell and SSH; timed access; restart management agents |
| View System Logs | Kernel, service, audit logs with paging and redaction |
| View Support Information | Build, hardware, network, diagnostics; redact secrets |
| Reset System Configuration | Reset settings only; preserve data and encryption key warnings; separate recovery |

Storage provisioning stays in Web UI/CLI, not new DCUI menus. F2 opens authentication then customization; F12 authenticated power; Enter accepts, Esc cancel/back; arrows navigate; Tab changes fields; F9 installer back; F11 EULA/install. Alt+F1 shell (disabled by default), Alt+F2 DCUI, Alt+F11 informational console, Alt+F12 kernel logs; map Linux VTs appropriately (do not assume tty1 is DCUI). In raw/KMS mode route VT switching safely; serial fallback documented. Shift+O and Shift+R only during boot. Respect actual key behavior verified against reference, including alternate keys if firmware intercepts.

## Engine design
Pure layout/scene tree -> renderer trait -> DRM/KMS, framebuffer, TTY and serial implementations. Single console owner with systemd/VT handling, restore terminal on error, panic cleanup best effort; no busy redraw. Input event abstraction with physical key, modifiers, repeat, layout; handle UTF-8 width and clipping. Widgets: text, menu, field, password, dialog, list, progress, footer. Theme constant source; test color output and pixel bounds. Password buffer zeroized where practical; no password in render snapshots/logs. Async IPC with timeout; UI remains navigable on backend failure. Use actual OS metrics from inventory service; fixtures only in tests/demo clearly labeled. Display error, degraded and loading states distinct.

Acceptance: capture boot, every installer page, welcome, each modal/menu, logs, recovery and power. Compare against owner-approved CloudNAS baselines at fixed viewport, palette exact for solid areas; test keyboard paths and truncation. Visual tolerance only for font rendering differences approved by owner. Verify no stock login/banner in normal flow. Physical console and IPMI testing required.

## Linux preview (UI-02)
The standalone `cloudnas-console --demo` exercises UI-01 scenes using Linux input
and read-only inventory. The preview marks every screen, discards printable input
and simulates a successful login on Enter. It cannot change settings, start a shell
or execute power requests. Do not enter credentials. See the [VM test procedure](../tests/qemu/README.md).

| Backend | Selection and constraints |
|---|---|
| `tty` (default) | Matched terminal input and output, procfs, 64×16 minimum, 240×100 maximum content. ANSI RGB requests may be quantized by the terminal. |
| `serial` | Basic ANSI colors. Assume 80×24 if the terminal reports no size. Keep the existing line speed. |
| `drm` | Foreground active Linux VT in text mode, one connected display, an active mode and DRM master on card0. Uses alternating XRGB8888 buffers. |
| `fb` | Same VT requirement, linear XRGB8888 fb0 with zero offsets. Require DRM master if card0 exists. Verify mode before writing or restoring. |
| `auto` | Recognize numbered ttyS, ttyUSB, ttyAMA and ttyACM serial terminals first. Otherwise try DRM on an active local VT. Try fbdev when DRM is absent or unsupported. Use text on setup failure. |

Explicit requests fail if the requested backend cannot start. Guest pixels use the
four palette colors and Noto Sans Mono bitmap glyphs with a question mark for
unsupported clusters. The 80×30 cell canvas scales in integer steps from 800×600 or
640×480 and centers on black. Supported output bounds are 640×480 to 4096×4096.

Run graphics only in a dedicated test VM. The caller supplies the active text VT.
On exit the demo attempts to restore scanout, text mode and termios. ANSI cleanup
requests a visible cursor and normal wrapping. A stalled terminal can miss escape
sequences, so output times out independently of termios restoration. Forced kills
cannot run cleanup. Production VT ownership, switching, hotplug recovery, PAM,
privilege separation and physical display validation remain open.
