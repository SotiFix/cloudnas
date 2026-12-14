//! UI-02 software renderer. Each scanline is tightly packed 0x00RRGGBB.
use crate::{Color, Rect, Renderer, Style, Viewport};
use noto_sans_mono_bitmap::{get_raster, FontWeight, RasterHeight};
use std::io;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

const VIEW: Viewport = Viewport { cols: 80, rows: 30 };

pub struct Raster {
    pixels: Vec<u32>,
    stride: usize,
    left: usize,
    top: usize,
    scale: usize,
    font: RasterHeight,
}

impl Raster {
    /// Center the largest integer-scaled 4:3 canvas that fits, keeping the
    /// margins black. The 4096-pixel limit bounds allocation at 64 MiB.
    pub fn new(width: u32, height: u32) -> io::Result<Self> {
        if !(640..=4096).contains(&width) || !(480..=4096).contains(&height) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported raster dimensions",
            ));
        }
        let (width, height) = (width as usize, height as usize);
        let regular = (width / 800).min(height / 600);
        let compact = (width / 640).min(height / 480);
        let (font, scale) = if regular * 20 >= compact * 16 {
            (RasterHeight::Size20, regular)
        } else {
            (RasterHeight::Size16, compact)
        };
        let cell = font.val() * scale;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(width * height)
            .map_err(io::Error::other)?;
        pixels.resize(width * height, Color::Black as u32);
        Ok(Self {
            pixels,
            stride: width,
            left: (width - VIEW.cols * (cell / 2)) / 2,
            top: (height - VIEW.rows * cell) / 2,
            scale,
            font,
        })
    }

    pub fn viewport(&self) -> Viewport {
        VIEW
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    // Callers bound these pixel coordinates to the canvas before drawing.
    fn fill(&mut self, x: usize, y: usize, width: usize, height: usize, color: Color) {
        for line in y..y + height {
            let start = line * self.stride + x;
            self.pixels[start..start + width].fill(color as u32);
        }
    }

    fn glyph(&mut self, x: usize, y: usize, cluster: &str, ink: Color) {
        let mut chars = cluster.chars();
        let bitmap = |c| get_raster(c, FontWeight::Regular, self.font);
        let Some(glyph) = chars
            .next()
            .filter(|_| chars.next().is_none())
            .and_then(bitmap)
            .or_else(|| bitmap('?'))
        else {
            return;
        };
        // Use a single coverage threshold so every pixel is a palette color.
        for (dy, row) in glyph.rows().enumerate() {
            for (dx, &coverage) in row.iter().take(self.font.val() / 2).enumerate() {
                if coverage >= 96 {
                    self.fill(
                        x + dx * self.scale,
                        y + dy * self.scale,
                        self.scale,
                        self.scale,
                        ink,
                    );
                }
            }
        }
    }
}

impl Renderer for Raster {
    type Error = io::Error;

    fn paint(&mut self, rect: Rect, style: Style, text: &str) -> io::Result<()> {
        if rect.width == 0
            || rect.height == 0
            || rect.width > VIEW.cols.saturating_sub(rect.x)
            || rect.height > VIEW.rows.saturating_sub(rect.y)
            || text.len() > 4096
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid raster layer",
            ));
        }
        let height = self.font.val() * self.scale;
        let width = height / 2;
        let x = self.left + rect.x * width;
        let y = self.top + rect.y * height;
        self.fill(x, y, rect.width * width, rect.height * height, style.paper);

        let mut col = 0;
        for cluster in text.graphemes(true) {
            let cells = cluster.width().max(1);
            if cells > rect.width - col {
                break;
            }
            self.glyph(x + col * width, y, cluster, style.ink);
            col += cells;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{input::Console, Management, SystemInfo};

    #[test]
    fn dimensions_are_bounded_before_allocation() {
        for (w, h) in [
            (639, 480),
            (640, 479),
            (4097, 480),
            (640, 4097),
            (u32::MAX, u32::MAX),
        ] {
            assert!(Raster::new(w, h).is_err());
        }
    }

    // CN-002/003: check the entire rendered frame, including the letterbox.
    #[test]
    fn welcome_palette_and_canvas_bounds() -> io::Result<()> {
        use Color::*;
        let info = SystemInfo {
            cpu_model: None,
            logical_processors: None,
            memory_bytes: None,
            management: Management::Offline,
        };
        for (w, h, left, top) in [
            (640, 480, 0, 0),
            (800, 600, 0, 0),
            (1024, 768, 112, 84),
            (1920, 1080, 320, 60),
        ] {
            let mut raster = Raster::new(w, h)?;
            Console::default()
                .scene(raster.viewport(), &info)
                .render(&mut raster)?;
            let (w, h) = (w as usize, h as usize);
            let pixels = raster.pixels();
            assert_eq!(pixels.len(), w * h);
            assert_eq!(pixels[top * w + left], Dark as u32);
            assert_eq!(pixels[(h / 2) * w + left], Light as u32);
            assert_eq!(pixels[(h - top) * w - left - 1], Black as u32);
            assert!(pixels.contains(&(White as u32)));
            for (y, row) in pixels.chunks_exact(w).enumerate() {
                if y < top || y >= h - top {
                    assert!(row.iter().all(|&p| p == Black as u32));
                } else {
                    assert!(row[..left]
                        .iter()
                        .chain(&row[w - left..])
                        .all(|&p| p == Black as u32));
                }
                assert!(row
                    .iter()
                    .all(|&p| matches!(p, 0 | 0xffffff | 0x003b7e | 0x0093d1)));
            }
        }
        Ok(())
    }

    #[test]
    fn wide_fallback_preserves_spacing_and_cannot_overpaint() -> io::Result<()> {
        let mut r = Raster::new(640, 480)?;
        let rect = Rect {
            x: 77,
            y: 29,
            width: 3,
            height: 1,
        };
        let style = Style::new(Color::White, Color::Light);
        r.paint(rect, style, "界A")?;
        let expected = r.pixels().to_vec();
        r.paint(rect, style, "? A")?;
        assert_eq!(r.pixels(), expected);
        r.paint(rect, style, "A 界")?;
        let clipped = r.pixels().to_vec();
        r.paint(rect, style, "A")?;
        assert_eq!(r.pixels(), clipped);
        r.paint(rect, style, "")?;
        for row in r.pixels().chunks_exact(640).skip(464) {
            assert!(row[..616].iter().all(|&p| p == 0));
            assert!(row[616..].iter().all(|&p| p == Color::Light as u32));
        }
        assert!(r
            .paint(
                Rect {
                    x: usize::MAX,
                    ..rect
                },
                style,
                "X"
            )
            .is_err());
        Ok(())
    }
}
