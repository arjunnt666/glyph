//! Render backends: SVG and a canvas command list.

use glyph_core::{Result, Size};
use glyph_scene::Scene;

pub mod canvas;
pub mod svg;

pub use canvas::CanvasRenderer;
pub use svg::SvgRenderer;

pub trait Renderer {
    fn render(&mut self, scene: &Scene, size: Size<f32>) -> Result<Vec<u8>>;
}
