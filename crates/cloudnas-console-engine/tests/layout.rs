//! CN-002/003/007/009/015: inspect actual emitted layers, including focus styles.
use cloudnas_console_engine::input::{Console, Key, KeyEvent, MENU};
use cloudnas_console_engine::{
    BootView, Color, Management, Rect, Renderer, Scene, Style, SystemInfo, Viewport,
};
use std::convert::Infallible;
use std::net::SocketAddr;
use unicode_width::UnicodeWidthStr;

struct Snapshot {
    size: (usize, usize),
    layers: Vec<(Rect, Style, String)>,
}

impl Renderer for Snapshot {
    type Error = Infallible;

    fn paint(&mut self, rect: Rect, style: Style, text: &str) -> Result<(), Self::Error> {
        assert!(rect.width > 0 && rect.height > 0);
        assert!(rect.x + rect.width <= self.size.0);
        assert!(rect.y + rect.height <= self.size.1);
        assert!(text.width() <= rect.width);
        assert!(!text.chars().any(char::is_control));
        assert_ne!(style.ink, style.paper);
        self.layers.push((rect, style, text.into()));
        Ok(())
    }
}

impl Snapshot {
    fn new(scene: Scene) -> Self {
        let mut snapshot = Self {
            size: scene.viewport().dimensions(),
            layers: vec![],
        };
        scene.render(&mut snapshot).unwrap();
        snapshot
    }

    fn style_at(&self, x: usize, y: usize) -> Style {
        self.layers
            .iter()
            .rev()
            .find(|(r, _, _)| {
                (r.x..r.x + r.width).contains(&x) && (r.y..r.y + r.height).contains(&y)
            })
            .expect("unpainted cell")
            .1
    }

    fn contains(&self, value: &str) -> bool {
        self.layers.iter().any(|(_, _, s)| s.contains(value))
    }
}

fn system(management: Management<'_>) -> SystemInfo<'_> {
    SystemInfo {
        cpu_model: None,
        logical_processors: None,
        memory_bytes: None,
        management,
    }
}

fn frame(console: &Console, management: Management<'_>) -> Snapshot {
    Snapshot::new(console.scene(Viewport::new(80, 30).unwrap(), &system(management)))
}

fn press(console: &mut Console, key: Key) {
    console.handle(KeyEvent::press(key));
}

fn approve(console: &mut Console) {
    press(console, Key::Enter);
    console.authentication_result(console.pending_auth().unwrap(), true);
}

#[test]
fn exact_palette_and_welcome_bands() {
    assert_eq!(Color::Dark as u32, 0x003b7e);
    assert_eq!(Color::Light as u32, 0x0093d1);
    assert_eq!(Color::Black as u32, 0);
    assert_eq!(Color::White as u32, 0xffffff);
    let frame = frame(&Console::default(), Management::Offline);
    assert_eq!(frame.style_at(0, 14), Style::new(Color::White, Color::Dark));
    assert_eq!(
        frame.style_at(0, 15),
        Style::new(Color::Black, Color::Light)
    );
    assert_eq!(
        frame.style_at(79, 29),
        Style::new(Color::White, Color::Black)
    );
    assert!(frame.contains("CPU model unknown") && frame.contains("Memory: Unknown"));
    assert!(frame.contains("<F2>") && frame.contains("<F12>"));
}

#[test]
fn boot_01_welcome_has_a_bounded_dialog_and_read_only_choices() {
    for (cols, rows) in [(64, 16), (80, 30), (81, 31), (240, 100)] {
        let scene = Scene::boot_preview(Viewport::new(cols, rows).unwrap());
        let frame = Snapshot::new(scene);
        assert!(frame.contains(concat!("CloudNAS ", env!("CARGO_PKG_VERSION"))));
        assert!(frame.contains("Welcome to the CloudNAS Installer"));
        assert!(frame.contains("Installation is disabled. No disks are changed."));
        assert!(frame.contains("<Esc> Exit") && frame.contains("<Enter> Preview console"));
        assert_eq!(frame.style_at(0, 0).paper, Color::Dark);
        assert_eq!(frame.style_at(0, rows / 2).paper, Color::Light);
        assert_eq!(frame.style_at(0, rows - 1).paper, Color::Black);
        let left = (cols - 56) / 2;
        let top = (rows - 10) / 2;
        assert_eq!(frame.style_at(left, top).paper, Color::White);
        assert_eq!(frame.style_at(left + 55, top + 9).paper, Color::White);
    }
}

fn boot_view() -> BootView<'static> {
    BootView {
        build: "abcdef012345",
        firmware: "UEFI",
        backend: "drm",
        status: "Reading hardware inventory",
        completed: 1,
        total: 2,
        failed: false,
        lines: &[],
    }
}

#[test]
fn boot_02_splash_uses_supplied_inventory_and_clamps_to_the_viewport() {
    let info = SystemInfo {
        cpu_model: Some("Test processor"),
        logical_processors: Some(3),
        memory_bytes: Some(712 * 1024 * 1024),
        management: Management::Unavailable,
    };
    let mut view = boot_view();
    for (cols, rows) in [(64, 16), (65, 17), (80, 30), (240, 100)] {
        let size = Viewport::new(cols, rows).unwrap();
        let frame = Snapshot::new(Scene::boot_splash(size, &info, &view));
        for label in [
            concat!("CloudNAS ", env!("CARGO_PKG_VERSION")),
            "Build abcdef012345",
            "Test processor",
            "Logical processors: 3",
            "Memory: 712 MiB",
            "Firmware: UEFI",
            "Display: drm",
            "Starting CloudNAS",
            view.status,
            "1 of 2 complete",
            "<F11> Boot log",
        ] {
            assert!(frame.contains(label), "missing {label}");
        }
        assert_eq!(frame.style_at(0, 0).paper, Color::Dark);
        assert_eq!(frame.style_at(0, rows / 2).paper, Color::Light);
        assert_eq!(frame.style_at(0, rows - 1).paper, Color::Black);
        assert_eq!(
            frame.style_at(cols / 2 - 1, rows / 2 + 5).paper,
            Color::White
        );
        assert_eq!(frame.style_at(cols / 2, rows / 2 + 5).paper, Color::Black);
        assert!(Snapshot::new(Scene::live_welcome(size)).contains("<F11> Boot log"));
        assert!(!Snapshot::new(Scene::boot_preview(size)).contains("<F11>"));
    }
    view.failed = true;
    view.status = "Live root checksum mismatch";
    let frame = Snapshot::new(Scene::boot_splash(
        Viewport::new(64, 16).unwrap(),
        &info,
        &view,
    ));
    assert!(frame.contains("Startup failed") && frame.contains(view.status));
    assert!(frame.contains("<F11> Boot log") && frame.contains("<Esc> Exit"));
    assert!(!frame.contains("Starting CloudNAS"));
}

#[test]
fn boot_02_progress_never_wraps_or_invents_a_total() {
    let size = Viewport::new(80, 30).unwrap();
    let info = system(Management::Unavailable);
    for (completed, total, filled) in [
        (0, 12, Some(0)),
        (1, 3, Some(24)),
        (usize::MAX - 1, usize::MAX, Some(73)),
        (usize::MAX, usize::MAX, Some(74)),
        (0, 0, None),
        (usize::MAX, 1, None),
    ] {
        let view = BootView {
            completed,
            total,
            ..boot_view()
        };
        let frame = Snapshot::new(Scene::boot_splash(size, &info, &view));
        if let Some(count) = filled {
            for x in 0..74 {
                let paper = if x < count {
                    Color::White
                } else {
                    Color::Black
                };
                assert_eq!(frame.style_at(3 + x, 20).paper, paper);
            }
        } else {
            assert!(frame.contains("Progress unavailable"));
            assert!(!frame.contains(" complete"));
        }
    }
}

#[test]
fn boot_02_log_follows_the_tail_and_scrolls_without_crossing_either_end() {
    let size = Viewport::new(64, 16).unwrap();
    let empty = Snapshot::new(Scene::boot_log(size, &boot_view(), usize::MAX));
    assert!(empty.contains("No boot events recorded."));
    let lines: Vec<_> = (1..=30).map(|n| format!("Event {n:02}\x1b")).collect();
    let view = BootView {
        lines: &lines,
        ..boot_view()
    };
    for (offset, first, end) in [(0, 19, 30), (1, 18, 29), (usize::MAX, 1, 12)] {
        let frame = Snapshot::new(Scene::boot_log(size, &view, offset));
        assert!(frame.contains("CloudNAS boot log"));
        assert!(frame.contains(&format!("Lines {first}-{end} of 30")));
        assert!(frame.contains("<Up/Down> Scroll    <F11> Back"));
        for n in 1..=30 {
            assert_eq!(
                frame.contains(&format!("Event {n:02}?")),
                (first..=end).contains(&n)
            );
        }
    }
    let large = Snapshot::new(Scene::boot_log(
        Viewport::new(240, 100).unwrap(),
        &view,
        100,
    ));
    assert!(large.contains("Lines 1-30 of 30"));
}

#[test]
fn only_confirmed_concrete_listeners_get_urls() {
    let c = Console::default();
    for (state, hint) in [
        (Management::Loading, "Checking"),
        (Management::Offline, "No network"),
        (Management::Unavailable, "Web service unavailable"),
        (Management::Listening(&[]), "No usable"),
    ] {
        let snapshot = frame(&c, state);
        assert!(snapshot.contains(hint));
        assert!(!snapshot.contains("https://"));
    }
    let endpoints: Vec<SocketAddr> = [
        "0.0.0.0:443",
        "[::]:443",
        "[::ffff:127.0.0.1]:443",
        "[fe80::1]:443",
        "224.0.0.1:443",
        "255.255.255.255:443",
        "192.0.2.1:0",
        "192.0.2.1:443",
        "[2001:db8::2]:8443",
    ]
    .iter()
    .map(|s| s.parse().unwrap())
    .collect();
    let snapshot = frame(&c, Management::Listening(&endpoints));
    let urls: Vec<_> = snapshot
        .layers
        .iter()
        .filter(|(_, _, s)| s.starts_with("https://"))
        .map(|(r, _, s)| (r.y, s.as_str()))
        .collect();
    assert_eq!(
        urls,
        [
            (18, "https://192.0.2.1/"),
            (19, "https://[2001:db8::2]:8443/")
        ]
    );
}

#[test]
fn bounded_scenes_on_compact_and_large_displays() {
    for (cols, rows) in [
        (0, 0),
        (63, 24),
        (80, 15),
        (241, 30),
        (80, 101),
        (usize::MAX, usize::MAX),
    ] {
        assert!(Viewport::new(cols, rows).is_err());
    }
    let long_model = "CPU\x1b[31m".to_owned() + &"界".repeat(200);
    let endpoints = ["192.0.2.100:8080".parse().unwrap(); 128];
    let info = SystemInfo {
        cpu_model: Some(&long_model),
        ..system(Management::Listening(&endpoints))
    };
    for (cols, rows) in [
        (64, 16),
        (64, 24),
        (80, 30),
        (102, 38),
        (192, 54),
        (240, 100),
    ] {
        let size = Viewport::new(cols, rows).unwrap();
        let mut c = Console::default();
        let snapshot = Snapshot::new(c.scene(size, &info));
        assert!(snapshot.contains("CPU?[31m"));
        assert!(snapshot
            .layers
            .iter()
            .filter(|(_, _, s)| s.starts_with("https://"))
            .all(|(r, _, _)| r.y < rows - 1));
        for key in [Key::F2, Key::F12] {
            press(&mut c, key);
            assert!(Snapshot::new(c.scene(size, &info)).contains("Password"));
            approve(&mut c);
            for _ in 0..MENU.len() {
                let snap = Snapshot::new(c.scene(size, &info));
                assert!(snap.contains("<Esc>"));
                if key == Key::F2 {
                    assert!(snap
                        .layers
                        .iter()
                        .any(|(rect, style, text)| text == MENU[c.selected()]
                            && style.paper == Color::Black
                            && rect.y < rows - 1));
                }
                press(&mut c, Key::Down);
            }
            press(&mut c, Key::Escape);
        }
    }
}

#[test]
fn authentication_focus_pending_and_failure_are_distinct() {
    let mut c = Console::default();
    press(&mut c, Key::F2);
    let snapshot = |c: &Console| frame(c, Management::Unavailable);
    assert_eq!(snapshot(&c).style_at(31, 12).paper, Color::White);
    press(&mut c, Key::Tab);
    assert_eq!(snapshot(&c).style_at(31, 14).paper, Color::White);
    press(&mut c, Key::Enter);
    assert!(snapshot(&c).contains("Authenticating..."));
    c.authentication_result(c.pending_auth().unwrap(), false);
    assert!(snapshot(&c).contains("Authentication failed."));
    press(&mut c, Key::Escape);
    assert!(!snapshot(&c).contains("Password"));
    press(&mut c, Key::F12);
    assert!(!snapshot(&c).contains("Authentication failed."));
    approve(&mut c);
    assert!(snapshot(&c).contains("Separate confirmation required."));
}

#[test]
fn render_errors_propagate() {
    struct Broken;
    impl Renderer for Broken {
        type Error = &'static str;
        fn paint(&mut self, _: Rect, _: Style, _: &str) -> Result<(), Self::Error> {
            Err("display disconnected")
        }
    }
    let scene =
        Console::default().scene(Viewport::new(80, 30).unwrap(), &system(Management::Offline));
    assert_eq!(scene.render(&mut Broken), Err("display disconnected"));
}
