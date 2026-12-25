//! The installer's pictures, from the made icons: Windows' icon file, the theme's PNG for the small pictures, and the
//! side picture centred on a clear canvas.

use std::path::PathBuf;

use super::config;
use super::frame::Frame;
use super::made::{ico, picture};
use crate::devtools::paths::join_rel;
use crate::workspace::LoadError;

/// The made files of one icon the installer takes, by their path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pictures {
    /// Windows' icon file.
    pub ico: PathBuf,
    /// The theme's PNG of each small size.
    pub small: Vec<PathBuf>,
    /// The theme's PNG the side picture is made from.
    pub side: PathBuf,
}

/// The made files of the icon `name` at the `small` sizes and the `side` size, from `cargo metadata` JSON; `None` when
/// no icon of that name is made or the theme has no PNG of one of the sizes.
pub(crate) fn pictures(
    json: &str,
    name: &str,
    small: &[u16],
    side: u16,
) -> Result<Option<Pictures>, LoadError> {
    let (root, config) = config::load(json)?;
    let linux = &config.linux;
    let made = config.made.iter().any(|icon| icon.name == name);
    let sized = small
        .iter()
        .chain([&side])
        .all(|px| linux.sizes.contains(px));
    if !made || !sized {
        return Ok(None);
    }
    let png = |px: u16| join_rel(join_rel(root.clone(), &linux.out), &picture(name, px));
    Ok(Some(Pictures {
        ico: join_rel(root.clone(), &ico(name, &config.windows)),
        small: small.iter().map(|px| png(*px)).collect(),
        side: png(side),
    }))
}

/// The square PNG `bytes` centred on a clear canvas of `width` by `height` pixels, as a PNG file; `None` when the
/// bytes hold no square picture or it does not fit.
pub(crate) fn centred(bytes: &[u8], [width, height]: [u16; 2]) -> Option<Vec<u8>> {
    Frame::from_png(bytes)?.centred(width, height)
}
