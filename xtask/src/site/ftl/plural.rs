//! The plural forms of the site's languages, by CLDR's rules.

/// The form of a fraction, as Settings takes it, and of what no rule names.
const OTHER: &str = "other";
/// Every form a choice may name but the last, which any choice may have.
const FORMS: [&str; 5] = ["zero", "one", "two", "few", "many"];

/// Whether `word` names a plural form that only a number takes.
pub(super) fn is_form(word: &str) -> bool {
    FORMS.contains(&word)
}

/// The form the whole number `n` takes in `lang`, or a fraction's for `None`; an error for a language without a rule.
pub(super) fn form(lang: &str, n: Option<u128>) -> Result<&'static str, String> {
    let tail = n.unwrap_or_default() % 100;
    let form = match (lang, n) {
        ("en" | "fr" | "ar", None) => OTHER,
        ("en" | "ar", Some(1)) | ("fr", Some(0 | 1)) => "one",
        ("ar", Some(0)) => "zero",
        ("ar", Some(2)) => "two",
        ("ar", _) if (3..=10).contains(&tail) => "few",
        ("ar", _) if tail >= 11 => "many",
        ("en" | "fr" | "ar", _) => OTHER,
        _ => return Err(format!("no plural rule is known for {lang}")),
    };
    Ok(form)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_language_takes_its_own_plural_form() {
        let whole = [
            ("en", 1, "one"),
            ("en", 0, "other"),
            ("en", 2, "other"),
            ("fr", 0, "one"),
            ("fr", 1, "one"),
            ("fr", 2, "other"),
            ("ar", 0, "zero"),
            ("ar", 1, "one"),
            ("ar", 2, "two"),
            ("ar", 3, "few"),
            ("ar", 10, "few"),
            ("ar", 11, "many"),
            ("ar", 99, "many"),
            ("ar", 100, "other"),
            ("ar", 103, "few"),
        ];
        for (lang, n, want) in whole {
            assert_eq!(form(lang, Some(n)), Ok(want), "{lang} {n}");
        }
        for lang in ["en", "fr", "ar"] {
            assert_eq!(form(lang, None), Ok("other"), "{lang}");
        }
        assert!(form("de", Some(1)).is_err());
    }
}
