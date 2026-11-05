use crate::Renderer;
use glyph_core::{Affine, Result, Size};
use glyph_path::{Path, PathCmd};
use glyph_scene::{Scene, SceneNode};

/// Flat list of 2d-canvas calls. Curves are approximated with line segments
/// (quads/cubics go to their end point), which is enough for a debug backend.
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasCmd {
    Save,
    Restore,
    Transform([f32; 6]),
    BeginPath,
    MoveTo(f32, f32),
    LineTo(f32, f32),
    ClosePath,
    Fill,
    Stroke,
    FillText(String, f32, f32),
}

#[derive(Default)]
pub struct CanvasRenderer {
    pub commands: Vec<CanvasCmd>,
}

impl CanvasRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    fn transform(&mut self, t: &Affine) {
        if *t != Affine::default() {
            self.commands.push(CanvasCmd::Transform([
                t.m11, t.m12, t.m21, t.m22, t.m31, t.m32,
            ]));
        }
    }

    fn path(&mut self, path: &Path) {
        self.commands.push(CanvasCmd::BeginPath);
        for cmd in path.cmds.iter() {
            let c = match cmd {
                PathCmd::MoveTo(p) => CanvasCmd::MoveTo(p.x, p.y),
                PathCmd::LineTo(p)
                | PathCmd::QuadTo(_, p)
                | PathCmd::CubicTo(_, _, p)
                | PathCmd::ArcTo { to: p, .. } => CanvasCmd::LineTo(p.x, p.y),
                PathCmd::Close => CanvasCmd::ClosePath,
            };
            self.commands.push(c);
        }
    }

    fn walk(&mut self, node: &SceneNode) {
        match node {
            SceneNode::Group {
                transform,
                children,
            } => {
                self.commands.push(CanvasCmd::Save);
                self.transform(transform);
                for c in children {
                    self.walk(c);
                }
                self.commands.push(CanvasCmd::Restore);
            }
            SceneNode::Path {
                path,
                paint,
                transform,
            } => {
                self.commands.push(CanvasCmd::Save);
                self.transform(transform);
                self.path(path);
                match paint {
                    glyph_paint::Paint::Fill(_) => self.commands.push(CanvasCmd::Fill),
                    glyph_paint::Paint::Stroke(_) => self.commands.push(CanvasCmd::Stroke),
                    glyph_paint::Paint::FillAndStroke { .. } => {
                        self.commands.push(CanvasCmd::Fill);
                        self.commands.push(CanvasCmd::Stroke);
                    }
                }
                self.commands.push(CanvasCmd::Restore);
            }
            SceneNode::Text { run, transform, .. } => {
                self.commands.push(CanvasCmd::Save);
                self.transform(transform);
                self.commands.push(CanvasCmd::FillText(
                    run.text.clone(),
                    0.0,
                    run.style.font_size,
                ));
                self.commands.push(CanvasCmd::Restore);
            }
            SceneNode::LayoutRef { .. } => {}
        }
    }
}

impl Renderer for CanvasRenderer {
    /// Fills `self.commands`; the returned bytes are empty.
    fn render(&mut self, scene: &Scene, _size: Size<f32>) -> Result<Vec<u8>> {
        self.commands.clear();
        if let Some(root) = &scene.root {
            self.walk(root);
        }
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_becomes_closed_path() {
        let mut scene = Scene::new();
        scene.set_root(SceneNode::Path {
            path: Path::rect(0.0, 0.0, 4.0, 4.0),
            paint: glyph_paint::Paint::Fill(glyph_paint::Fill {
                color: glyph_core::Color::Solid(glyph_core::Rgba::rgb(0.0, 0.0, 0.0)),
                rule: glyph_paint::FillRule::NonZero,
            }),
            transform: Affine::default(),
        });
        let mut r = CanvasRenderer::new();
        r.render(&scene, Size::new(10.0, 10.0)).unwrap();
        assert!(r.commands.contains(&CanvasCmd::ClosePath));
        assert!(r.commands.contains(&CanvasCmd::Fill));
    }
}
