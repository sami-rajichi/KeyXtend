use super::*;

#[test]
fn a_template_takes_each_value_once_and_refuses_an_unknown_name() {
    let values = Values::from([("a", "@b@".to_owned()), ("b", "x".to_owned())]);
    assert_eq!(fill("1 @a@ @b@", &values).unwrap(), "1 @b@ x");
    assert!(fill("@c@", &values).is_err());
    assert!(fill("@a", &values).is_err());
}

/// A shell script passes its words on by `$@`, which names no value.
#[test]
fn the_shells_own_mark_stays() {
    let values = Values::from([("a", "x".to_owned())]);
    let script = r#"run "$@" @a@; say "$@""#;
    assert_eq!(fill(script, &values).unwrap(), r#"run "$@" x; say "$@""#);
}
