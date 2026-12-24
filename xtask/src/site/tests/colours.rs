//! The themes' colours in a style and in the script's data.

use kx_theme::Themes;

use super::{Kit, page};

/// A site with `rule` as its style.
fn style(rule: &str) -> Kit {
    let kit = Kit::new();
    kit.put("site/styles/10-a.css", rule);
    kit
}

#[test]
fn the_builder_writes_each_colour_a_style_reads_once() {
    let rule = "p { color: var(--kx-et66-dark-key_mod); background: var( --kx-native-light-ring_act ) }\n\
                a { color: var(--kx-et66-dark-key_mod, red) }\n/* var(--kx-none) */ b { content: \"--kx-none\" }\n";
    let made = style(rule).make().unwrap();
    let themes = Themes::shipped().unwrap();
    let dark = themes.find("et66").unwrap().dark.key_mod;
    let light = &themes.find("native").unwrap().light;
    assert_eq!(light.ring_act, light.ring, "it falls back");
    let hex = |c: kx_theme::Rgba| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b);
    let want = format!(
        "<style>:root{{--kx-et66-dark-key_mod:{};--kx-native-light-ring_act:{};}}\np {{ color: var(",
        hex(dark),
        hex(light.ring)
    );
    assert!(made.contains(&want), "{want} in {made}");
}

#[test]
fn an_unknown_colour_and_one_the_style_sets_itself_are_refused() {
    let at = "styles/10-a.css, line 1";
    for name in ["native-light-kez", "native-noon-key", "other-light-key", ""] {
        let rule = format!("p {{ color: var(--kx-{name}) }}");
        style(&rule).refused(at, "no colour of a theme is named");
    }
    style("p { --kx-native-light-key: red }").refused(at, "the builder writes");
}

#[test]
fn the_scripts_data_takes_a_colour_by_the_same_name() {
    let made = page("<script type=\"application/json\">[{{ $kx-dolch-light-skirt-key }}]</script>");
    let made = made.make().unwrap();
    let skirt = Themes::shipped()
        .unwrap()
        .find("dolch")
        .unwrap()
        .light
        .skirt;
    let skirt = skirt.unwrap().key;
    let want = format!("[\"#{:02X}{:02X}{:02X}\"]", skirt.r, skirt.g, skirt.b);
    assert!(made.contains(&want), "{want} in {made}");
    let at = "pages/10-one.html, line 5";
    page("<script type=\"application/json\">[{{ $kx-dolch-light-kez }}]</script>")
        .refused(at, "no colour of a theme is named");
    page("<p>{{ $kx-dolch-light-key }}</p>").refused(at, "is a colour");
}

#[test]
fn a_misspelt_colour_is_refused() {
    for name in [
        "--KX-et66-dark-key",
        "--kx_et66-dark-key",
        "--kxet66",
        "--kx",
    ] {
        style(&format!("p {{ color: var({name}) }}"))
            .refused("styles/10-a.css, line 1", "is named --kx-");
    }
    let other = style("p { --k: red; --my-kx: red; color: var(--k) }").make();
    assert!(other.is_ok(), "{other:?}");
}
