//! UI-01: deterministic console layout. No terminal, authentication or OS operations.
pub mod input;
mod layout;
pub mod raster;
mod scene;

pub use layout::{BootView, Management, SystemInfo};
pub use scene::{Color, Rect, Renderer, Scene, SizeError, Style, Viewport};
