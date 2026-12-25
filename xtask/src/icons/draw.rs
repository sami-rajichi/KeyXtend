//! Draws an SVG into pixels with resvg, which has no text, fonts or embedded pictures here.

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

use super::frame::Frame;

/// A drawing read from its SVG file.
pub(super) struct Drawing {
    /// The file's bytes.
    pub svg: Vec<u8>,
    tree: Tree,
}

impl Drawing {
    /// Reads `svg`; refuses one that is not valid or not square.
    pub(super) fn parse(svg: Vec<u8>) -> Result<Self, String> {
        let tree = Tree::from_data(&svg, &Options::default(), &Resolvers::default())
            .map_err(|e| e.to_string())?;
        let size = tree.size();
        if size.width().to_bits() != size.height().to_bits() {
            return Err("the drawing is not square".to_string());
        }
        Ok(Self { svg, tree })
    }

    /// The drawing at `px` pixels on each side, on a clear ground.
    pub(super) fn at(&self, px: u16) -> Result<Frame, String> {
        let failed = || format!("no picture of {px} pixels");
        let mut map = Pixmap::new(px.into(), px.into()).ok_or_else(failed)?;
        let scale = f32::from(px) / self.tree.size().width();
        let grow = Transform::from_scale(scale, scale);
        resvg::render(&self.tree, grow, &mut map.as_mut());
        let straight = |p: &resvg::tiny_skia::PremultipliedColorU8| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        };
        Frame::new(px, map.pixels().iter().flat_map(straight).collect()).ok_or_else(failed)
    }
}
