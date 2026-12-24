//! The themes' colours by the names the site gives them: `kx-<theme>-<light or dark>-<token>`, as `kx-et66-dark-key_mod`,
//! from kx-theme's own loader. A sculpted key's skirt is a token too, as `skirt-key_mod`.

use std::sync::LazyLock;

use kx_theme::{Mode, Rgba, ThemeError, Themes};

use super::facts::COLOUR;

/// What parts a name, and what starts a skirt's token.
const JOIN: char = '-';
const SKIRT: &str = "skirt-";

/// The shipped themes, read once.
static THEMES: LazyLock<Result<Themes, ThemeError>> = LazyLock::new(Themes::shipped);

/// The colour called `name`, as CSS writes it: `#RRGGBB`, with its opacity after it when it has one.
pub(super) fn find(name: &str) -> Result<String, String> {
    let themes = THEMES.as_ref().map_err(ToString::to_string)?;
    let found = || {
        let rest = name.strip_prefix(COLOUR)?;
        let (theme, rest) = rest.split_once(JOIN)?;
        let (mode, token) = rest.split_once(JOIN)?;
        let mode = Mode::ALL.into_iter().find(|m| m.key() == mode)?;
        let palette = themes.find(theme)?.palette(mode);
        match token.strip_prefix(SKIRT) {
            Some(cap) => palette.skirt.as_ref()?.get(cap),
            None => palette.get(token),
        }
    };
    let colour = found().ok_or_else(|| format!("no colour of a theme is named {name}"))?;
    Ok(css(colour))
}

/// `colour` as CSS writes it.
fn css(Rgba { r, g, b, a }: Rgba) -> String {
    let solid = format!("#{r:02X}{g:02X}{b:02X}");
    if a == u8::MAX {
        return solid;
    }
    format!("{solid}{a:02X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_reads_with_its_fallback_and_a_skirt_as_the_loader_gives_them() {
        let themes = Themes::shipped().unwrap();
        for theme in &themes.list {
            for mode in Mode::ALL {
                let start = format!("{COLOUR}{}-{}", theme.look.id, mode.key());
                for (token, colour) in theme.palette(mode).named() {
                    let got = find(&format!("{start}-{token}")).unwrap();
                    assert_eq!(Rgba::parse(&got), Ok(colour), "{start}-{token}");
                }
            }
        }
        let skirt = themes.find("dolch").unwrap().light.skirt.unwrap();
        let got = find("kx-dolch-light-skirt-key_mod").unwrap();
        assert_eq!(Rgba::parse(&got), Ok(skirt.key_mod));
    }

    #[test]
    fn an_unknown_colour_is_refused() {
        for name in [
            "kx-",
            "kx-native",
            "kx-native-light",
            "kx-native-noon-key",
            "kx-native-light-kez",
            "kx-other-light-key",
            "kx-native-light-skirt-key",
            "native-light-key",
        ] {
            assert!(find(name).is_err(), "{name}");
        }
    }
}
