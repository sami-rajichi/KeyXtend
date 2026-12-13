//! The system key's icon by host name (ADR-0065, ADR-0078): our drawings of the Windows logo and a penguin, and none on
//! macOS, whose key shows its word.

use super::*;

#[test]
fn each_host_shows_its_own_system_key_icon_or_none() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let got: Vec<(&str, &str)> = i
        .system_key
        .iter()
        .map(|(host, n)| (host.as_str(), n.as_str()))
        .collect();
    let want = [("linux", "penguin"), ("macos", ""), ("windows", "win-logo")];
    assert_eq!(got, want, "ADR-0078");
    let named = i.named();
    assert!(named.contains(&("system_key.windows".into(), "win-logo")));
    assert!(named.contains(&("system_key.linux".into(), "penguin")));
    let none = named.iter().any(|(at, _)| at == "system_key.macos");
    assert!(!none, "no icon file for a host that shows the word");
    assert!(!i.names().contains(&""), "no empty file name");
}

#[test]
fn a_bad_system_key_icon_is_refused_with_where_it_is_used() {
    for bad in ["Command", "../x", "a b", "x.svg"] {
        let t = text().replacen("linux = \"penguin\"", &format!("linux = {bad:?}"), 1);
        let e = parse(&t).expect_err(bad);
        assert!(e.contains("system_key.linux"), "{bad}: {e}");
    }
    let t = text().replacen("macos = \"\"", "MacOS = \"\"", 1);
    let e = parse(&t).expect_err("a host that is not a plain name");
    assert!(e.contains("system_key.MacOS"), "{e}");
}

#[test]
fn an_icon_is_found_by_where_it_is_used() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    assert_eq!(i.at("system_key.linux"), Some("penguin"));
    assert_eq!(i.at("system_key.macos"), None, "cmd shows its word");
    let (id, file) = i.keys.iter().next().expect("a named key's icon");
    assert_eq!(i.at(&format!("keys.{id}")), Some(file.as_str()));
    assert_eq!(i.at("keys.v"), None, "a letter shows itself");
}
