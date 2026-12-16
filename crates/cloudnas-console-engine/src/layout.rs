use crate::input::{Console, Purpose, Screen, MENU, POWER};
use crate::{Color::*, Scene, Style, Viewport};
use cloudnas_core::{PRODUCT_NAME, PRODUCT_VERSION};
use std::net::SocketAddr;

const DARK: Style = Style::new(White, Dark);
const LIGHT: Style = Style::new(Black, Light);
const SELECTED: Style = Style::new(White, Black);
const FIELD: Style = Style::new(Black, White);

/// Only the service owner can confirm an HTTPS listener. Interface addresses
/// alone must never be treated as active management endpoints.
#[derive(Debug, Clone, Copy)]
pub enum Management<'a> {
    Loading,
    Offline,
    Unavailable,
    Listening(&'a [SocketAddr]),
}

#[derive(Debug)]
pub struct SystemInfo<'a> {
    pub cpu_model: Option<&'a str>,
    pub logical_processors: Option<u32>,
    pub memory_bytes: Option<u64>,
    pub management: Management<'a>,
}

/// BOOT-02. The caller supplies actual progress and redacted events, oldest first.
/// A zero total means the amount of remaining work is unknown.
#[derive(Debug)]
pub struct BootView<'a> {
    pub build: &'a str,
    pub firmware: &'a str,
    pub backend: &'a str,
    pub status: &'a str,
    pub completed: usize,
    pub total: usize,
    pub failed: bool,
    pub lines: &'a [String],
}

// Bound values before interpolating them into a label. Scene clips by cell width.
fn boot_label(value: &str) -> &str {
    if value.len() > 4096 || value.trim().is_empty() {
        "Unknown"
    } else {
        value
    }
}

fn management_url(socket: SocketAddr) -> Option<String> {
    use std::net::IpAddr;
    let ip = socket.ip().to_canonical();
    if socket.port() == 0 || ip.is_unspecified() || ip.is_multicast() || ip.is_loopback() {
        return None;
    }
    if let SocketAddr::V6(v6) = socket {
        if v6.scope_id() != 0 || v6.ip().is_unicast_link_local() {
            return None;
        }
    }
    let host = match ip {
        IpAddr::V4(addr) if addr.is_broadcast() => return None,
        IpAddr::V4(addr) => addr.to_string(),
        IpAddr::V6(addr) => format!("[{addr}]"),
    };
    Some(match socket.port() {
        443 => format!("https://{host}/"),
        port => format!("https://{host}:{port}/"),
    })
}

impl Console {
    /// Pure layout. Never accept a password, even for a masked preview.
    pub fn scene(&self, size: Viewport, info: &SystemInfo<'_>) -> Scene {
        self.layout(size, info, false)
    }

    /// Explicitly mark an interactive development preview on every screen.
    pub fn demo_scene(&self, size: Viewport, info: &SystemInfo<'_>) -> Scene {
        let mut scene = self.layout(size, info, true);
        let label = " DEMO | Ctrl-C exits ";
        scene.line(size.cols - label.len(), 0, label.len(), SELECTED, label);
        scene
    }

    fn layout(&self, size: Viewport, info: &SystemInfo<'_>, demo: bool) -> Scene {
        let mut scene = Scene::background(size);
        let title = format!("{PRODUCT_NAME} {PRODUCT_VERSION}");
        match self.screen() {
            Screen::Welcome => scene.welcome(&title, info),
            Screen::Authenticate(purpose) => {
                scene.dialog(
                    &title,
                    match purpose {
                        Purpose::Customize => "Authentication Required: System Customization",
                        Purpose::Power => "Authentication Required: Shut Down / Restart",
                    },
                );
                scene.authentication(self, demo);
            }
            Screen::Customization => scene.menu(self.selected(), &title, info),
            Screen::Power => {
                scene.dialog(&title, "Shut Down / Restart");
                scene.power(self.selected(), demo);
            }
        }
        scene
    }
}

impl Scene {
    fn background(size: Viewport) -> Self {
        let mut scene = Self {
            size,
            layers: Vec::new(),
        };
        scene.fill(0, 0, size.cols, size.rows, DARK);
        scene
    }

    /// BOOT-01 exposes read-only navigation only. No installer transaction exists.
    pub fn boot_preview(size: Viewport) -> Self {
        Self::installer_welcome(size, "<Esc> Exit    <Enter> Preview console")
    }

    pub fn live_welcome(size: Viewport) -> Self {
        Self::installer_welcome(
            size,
            "<Esc> Exit    <Enter> Preview console    <F11> Boot log",
        )
    }

    fn installer_welcome(size: Viewport, hints: &str) -> Self {
        let mut scene = Self::background(size);
        scene.dialog(
            &format!("{PRODUCT_NAME} {PRODUCT_VERSION}"),
            &format!("Welcome to the {PRODUCT_NAME} Installer"),
        );
        let x = (size.cols - 56) / 2 + 4;
        let y = (size.rows - 10) / 2;
        for (row, text) in [
            (2, "This is a read-only development preview."),
            (4, "Open the local console to view hardware"),
            (5, "details and explore the system menus."),
            (7, "Installation is disabled. No disks are changed."),
        ] {
            scene.line(x, y + row, 48, DARK, text);
        }
        scene.footer(hints);
        scene
    }

    pub fn boot_splash(size: Viewport, info: &SystemInfo<'_>, view: &BootView<'_>) -> Self {
        let mut scene = Self::background(size);
        let Viewport { cols, rows } = size;
        let split = rows / 2;
        let top = (split - 7) / 2;
        let width = cols - 6;
        scene.line(
            3,
            top,
            20,
            DARK,
            &format!("{PRODUCT_NAME} {PRODUCT_VERSION}"),
        );
        scene.line(
            23,
            top,
            width - 20,
            DARK,
            &format!("Build {}", boot_label(view.build)),
        );
        scene.hardware(3, top, width, info);
        scene.line(
            3,
            top + 6,
            width / 2,
            DARK,
            &format!("Firmware: {}", boot_label(view.firmware)),
        );
        scene.line(
            3 + width / 2,
            top + 6,
            width - width / 2,
            DARK,
            &format!("Display: {}", boot_label(view.backend)),
        );

        scene.fill(0, split, cols, rows - split, LIGHT);
        let heading = if view.failed {
            "Startup failed"
        } else {
            "Starting CloudNAS"
        };
        scene.line(
            3,
            split + 1,
            width,
            if view.failed { SELECTED } else { LIGHT },
            heading,
        );
        scene.line(3, split + 3, width, LIGHT, boot_label(view.status));
        let (done, total) = (view.completed, view.total);
        if total > 0 && done <= total {
            // The multiplication must not wrap, even for counters near usize::MAX.
            let filled = (width as u128 * done as u128 / total as u128) as usize;
            scene.fill(3, split + 5, width, 1, SELECTED);
            scene.fill(3, split + 5, filled, 1, FIELD);
            scene.line(
                3,
                (split + 7).min(rows - 2),
                width,
                LIGHT,
                &format!("{done} of {total} complete"),
            );
        } else {
            scene.line(3, split + 5, width, LIGHT, "Progress unavailable");
        }
        scene.footer(if view.failed {
            "<F11> Boot log    <Esc> Exit"
        } else {
            "<F11> Boot log"
        });
        scene
    }

    /// A scroll offset of zero follows the newest events. Older lines are above.
    pub fn boot_log(size: Viewport, view: &BootView<'_>, scroll: usize) -> Self {
        let mut scene = Self::background(size);
        let Viewport { cols, rows } = size;
        let visible = rows - 4;
        let total = view.lines.len();
        let first = total.saturating_sub(visible).saturating_sub(scroll);
        let end = first + visible.min(total);
        scene.fill(0, 0, cols, 2, LIGHT);
        scene.line(2, 1, 21, LIGHT, &format!("{PRODUCT_NAME} boot log"));
        scene.fill(0, 2, cols, rows - 3, SELECTED);
        if total == 0 {
            scene.line(2, 3, cols - 4, SELECTED, "No boot events recorded.");
        } else {
            scene.line(
                24,
                1,
                cols - 26,
                LIGHT,
                &format!("Lines {}-{end} of {total}", first + 1),
            );
            for (row, line) in view.lines[first..end].iter().enumerate() {
                scene.line(2, 3 + row, cols - 4, SELECTED, line);
            }
        }
        scene.fill(0, rows - 1, cols, 1, LIGHT);
        scene.line(
            2,
            rows - 1,
            cols - 4,
            LIGHT,
            "<Up/Down> Scroll    <F11> Back",
        );
        scene
    }

    fn footer(&mut self, hints: &str) {
        let Viewport { cols, rows } = self.size;
        self.fill(0, rows - 1, cols, 1, SELECTED);
        self.line(2, rows - 1, cols - 4, SELECTED, hints);
    }

    fn hardware(&mut self, x: usize, top: usize, width: usize, info: &SystemInfo<'_>) {
        self.line(
            x,
            top + 2,
            width,
            DARK,
            info.cpu_model
                .filter(|s| s.len() <= 4096 && !s.trim().is_empty())
                .unwrap_or("CPU model unknown"),
        );
        let count = info
            .logical_processors
            .filter(|n| *n > 0)
            .map_or_else(|| "Unknown".into(), |n| n.to_string());
        self.line(
            x,
            top + 3,
            width,
            DARK,
            &format!("Logical processors: {count}"),
        );
        let memory = info.memory_bytes.filter(|n| *n > 0).map_or_else(
            || "Unknown".into(),
            |n| format!("{} MiB", n / (1024 * 1024)),
        );
        self.line(x, top + 4, width, DARK, &format!("Memory: {memory}"));
    }

    fn welcome(&mut self, title: &str, info: &SystemInfo<'_>) {
        let Viewport { cols, rows } = self.size;
        let split = rows / 2;
        let top = (split - 6) / 2;
        self.line(3, top, cols - 6, DARK, title);
        self.hardware(3, top, cols - 6, info);
        self.fill(0, split, cols, rows - split, LIGHT);
        self.line(3, split + 1, cols - 6, LIGHT, "Management network");
        let start = split + 3;
        let status = match info.management {
            Management::Loading => "Checking management service...",
            Management::Offline => "No network connection. Check the management adapter.",
            Management::Unavailable => "Web service unavailable. Use the local console.",
            Management::Listening(endpoints) => {
                let mut next = start;
                for socket in endpoints.iter().take(64) {
                    if next >= rows - 2 {
                        break;
                    }
                    let Some(url) = management_url(*socket) else {
                        continue;
                    };
                    // Do not display a partially clipped URL.
                    if url.len() <= cols - 6 {
                        self.line(3, next, cols - 6, LIGHT, &url);
                        next += 1;
                    }
                }
                if next == start {
                    "No usable management address. Check network settings."
                } else {
                    ""
                }
            }
        };
        if !status.is_empty() {
            self.line(3, start, cols - 6, LIGHT, status);
        }
        self.footer("<F2> Customize System/View Logs");
        let power = "<F12> Shut Down/Restart";
        self.line(
            cols - 2 - power.len(),
            rows - 1,
            power.len(),
            SELECTED,
            power,
        );
    }

    fn dialog(&mut self, title: &str, heading: &str) {
        let Viewport { cols, rows } = self.size;
        let x = (cols - 56) / 2;
        let y = (rows - 10) / 2;
        self.fill(0, rows / 2, cols, rows - rows / 2, LIGHT);
        self.line(3, 1, cols - 6, DARK, title);
        self.fill(x, y, 56, 10, FIELD);
        self.fill(x + 1, y + 1, 54, 8, DARK);
        self.line(x + 2, y, 52, FIELD, heading);
    }

    fn authentication(&mut self, console: &Console, demo: bool) {
        let x = (self.size.cols - 56) / 2 + 4;
        let y = (self.size.rows - 10) / 2;
        for (i, label) in ["Login name", "Password"].iter().enumerate() {
            let row = y + 2 + i * 2;
            self.line(x, row, 14, DARK, label);
            let focus = console.password_focused() == (i == 1);
            self.line(
                x + 15,
                row,
                32,
                if focus { FIELD } else { SELECTED },
                if focus { "_" } else { "" },
            );
        }
        let message = if demo {
            "Press Enter to preview. Do not type credentials."
        } else if console.pending_auth().is_some() {
            "Authenticating..."
        } else if console.authentication_denied() {
            "Authentication failed."
        } else {
            "Administrator credentials required."
        };
        self.line(x, y + 7, 48, DARK, message);
        self.footer(if demo {
            "<Tab> Next field    <Enter> Preview   <Esc> Cancel"
        } else {
            "<Tab> Next field    <Enter> Log in    <Esc> Cancel"
        });
    }

    fn power(&mut self, selected: usize, demo: bool) {
        let x = (self.size.cols - 56) / 2 + 4;
        let y = (self.size.rows - 10) / 2;
        self.line(
            x,
            y + 2,
            48,
            DARK,
            "Review active workloads before proceeding.",
        );
        for (i, label) in POWER.iter().enumerate() {
            self.line(
                x,
                y + 4 + i,
                48,
                if selected == i { FIELD } else { DARK },
                label,
            );
        }
        if demo {
            self.line(x, y + 7, 48, DARK, "Power actions disabled in this demo.");
            self.footer("<Up/Down> Select    <Esc> Cancel");
        } else {
            self.line(x, y + 7, 48, DARK, "Separate confirmation required.");
            self.footer("<Up/Down> Select    <Enter> Review    <Esc> Cancel");
        }
    }

    fn menu(&mut self, selected: usize, title: &str, info: &SystemInfo<'_>) {
        let Viewport { cols, rows } = self.size;
        let divider = (cols / 2).clamp(32, 48);
        self.line(2, 1, cols - 4, DARK, "System Customization");
        self.fill(0, 3, divider, rows - 4, LIGHT);
        self.fill(divider, 3, 1, rows - 4, FIELD);
        let visible = rows - 7;
        let first = (selected + 1).saturating_sub(visible);
        for (offset, item) in MENU.iter().skip(first).take(visible).enumerate() {
            let style = if first + offset == selected {
                SELECTED
            } else {
                LIGHT
            };
            self.line(1, 5 + offset, divider - 2, style, item);
        }
        let x = divider + 2;
        let width = cols - x - 1;
        self.line(x, 5, width, DARK, MENU[selected]);
        if MENU[selected] == crate::input::SUPPORT {
            self.line(x, 7, width, DARK, title);
            self.hardware(x, 7, width, info);
        } else {
            self.line(x, 7, width, DARK, "Service unavailable.");
            self.line(x, 8, width, DARK, "No changes can be applied.");
        }
        self.footer("<Up/Down> Select    <Esc> Back");
    }
}
