use cloudnas_core::{BRAND_DARK, BRAND_LIGHT};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Color {
    Black = 0,
    White = 0xffffff,
    Dark = BRAND_DARK,
    Light = BRAND_LIGHT,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub ink: Color,
    pub paper: Color,
}

impl Style {
    pub const fn new(ink: Color, paper: Color) -> Self {
        Self { ink, paper }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizeError;

impl std::fmt::Display for SizeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("console requires 64..=240 columns and 16..=100 rows")
    }
}

impl std::error::Error for SizeError {}

/// Validated cell dimensions. The smallest layout fits the entire action footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    pub(crate) cols: usize,
    pub(crate) rows: usize,
}

impl Viewport {
    pub fn new(cols: usize, rows: usize) -> Result<Self, SizeError> {
        if !(64..=240).contains(&cols) || !(16..=100).contains(&rows) {
            return Err(SizeError);
        }
        Ok(Self { cols, rows })
    }

    pub fn dimensions(self) -> (usize, usize) {
        (self.cols, self.rows)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

/// Paint an opaque rectangle, then its optional first-line text. Coordinates and
/// text are clipped to the viewport before reaching a backend.
pub trait Renderer {
    type Error;
    fn paint(&mut self, rect: Rect, style: Style, text: &str) -> Result<(), Self::Error>;
}

#[derive(Debug)]
pub struct Scene {
    pub(crate) size: Viewport,
    pub(crate) layers: Vec<(Rect, Style, String)>,
}

impl Scene {
    pub fn viewport(&self) -> Viewport {
        self.size
    }

    pub fn render<R: Renderer>(&self, renderer: &mut R) -> Result<(), R::Error> {
        for (rect, style, text) in &self.layers {
            renderer.paint(*rect, *style, text)?;
        }
        Ok(())
    }

    pub(crate) fn fill(&mut self, x: usize, y: usize, width: usize, height: usize, style: Style) {
        self.push(
            Rect {
                x,
                y,
                width,
                height,
            },
            style,
            "",
        );
    }

    pub(crate) fn line(&mut self, x: usize, y: usize, width: usize, style: Style, text: &str) {
        self.push(
            Rect {
                x,
                y,
                width,
                height: 1,
            },
            style,
            text,
        );
    }

    fn push(&mut self, mut rect: Rect, style: Style, text: &str) {
        rect.width = rect.width.min(self.size.cols.saturating_sub(rect.x));
        rect.height = rect.height.min(self.size.rows.saturating_sub(rect.y));
        if rect.width != 0 && rect.height != 0 {
            self.layers.push((rect, style, clipped(text, rect.width)));
        }
    }
}

// Bound the scan before segmenting untrusted hardware labels. Replace unsafe
// terminal controls and bidi overrides, keep whole printable grapheme clusters.
fn clipped(text: &str, mut remaining: usize) -> String {
    let text = if text.len() > 4096 { "Unknown" } else { text };
    let mut out = String::new();
    for cluster in text.graphemes(true) {
        let width = cluster.width();
        let unsafe_char = |c: char| {
            c.is_control()
                || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        };
        let (glyph, cells) = if width == 0 || cluster.chars().any(unsafe_char) {
            ("?", 1)
        } else {
            (cluster, width)
        };
        if cells > remaining {
            break;
        }
        out.push_str(glyph);
        remaining -= cells;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_by_cells_and_keep_graphemes_intact() {
        assert_eq!(clipped("Іе\u{301}界!", 3), "Іе\u{301}");
        assert_eq!(clipped("Іе\u{301}界!", 4), "Іе\u{301}界");
        assert_eq!(clipped("a👩‍💻b", 2), "a");
        assert_eq!(clipped("a👩‍💻b", 3), "a👩‍💻");
        assert_eq!(clipped("a\x1b\r\n\u{202e}z", 8), "a???z");
        assert_eq!(clipped(&"x".repeat(4097), 64), "Unknown");
    }
}
