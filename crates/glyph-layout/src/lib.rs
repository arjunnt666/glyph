//! Flex-inspired layout engine.

pub mod engine;
pub mod node;
pub mod style;

pub use engine::LayoutEngine;
pub use node::{LayoutNode, NodeId};
pub use style::{Align, FlexDirection, FlexWrap, Justify, Style};

use glyph_core::Rect;

#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub root: NodeId,
    pub bounds: Rect<f32>,
}
