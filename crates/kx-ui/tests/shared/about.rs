//! What the app tells the About page, as a released copy or a development build would, with web pages that open nothing;
//! shared by the test binaries that draw the page.

use kx_module_api::page::Action;
use kx_module_api::ports::LinkError;
use kx_ui::{About, Pages};
use std::path::{Path, PathBuf};
use toml::Table;

/// A released copy's version, and the one every build has until a release sets one.
pub const RELEASED: &str = "1.0.0";
pub const UNRELEASED: &str = "0.0.0";
/// The maker's name.
pub const MAKER: &str = "Sami Rajichi";
/// The project's page, and the new-version module's table, from this crate's folder, whose `page` is the website.
const PROJECT: &str = env!("CARGO_PKG_REPOSITORY");
const TABLE: &str = "../kx-mod-news/news.toml";
const PAGE: &str = "page";

/// Each page by its button, from the sources the app reads.
fn addresses() -> [(Action, String); 3] {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(TABLE);
    let text = std::fs::read_to_string(path).expect("the table reads");
    let table: Table = toml::from_str(&text).expect("the table parses");
    let website = table[PAGE].as_str().expect("a page").to_owned();
    let (maker, _) = PROJECT.rsplit_once('/').expect("the maker's page");
    [
        (Action::MakerPage, maker.to_owned()),
        (Action::Website, website),
        (Action::ProblemPage, format!("{PROJECT}/issues")),
    ]
}

/// The web pages, each opened as a test's `open` says.
struct FakePages<F> {
    addresses: [(Action, String); 3],
    open: F,
}

impl<F: Fn(Action) -> Result<(), LinkError> + Send + Sync> Pages for FakePages<F> {
    fn address(&self, page: Action) -> Option<&str> {
        let found = self.addresses.iter().find(|(a, _)| *a == page);
        found.map(|(_, address)| address.as_str())
    }

    fn open(&self, page: Action) -> Result<(), LinkError> {
        (self.open)(page)
    }
}

/// A copy of `version` whose licences are in `licences` and whose pages open by `open`.
pub fn about(
    version: &str,
    licences: PathBuf,
    open: impl Fn(Action) -> Result<(), LinkError> + Send + Sync + 'static,
) -> About {
    About {
        version: version.to_owned(),
        unreleased: version == UNRELEASED,
        maker: MAKER.to_owned(),
        licences,
        pages: Box::new(FakePages {
            addresses: addresses(),
            open,
        }),
    }
}
