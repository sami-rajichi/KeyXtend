//! The made page's own rules, which its browser keeps: nothing loads from elsewhere, and only the page's own style and
//! script count, named by their SHA-256.

use sha2::{Digest, Sha256};

use super::base64;

/// How the policy names `text`, a whole style or script; with none, nothing is allowed.
fn source(text: &str) -> String {
    if text.is_empty() {
        return "'none'".to_owned();
    }
    format!("'sha256-{}'", base64::encode(&Sha256::digest(text)))
}

/// The page's rules for its one `style` and its `scripts`, as they stand between their tags.
pub(super) fn of(style: &str, scripts: &[&str]) -> String {
    let style = source(style);
    let mut named: Vec<String> = scripts
        .iter()
        .filter(|s| !s.is_empty())
        .map(|s| source(s))
        .collect();
    if named.is_empty() {
        named.push(source(""));
    }
    let script = named.join(" ");
    format!(
        "default-src 'none'; script-src {script}; style-src {style}; img-src data:; font-src data:; \
         media-src data:; base-uri 'none'; form-action 'none'"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_name_the_style_and_the_script_by_their_hash() {
        // The SHA-256 of "abc", from FIPS 180-2, in Base64.
        let abc = "'sha256-ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0='";
        let rules = of("abc", &[""]);
        assert!(rules.starts_with("default-src 'none'; "), "{rules}");
        assert!(rules.contains(&format!("style-src {abc};")), "{rules}");
        assert!(rules.contains("script-src 'none';"), "{rules}");
        assert!(!rules.contains("unsafe"), "{rules}");
        let two = of("", &["abc", "", "abc"]);
        assert!(two.contains(&format!("script-src {abc} {abc};")), "{two}");
    }
}
