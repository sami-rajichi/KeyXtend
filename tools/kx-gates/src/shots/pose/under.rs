//! What lies under Snip's windows while a scene shows them.

use kx_module_api::ports::Rect;

/// The made-up ground as Snip's frozen screen, and what is taken of it, in the screen's pixels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Under {
    /// The ground that is frozen: the scene's box alone.
    pub screen: Rect,
    /// Its dots per inch, as the test build is drawn.
    pub dpi: u32,
    /// The part that is taken.
    pub part: Rect,
    /// Where the editor opens.
    pub editor: Option<Rect>,
    /// What a cover hides in it.
    pub cover: Option<Rect>,
}
