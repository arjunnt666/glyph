//! C ABI entry points used by the wasm build.

use glyph_core::Size;
use glyph_render::{Renderer, SvgRenderer};
use glyph_scene::Scene;

/// Renders an empty scene and returns the SVG length in bytes, or 0 on error.
/// Mostly useful as a smoke test that the module loaded.
#[no_mangle]
pub extern "C" fn glyph_render_empty_svg(width: f32, height: f32) -> u32 {
    SvgRenderer::new()
        .render(&Scene::new(), Size::new(width, height))
        .map(|b| b.len() as u32)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn glyph_version() -> *const std::os::raw::c_char {
    c"0.1.0".as_ptr()
}
