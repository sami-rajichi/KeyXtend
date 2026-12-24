//! The About page where a newer version saved a section: the page and its keys still open, as they change no setting,
//! and only the new-version rows read only with their own section.

use super::about::{ROWS, WAIT, copy, open, press, shown};
use super::{en, id};
use kx_module_api::page::Action;
use kx_ui::i18n::keys::SET_NEWER;

/// Plan edge 4 reads a newer section only.
#[test]
fn the_page_and_its_keys_still_open() {
    let (r, opened) = copy();
    r.desk.newer(id("kernel"));
    assert_eq!(r.find("about")["readOnly"], false);
    assert_eq!(r.row("features")["readOnly"], true, "the others read only");
    assert_eq!(r.view()["readOnly"], true);
    open(&r);
    for key in ROWS {
        assert_eq!(r.find(key)["readOnly"], false, "{key}");
    }
    assert!(press(&r, "problems"));
    assert_eq!(opened.asked.recv_timeout(WAIT), Ok(Action::ProblemPage));
}

/// The footer tells of a newer version only where a row reads only for it.
#[test]
fn the_page_reads_only_where_the_new_version_rows_do() {
    let (r, _opened) = shown();
    r.desk.newer(id("kernel"));
    let view = r.view();
    assert_eq!(view["readOnly"], false);
    assert_eq!(view["note"], "Pages open in your browser.");
    r.desk.newer(id("news"));
    let view = r.view();
    assert_eq!(view["readOnly"], true);
    assert_eq!(view["note"], en().text(SET_NEWER));
    assert_eq!(view["about"]["look"]["readOnly"], true);
    assert_eq!(r.row("look")["readOnly"], true);
    assert_eq!(r.row("website")["readOnly"], false);
}
