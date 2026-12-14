//! Static development preview only. No terminal control, authentication or power operations.
use cloudnas_console_engine::input::{Console, Key, KeyEvent, MENU, SUPPORT};
use cloudnas_console_engine::{Color, Management, Rect, Renderer, Style, SystemInfo, Viewport};
use cloudnas_hardware::{collect, LinuxSource};
use std::io::{self, Write};
use unicode_width::UnicodeWidthStr;

struct Svg<W>(W);

impl<W: Write> Renderer for Svg<W> {
    type Error = io::Error;

    fn paint(&mut self, rect: Rect, style: Style, text: &str) -> io::Result<()> {
        // A local viewport clips any glyph overhang to the painted cells.
        writeln!(
            self.0,
            r#"<svg x="{}" y="{}" width="{}" height="{}" overflow="hidden">"#,
            rect.x * 10,
            rect.y * 20,
            rect.width * 10,
            rect.height * 20
        )?;
        writeln!(
            self.0,
            r##"<rect width="100%" height="100%" fill="#{:06X}"/>"##,
            style.paper as u32
        )?;
        if !text.is_empty() {
            let escaped = text
                .replace(['\u{fffe}', '\u{ffff}'], "?")
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            writeln!(
                self.0,
                r##"<text style="white-space:pre" y="15" fill="#{:06X}" textLength="{}" lengthAdjust="spacingAndGlyphs">{escaped}</text>"##,
                style.ink as u32,
                text.width() * 10
            )?;
        }
        writeln!(self.0, "</svg>")
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const USAGE: &str = "Usage: preview [welcome|auth|menu|power]";
    let mut args = std::env::args_os().skip(1);
    let mode = args.next().unwrap_or_else(|| "welcome".into());
    let mode = mode.to_str().ok_or(USAGE)?;
    if args.next().is_some() {
        return Err(USAGE.into());
    }

    let mut console = Console::default();
    match mode {
        "welcome" => {}
        "auth" => {
            console.handle(KeyEvent::press(Key::F2));
        }
        "menu" | "power" => {
            // Only this example simulates a successful response to show protected layouts.
            console.handle(KeyEvent::press(if mode == "menu" {
                Key::F2
            } else {
                Key::F12
            }));
            console.handle(KeyEvent::press(Key::Enter));
            let request = console
                .pending_auth()
                .ok_or("Expected an authentication request")?;
            console.authentication_result(request, true);
            if mode == "menu" {
                let index = MENU
                    .iter()
                    .position(|&item| item == SUPPORT)
                    .ok_or("Support menu entry missing")?;
                for _ in 0..index {
                    console.handle(KeyEvent::press(Key::Down));
                }
            }
        }
        _ => return Err(USAGE.into()),
    }

    let inventory = collect(&LinuxSource);
    let cpu = inventory.cpu.as_ref().ok();
    let info = SystemInfo {
        cpu_model: cpu.and_then(|c| c.model.as_deref()),
        logical_processors: cpu.map(|c| c.logical_processors),
        memory_bytes: inventory.memory.ok().map(|m| m.total_bytes),
        management: Management::Unavailable,
    };
    let scene = console.scene(Viewport::new(80, 30)?, &info);
    let mut svg = Svg(io::BufWriter::new(io::stdout().lock()));
    writeln!(
        svg.0,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600" viewBox="0 0 800 600" font-family="DejaVu Sans Mono, monospace" font-size="16" xml:space="preserve">
<title>CloudNAS UI-01 preview — {mode}</title>"#
    )?;
    scene.render(&mut svg)?;
    svg.paint(
        Rect {
            x: 65,
            y: 0,
            width: 15,
            height: 1,
        },
        Style::new(Color::White, Color::Dark),
        " UI-01 PREVIEW",
    )?;
    writeln!(svg.0, "</svg>")?;
    svg.0.flush()?;
    Ok(())
}
