//! The files the icon tool makes: each one's place, its pictures, its bytes and its check.

use std::path::Path;

use kx_theme::Themes;
use kx_theme::assets::{ICON_EXT, icon_file};

use super::config::{Icon, IconsConfig, Linux, Windows};
use super::draw::Drawing;
use super::frame::Frame;
use super::{IconError, icns, ico};
use crate::devtools::paths::{SEP, join_rel};

/// The icon theme's folder for drawings, and the one in each size's folder that holds apps' icons.
const SCALABLE: &str = "scalable";
const APPS: &str = "apps";
/// Each made file's type.
pub(super) const ICO_EXT: &str = "ico";
pub(super) const ICNS_EXT: &str = "icns";
const PNG_EXT: &str = "png";

/// What a made file holds.
enum Body {
    /// Windows' icon of these pictures, as PNG from this many pixels up.
    Ico(Vec<Frame>, u16),
    /// The Mac's icon of these pictures, for these sizes in points.
    Icns(Vec<Frame>, Vec<u16>),
    /// One PNG picture.
    Png(Frame),
    /// A drawing as it is.
    Svg(Vec<u8>),
}

/// One file the icon tool makes.
pub(super) struct Made {
    /// Its `/`-separated path under the workspace root.
    pub rel: String,
    body: Body,
}

impl Made {
    /// The file's bytes.
    pub(super) fn bytes(&self) -> Result<Vec<u8>, String> {
        match &self.body {
            Body::Ico(frames, png_from) => ico::write(frames, *png_from),
            Body::Icns(frames, points) => icns::write(points, frames),
            Body::Png(frame) => frame.to_png(),
            Body::Svg(svg) => Ok(svg.clone()),
        }
    }

    /// Whether `bytes` hold the same pictures, each value within `tolerance`, or the same drawing.
    pub(super) fn holds(&self, bytes: &[u8], tolerance: u8) -> bool {
        let near = |want: &[Frame], got: Option<Vec<Frame>>| {
            got.is_some_and(|got| {
                let pairs = want.iter().zip(&got);
                got.len() == want.len() && pairs.into_iter().all(|(a, b)| a.near(b, tolerance))
            })
        };
        match &self.body {
            Body::Ico(frames, png_from) => near(frames, ico::read(bytes, *png_from)),
            Body::Icns(frames, points) => near(frames, icns::read(points, bytes)),
            Body::Png(frame) => {
                Frame::from_png(bytes).is_some_and(|got| frame.near(&got, tolerance))
            }
            Body::Svg(svg) => svg == bytes,
        }
    }
}

/// One icon's drawings, and the size under which the small one serves.
struct Pair {
    full: Drawing,
    small: Drawing,
    small_below: u16,
}

impl Pair {
    /// The pictures of `sizes` pixels.
    fn frames(&self, sizes: &[u16]) -> Result<Vec<Frame>, String> {
        let one = |px: &u16| {
            let small = *px < self.small_below;
            let drawing = if small { &self.small } else { &self.full };
            drawing.at(*px)
        };
        sizes.iter().map(one).collect()
    }
}

/// Every file `config` asks for, drawn afresh from the drawings under `root`.
pub(super) fn all(root: &Path, config: &IconsConfig) -> Result<Vec<Made>, IconError> {
    let themes = Themes::shipped().map_err(|e| IconError::Drawing(e.to_string()))?;
    let assets = join_rel(root.to_path_buf(), &config.assets);
    let mut files = Vec::new();
    for icon in &config.made {
        let open = |at: &str| open(&themes, &assets, at);
        let pair = Pair {
            full: open(&icon.full)?,
            small: open(&icon.small)?,
            small_below: themes.icons.app.small_below,
        };
        let made = one(icon, &pair, config);
        files.extend(made.map_err(|e| IconError::Drawing(format!("{}: {e}", icon.name)))?);
    }
    Ok(files)
}

/// The drawing `icons.toml` names at `at`, such as `app.full`.
fn open(themes: &Themes, assets: &Path, at: &str) -> Result<Drawing, IconError> {
    let failed = |why: String| IconError::Drawing(format!("{at}: {why}"));
    let name = themes.icons.at(at);
    let name = name.ok_or_else(|| failed("icons.toml names no drawing there".to_string()))?;
    let file = icon_file(assets, name).ok_or_else(|| failed(format!("no file for {name}")))?;
    let svg = std::fs::read(file).map_err(|e| failed(e.to_string()))?;
    Drawing::parse(svg).map_err(failed)
}

/// The files of `icon` for every system.
fn one(icon: &Icon, pair: &Pair, config: &IconsConfig) -> Result<Vec<Made>, String> {
    let name = &icon.name;
    let (windows, macos, linux) = (&config.windows, &config.macos, &config.linux);
    let mut files = vec![Made {
        rel: ico(name, windows),
        body: Body::Ico(pair.frames(&windows.sizes)?, windows.png_from),
    }];
    if icon.macos {
        let frames = pair.frames(&icns::pixels(&macos.points)?)?;
        files.push(Made {
            rel: path(&[&macos.out, &format!("{name}.{ICNS_EXT}")]),
            body: Body::Icns(frames, macos.points.clone()),
        });
    }
    let frames = pair.frames(&linux.sizes)?.into_iter().map(Body::Png);
    let bodies = frames.chain([Body::Svg(pair.full.svg.clone())]);
    let themed = theme(name, linux).into_iter().zip(bodies);
    files.extend(themed.map(|(file, body)| Made {
        rel: path(&[&linux.out, &file]),
        body,
    }));
    Ok(files)
}

/// The icon theme's files for the icon `name`, as paths in its folder: a picture of each size, then the drawing.
pub(super) fn theme(name: &str, linux: &Linux) -> Vec<String> {
    let drawing = path(&[SCALABLE, APPS, &format!("{name}.{ICON_EXT}")]);
    linux
        .sizes
        .iter()
        .map(|px| picture(name, *px))
        .chain([drawing])
        .collect()
}

/// The icon theme's picture of `name` at `px` pixels, as its path in the theme's folder.
pub(super) fn picture(name: &str, px: u16) -> String {
    path(&[&format!("{px}x{px}"), APPS, &format!("{name}.{PNG_EXT}")])
}

/// Windows' icon file of `name`, as its path under the workspace root.
pub(super) fn ico(name: &str, windows: &Windows) -> String {
    path(&[&windows.out, &format!("{name}.{ICO_EXT}")])
}

/// `parts` as one `/`-separated path.
fn path(parts: &[&str]) -> String {
    parts.join(&SEP.to_string())
}
