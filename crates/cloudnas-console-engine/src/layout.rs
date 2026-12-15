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
        scene.footer("<Esc> Exit    <Enter> Preview console");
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
