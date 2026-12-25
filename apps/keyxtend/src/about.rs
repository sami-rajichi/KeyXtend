//! What the About page tells of this copy (P14): the version and maker it was built with, the licences' folder beside
//! the program, and the one table of the web pages its keys open. The window asks by a button alone, so no address ever
//! comes from a setting, a file or the window, and the `ui` module needs no `OpenLink` (ADR-0041).

use crate::news;
use kx_kernel::KERNEL;
use kx_module_api::ModuleId;
use kx_module_api::page::Action;
use kx_module_api::ports::{Link, LinkError, WebLink};
use kx_platform::LICENCES_DIR;
use kx_ui::{About, Hub, Pages};
use std::path::Path;
use std::sync::Arc;

/// The version this copy was built with, the workspace's one.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// That version as the packages read it in the finished program (`kx_platform::stamp`).
pub const STAMP: &str = kx_platform::version_stamp!();
/// Who makes the app, as the root manifest names them for the programs' facts (`build/facts.rs`).
const MAKER: &str = env!("KX_MAKER");
/// The project's page, whose owner's page is the maker's, and its part for problems.
const PROJECT: &str = env!("CARGO_PKG_REPOSITORY");
const PROBLEMS: &str = env!("KX_PROBLEMS");
/// The kernel's rows that only some copies have something to show for.
const WEBSITE_ROW: &str = "website";
const PARTS_ROW: &str = "parts";

/// The page's web pages, opened through the platform's web link.
struct Web {
    link: Arc<dyn WebLink>,
    pages: Vec<(Action, Link)>,
}

impl Web {
    /// The page behind button `act`.
    fn page(&self, act: Action) -> Option<&Link> {
        self.pages.iter().find(|(a, _)| *a == act).map(|(_, l)| l)
    }
}

impl Pages for Web {
    fn address(&self, page: Action) -> Option<&str> {
        self.page(page).map(Link::expose)
    }

    fn open(&self, page: Action) -> Result<(), LinkError> {
        let link = self.page(page).ok_or(LinkError::Unavailable)?;
        self.link.open(link)
    }
}

/// Hands `hub` what this copy, whose program is in `exe_dir`, tells, its pages opening through `link`; gives the rows to
/// leave out.
pub fn hand(hub: &Hub, exe_dir: &Path, link: &Arc<dyn WebLink>) -> Vec<(ModuleId, &'static str)> {
    let about = of(exe_dir, Arc::clone(link));
    let hidden = hides(&about);
    hub.set_about(about);
    hidden
}

/// What this copy, whose program is in `exe_dir`, tells; its pages open through `link`.
fn of(exe_dir: &Path, link: Arc<dyn WebLink>) -> About {
    About {
        version: news::version(),
        unreleased: !news::released(news::mine()),
        maker: MAKER.to_owned(),
        licences: exe_dir.join(LICENCES_DIR),
        pages: Box::new(Web {
            link,
            pages: pages(),
        }),
    }
}

/// Every page this build holds, by its button.
fn pages() -> Vec<(Action, Link)> {
    let maker = PROJECT.rsplit_once('/').map(|(maker, _)| maker.to_owned());
    let own = [
        (Action::MakerPage, maker),
        (Action::ProblemPage, Some(format!("{PROJECT}/{PROBLEMS}"))),
    ];
    let own = own.into_iter().filter_map(|(act, address)| {
        let link = Link::new(address?).ok()?;
        Some((act, link))
    });
    own.chain(website().map(|link| (Action::Website, link)))
        .collect()
}

/// The website, whose one source is the new-version module's table.
#[cfg(feature = "mod-news")]
fn website() -> Option<Link> {
    kx_mod_news::Table::shipped().ok().map(|t| t.page)
}

/// None: this build leaves out the module whose table names it.
#[cfg(not(feature = "mod-news"))]
fn website() -> Option<Link> {
    None
}

/// The page's rows that this copy has nothing to show for: the website without its address, and the parts by others
/// without their licences' folder.
fn hides(about: &About) -> Vec<(ModuleId, &'static str)> {
    let no_website = about.pages.address(Action::Website).is_none();
    let no_parts = !about.licences.is_dir();
    let rows = [(no_website, WEBSITE_ROW), (no_parts, PARTS_ROW)];
    rows.into_iter()
        .filter_map(|(no, row)| no.then_some((KERNEL, row)))
        .collect()
}

#[cfg(test)]
mod tests;
