//! The desk's words as masks: how strong the ink is in each pixel. `gdi` sets them in the book's own fonts, in memory.

pub mod gdi;
pub mod ready;

/// A word as it is laid on the desk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    /// Its width in pixels.
    pub w: i32,
    /// Its height in pixels.
    pub h: i32,
    /// The ink's strength, row by row from the top.
    pub ink: Vec<u8>,
}

/// What sets words.
pub trait Letters {
    /// The width and height of `text` in pixels.
    fn size(&self, text: &str) -> Result<(i32, i32), String>;
    /// How far from the start of `text` each character begins, and where the last one ends.
    fn edges(&self, text: &str) -> Result<Vec<i32>, String>;
    /// `text` as a mask of its `size`.
    fn mask(&self, text: &str) -> Result<Mask, String>;
}

/// Letters all as wide as they are high, each a full block, for tests.
#[cfg(test)]
pub struct Blocks(pub i32);

#[cfg(test)]
impl Letters for Blocks {
    fn size(&self, text: &str) -> Result<(i32, i32), String> {
        Ok((super::area::coord(text.chars().count()) * self.0, self.0))
    }

    fn edges(&self, text: &str) -> Result<Vec<i32>, String> {
        let count = super::area::coord(text.chars().count());
        Ok((0..=count).map(|n| n * self.0).collect())
    }

    fn mask(&self, text: &str) -> Result<Mask, String> {
        let (w, h) = self.size(text)?;
        let ink = vec![u8::MAX; super::area::len(w) * super::area::len(h)];
        Ok(Mask { w, h, ink })
    }
}
