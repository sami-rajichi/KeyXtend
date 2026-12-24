//! No source, however broken, makes a reader panic.

use std::collections::BTreeMap;

use proptest::prelude::*;

use super::super::address::Links;
use super::super::faults::Faults;
use super::super::ftl;
use super::super::pictures::Pictures;
use super::super::sources::File;
use super::super::{drawing, holes, html, personal, script, style};

/// The marks the readers look for, and letters of one to four bytes.
const MARKS: &str = "{ } {{ }} < > </ <!-- --> \" ' = =\" /* */ url( URL( ) \\ \\u @ @picture $ -> [ ] * . - a = <b> </b> <a name= &a; image-set( --kx- var( <svg> /> a é ض 😀 script \
    https:// :// www. example.com /home/ /users/ //";
/// The most of them in one text.
const MOST: usize = 24;

/// Texts made of those marks, with spaces and line ends among them.
fn marks() -> impl Strategy<Value = String> {
    let mut all: Vec<&str> = MARKS.split(' ').collect();
    all.extend([" ", "\n"]);
    let some = prop::collection::vec(prop::sample::select(all), 0..MOST);
    some.prop_map(|p| p.concat())
}

proptest! {
    #[test]
    fn no_text_makes_a_reader_panic(body in marks()) {
        let (links, mut faults) = (Links::default(), Faults::default());
        let mut pictures = Pictures::new(BTreeMap::new(), &BTreeMap::new(), &[], &links);
        let _ = (ftl::read(&body, true), ftl::read(&body, false));
        let _ = (holes::split(&body), html::read(&body));
        drawing::check("a", &body, &mut faults);
        personal::check("a", &body, true, &links, &mut faults);
        let file = File { name: "a".into(), body };
        script::join(std::slice::from_ref(&file), &[], &mut faults);
        style::join(std::slice::from_ref(&file), &mut pictures, &mut faults);
    }
}
