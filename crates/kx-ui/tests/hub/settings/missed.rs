//! A page of the About page that did not open (P14, ADR-0114): its row's line shows the address alone and readers hear
//! there that it did not open, while the footer says so with the warning icon, until the next click.

use super::about::{press, shown};
use kx_module_api::ports::LinkError;
use serde_json::Value as Json;

/// The row whose page does not open, its hint not its address, and the address.
const KEY: &str = "problems";
const ADDRESS: &str = "github.com/sami-rajichi/KeyXtend/issues";

#[test]
fn a_page_that_did_not_open_shows_its_address_and_the_footer_says_so_until_the_next_click() {
    let (r, opened) = shown();
    let hint = r.find(KEY)["hint"].clone();
    opened.refusals.lock().unwrap().push(LinkError::Refused(5));
    assert!(press(&r, KEY));
    while r.row(KEY)["note"].is_null() {
        r.wait();
    }
    let row = r.row(KEY);
    assert_eq!(row["note"], ADDRESS, "the line holds the address alone");
    let heard = format!("{ADDRESS} did not open in the browser.");
    assert_eq!(row["heard"], heard.as_str());
    assert_eq!(row["hint"], hint);
    let view = r.view();
    assert_eq!(view["note"], "The page did not open.");
    assert_eq!(view["noteIcon"], "circle-alert");
    assert_eq!(r.row("maker")["note"], Json::Null, "its own row alone");
    r.woken();
    assert!(press(&r, "maker"));
    assert_eq!(r.woken(), 1, "drawn again");
    let row = r.row(KEY);
    assert_eq!(row["note"], Json::Null, "the hint is back");
    assert_eq!(row.get("heard"), None);
    assert_eq!(r.view()["note"], "Pages open in your browser.");
}
