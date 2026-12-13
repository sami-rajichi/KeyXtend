use super::*;

/// A caller whose environment sets Qt's platform to `value`, if any.
fn caller(value: Option<&str>) -> impl Fn(&str) -> Option<String> + '_ {
    move |name| (name == "QT_QPA_PLATFORM").then(|| value.map(String::from))?
}

/// Qt's platform as `value`, kept from the caller when `theirs`.
fn platform(value: &str, theirs: bool) -> QtVars {
    QtVars {
        vars: vec![("QT_QPA_PLATFORM", value.to_owned())],
        theirs,
    }
}

#[test]
fn the_table_reads() {
    assert!(SHIPPED.is_some(), "qt.toml");
}

#[test]
fn every_window_goes_through_x11_unless_the_caller_picked() {
    let xcb = platform("xcb", false);
    assert_eq!(vars(caller(None)), xcb);
    assert_eq!(vars(caller(Some(""))), xcb, "an empty value is no pick");
    assert_eq!(vars(caller(Some("xcb"))), xcb);
    let offscreen = "offscreen:configfile=/tmp/offscreen.json";
    assert_eq!(
        vars(caller(Some(offscreen))),
        platform(offscreen, true),
        "a test's offscreen run stays"
    );
}
