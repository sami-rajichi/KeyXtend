//! The system key's icon by host name (ADR-0065): our drawing of the Windows logo, Apple's command sign, and none on
//! the free desktops, which show the key's word.

use super::*;

#[test]
fn each_host_shows_its_own_system_key_icon_or_none() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let got: Vec<(&str, &str)> = i
        .system_key
        .iter()
        .map(|(host, n)| (host.as_str(), n.as_str()))
        .collect();
    let want = [("linux", ""), ("macos", "command"), ("windows", "win-logo")];
    assert_eq!(got, want, "ADR-0065 decision 2");
    let named = i.named();
    assert!(named.contains(&("system_key.windows".into(), "win-logo")));
    assert!(named.contains(&("system_key.macos".into(), "command")));
    let none = named.iter().any(|(at, _)| at == "system_key.linux");
    assert!(!none, "no icon file for a host that shows the word");
    assert!(!i.names().contains(&""), "no empty file name");
}

#[test]
fn a_bad_system_key_icon_is_refused_with_where_it_is_used() {
    for bad in ["Command", "../x", "a b", "x.svg"] {
        let t = text().replacen("macos = \"command\"", &format!("macos = {bad:?}"), 1);
        let e = parse(&t).expect_err(bad);
        assert!(e.contains("system_key.macos"), "{bad}: {e}");
    }
    let t = text().replacen("linux = \"\"", "Linux = \"\"", 1);
    let e = parse(&t).expect_err("a host that is not a plain name");
    assert!(e.contains("system_key.Linux"), "{e}");
}

#[test]
fn an_icon_is_found_by_where_it_is_used() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    assert_eq!(i.at("system_key.macos"), Some("command"));
    assert_eq!(i.at("system_key.linux"), None, "Super shows its word");
    let (id, file) = i.keys.iter().next().expect("a named key's icon");
    assert_eq!(i.at(&format!("keys.{id}")), Some(file.as_str()));
    assert_eq!(i.at("keys.v"), None, "a letter shows itself");
}
