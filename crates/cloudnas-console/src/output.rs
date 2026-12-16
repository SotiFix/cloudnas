use crate::display::{FbDisplay, KmsDisplay};
use crate::terminal::{self, Terminal};
use cloudnas_console_engine::{
    input::Console, raster::Raster, Color, Rect, Renderer, Scene, Style, SystemInfo, Viewport,
};
use std::io::{self, ErrorKind, Write};
use unicode_width::UnicodeWidthStr;

struct Ansi {
    bytes: Vec<u8>,
    serial: bool,
}

impl Renderer for Ansi {
    type Error = io::Error;

    fn paint(&mut self, rect: Rect, style: Style, text: &str) -> io::Result<()> {
        let out = &mut self.bytes;
        for (base, color) in [(30, style.ink), (40, style.paper)] {
            if self.serial {
                let offset = match color {
                    Color::Black => 0,
                    Color::Dark => 4,
                    Color::Light => 6,
                    Color::White => 7,
                };
                write!(out, "\x1b[{}m", base + offset)?;
            } else {
                let [_, r, g, b] = (color as u32).to_be_bytes();
                write!(out, "\x1b[{};2;{r};{g};{b}m", base + 8)?;
            }
        }
        for row in 0..rect.height {
            write!(out, "\x1b[{};{}H", rect.y + row + 1, rect.x + 1)?;
            let line = if row == 0 { text } else { "" };
            out.extend_from_slice(line.as_bytes());
            let blank = rect.width.saturating_sub(line.width());
            out.resize(out.len() + blank, b' ');
        }
        Ok(())
    }
}

enum Device {
    Drm(KmsDisplay),
    Fb(FbDisplay),
}

impl Device {
    fn open(mode: &str) -> io::Result<Self> {
        if !terminal::on_active_vt() {
            return Err(io::Error::new(
                ErrorKind::PermissionDenied,
                "graphics require the active local VT",
            ));
        }
        if mode == "fb" {
            return FbDisplay::open().map(Self::Fb);
        }
        match KmsDisplay::open() {
            Ok(kms) => Ok(Self::Drm(kms)),
            Err(e)
                if mode == "auto"
                    && matches!(e.kind(), ErrorKind::NotFound | ErrorKind::Unsupported) =>
            {
                FbDisplay::open().map(Self::Fb)
            }
            Err(e) => Err(e),
        }
    }
}

pub struct Output<'a> {
    tty: &'a Terminal,
    graphics: Option<(Device, Raster)>,
    serial: bool,
}

impl<'a> Output<'a> {
    pub fn open(mode: &str, tty: &'a mut Terminal) -> io::Result<Self> {
        let mode = if mode == "auto" && terminal::is_serial() {
            "serial"
        } else {
            mode
        };
        if matches!(mode, "drm" | "fb" | "auto") {
            let opened = Device::open(mode).and_then(|device| {
                let (w, h) = match &device {
                    Device::Drm(d) => d.dimensions(),
                    Device::Fb(d) => d.dimensions(),
                };
                let raster = Raster::new(w, h)?;
                tty.enter_graphics()?;
                Ok((device, raster))
            });
            match opened {
                Ok(graphics) => {
                    return Ok(Self {
                        tty,
                        graphics: Some(graphics),
                        serial: false,
                    })
                }
                Err(e) if mode == "auto" => terminal::diagnostic(&format!(
                    "Graphics unavailable ({e}), using terminal output"
                )),
                Err(e) => return Err(e),
            }
        }
        tty.enter_text()?;
        Ok(Self {
            tty,
            graphics: None,
            serial: mode == "serial",
        })
    }

    pub fn name(&self) -> &'static str {
        match self.graphics {
            Some((Device::Drm(_), _)) => "drm",
            Some((Device::Fb(_), _)) => "fb",
            None if self.serial => "serial",
            None => "tty",
        }
    }

    pub fn draw(&mut self, console: &Console, info: &SystemInfo<'_>) -> io::Result<()> {
        self.present(|size| console.demo_scene(size, info))
            .map(|_| ())
    }

    pub fn draw_boot_preview(&mut self) -> io::Result<bool> {
        let visible = self.present(Scene::boot_preview)?;
        if visible {
            terminal::boot_progress("CloudNAS BOOT-01 welcome ready");
        }
        Ok(visible)
    }

    /// False means the resize notice replaced the requested screen.
    pub fn present(&mut self, scene: impl FnOnce(Viewport) -> Scene) -> io::Result<bool> {
        if let Some((device, raster)) = &mut self.graphics {
            if !terminal::on_active_vt() {
                return Err(io::Error::other("active VT changed"));
            }
            scene(raster.viewport()).render(raster)?;
            match device {
                Device::Drm(d) => d.present(raster.pixels()),
                Device::Fb(d) => d.present(raster.pixels()),
            }?;
            return Ok(true);
        }
        let size = rustix::termios::tcgetwinsize(io::stdout())?;
        let (cols, rows) = match (size.ws_col, size.ws_row) {
            (0, _) | (_, 0) if self.serial => (80, 24),
            (w, h) => (usize::from(w).min(240), usize::from(h).min(100)),
        };
        let Ok(viewport) = Viewport::new(cols, rows) else {
            self.tty
                .write_frame(b"\x1b[0m\x1b[2J\x1b[HResize to 64x16 or larger. Ctrl-C exits.")?;
            return Ok(false);
        };
        let mut ansi = Ansi {
            bytes: Vec::new(),
            serial: self.serial,
        };
        scene(viewport).render(&mut ansi)?;
        self.tty.write_frame(&ansi.bytes)?;
        Ok(true)
    }

    pub fn restore(&mut self) -> io::Result<()> {
        match &mut self.graphics {
            Some((Device::Drm(d), _)) => d.restore(),
            Some((Device::Fb(d), _)) => d.restore(),
            None => Ok(()),
        }
    }
}
