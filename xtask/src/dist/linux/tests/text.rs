//! The script's text and its sentences.

use super::*;
use crate::dist::fill::{Values, template};

/// The script for two small files.
fn text() -> String {
    let dir = TempDir::new("command-text");
    let brought = brought(dir.path(), b"package", b"archive");
    with(|p| script::text(p, Some(&brought))).unwrap()
}

/// The words of `text` that start with `t_`, each a sentence's name.
fn named(text: &str) -> BTreeSet<&str> {
    let word = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
    let words = text.split(word);
    words.filter(|w| w.starts_with(words::SENTENCE)).collect()
}

#[test]
fn the_script_takes_every_value_from_its_table() {
    let text = text();
    let sum = crate::dist::sha256(b"package");
    let lines: BTreeSet<&str> = text.lines().collect();
    for line in [
        "VERSION='0.9.11~test'",
        "ADDRESS='https://github.com/sami-rajichi/KeyXtend/releases/download/v0.9.11-test/'",
        "WEBSITE='https://sami-rajichi.github.io/KeyXtend/'",
        "PACKAGE='k.deb'",
        &format!("PACKAGE_SUM='{sum}'"),
        "PACKAGE_SIZE='7'",
        "PACKAGE_ROOM='2049'",
        "FOLDER='k.tar.xz'",
        "CPU='x86_64'",
        "GLIBC='2.35'",
        "LIBC='libc6:amd64'",
        "WAIT='120'",
        "STALL='30'",
        "TRIES='5'",
        "PAUSE='5'",
        "HOLD='5'",
        "APP='keyxtend'",
        "DATA='KeyXtend'",
        "ROOT='.local/opt/keyxtend'",
        "COMMANDS='.local/bin'",
        "SHARE='share'",
        "ICONS='icons/hicolor'",
        "ENTRY='autostart/keyxtend.desktop'",
        "RULE='/etc/udev/rules.d/70-keyxtend-input.rules'",
    ] {
        assert!(lines.contains(line), "{line} is not in {text}");
    }
    assert!(text.contains("data=$(whole \"${XDG_DATA_HOME:-}\" \"$HOME/.local/share\")"));
    assert!(text.contains("config=$(whole \"${XDG_CONFIG_HOME:-}\" \"$HOME/.config\")"));
}

/// The shell's own `$@` is the only mark left, and the same input gives the same text.
#[test]
fn no_mark_is_left_and_the_text_never_changes_by_itself() {
    let text = text();
    for (n, _) in text.match_indices('@') {
        assert_eq!(
            text.get(n - 1..n),
            Some("$"),
            "{:?}",
            text.get(n - 30..n + 9)
        );
    }
    assert_eq!(text, self::text());
    assert!(!text.contains('\r') && text.ends_with("\nmain \"$#\" \"${1:-}\"\n# end\n"));
}

/// A word from the network never becomes a command, and no address but wget's closed door is plain HTTP.
#[test]
fn nothing_from_the_network_becomes_a_command() {
    let text = text();
    // The kept copy starts itself once more from its own text.
    let own = r#"text=$(cat "$0") && exec sh -c "$text" "$APP" --remove ;;"#;
    let text = text.replace(own, "");
    let code = text.lines().filter(|l| !l.trim_start().starts_with('#'));
    for line in code {
        assert!(!line.trim_start().starts_with(". "), "{line}");
        for word in ["eval", "| sh", "| bash", "source ", "sh -c \"$"] {
            assert!(!line.contains(word), "{word} in {line}");
        }
        let plain = line.replace("http_proxy=http://127.0.0.1:9", "");
        assert!(!plain.contains("http:"), "{line}");
    }
    assert!(text.contains("curl --proto '=https' --fail"));
}

/// The copy in the folder cannot hold the SHA-256 of the archive it lies in, so it brings nothing.
#[test]
fn the_kept_copy_differs_only_in_the_files() {
    let kept = with(|p| script::text(p, None)).unwrap();
    let text = text();
    let differs: Vec<(&str, &str)> = kept
        .lines()
        .zip(text.lines())
        .filter(|(a, b)| a != b)
        .collect();
    let kept: Vec<&str> = differs.iter().map(|(a, _)| *a).collect();
    assert_eq!(
        kept,
        [
            "PACKAGE=''",
            "PACKAGE_SUM=''",
            "PACKAGE_SIZE='0'",
            "PACKAGE_ROOM='0'",
            "FOLDER=''",
            "FOLDER_SUM=''",
            "FOLDER_SIZE='0'",
            "FOLDER_ROOM='0'"
        ]
    );
}

/// A sentence nobody says is a leftover, and one that is missing would end the script at its place.
#[test]
fn the_script_says_every_sentence_in_every_language() {
    let install = shipped().linux.install;
    let texts: toml::Table = toml::from_str(&template(&root(), &install.texts).unwrap()).unwrap();
    let script = text();
    let said = script.lines().filter(|l| l.contains("$t_"));
    let said: BTreeSet<&str> = said.flat_map(named).collect();
    for lang in shipped().languages {
        let own = texts[&lang].as_table().unwrap();
        let own = own.keys().filter(|k| *k != "line");
        let own: BTreeSet<String> = own.map(|k| format!("t_{k}")).collect();
        assert!(
            said.iter().copied().eq(own.iter().map(String::as_str)),
            "{lang}: {said:?} {own:?}"
        );
    }
}

/// An Arabic line starts at the right by its first letter, and would show `--folder` as `folder--`: a word to type
/// stands on a line of its own.
#[test]
fn an_arabic_sentence_reads_right_on_a_terminal() {
    let install = shipped().linux.install;
    let texts: toml::Table = toml::from_str(&template(&root(), &install.texts).unwrap()).unwrap();
    for (name, sentence) in texts["ar"].as_table().unwrap() {
        let sentence = sentence.as_str().unwrap();
        let first = sentence.chars().next().unwrap();
        assert!(
            ('\u{600}'..='\u{6ff}').contains(&first),
            "{name} starts at the left"
        );
        assert!(!sentence.contains("--"), "{name} holds a word to type");
    }
}

#[test]
fn a_sentence_the_shell_would_read_is_refused() {
    let languages = ["en".to_owned(), "fr".to_owned()];
    let of = |en: &str, fr: &str| {
        let text = format!("[en]\nhi = '''{en}'''\n[fr]\n{fr} = 'Salut'\n");
        words::functions(&text, &languages, &Values::new())
    };
    let good = of("It's in.", "hi").unwrap();
    assert_eq!(
        good,
        "in_en() {\n    t_hi=\"It's in.\"\n}\nin_fr() {\n    t_hi=\"Salut\"\n}\n"
    );
    for bad in ["a \"b", "$HOME", "`id`", "a \\ b", "a\nb", "@who@", " "] {
        assert!(of(bad, "hi").is_err(), "{bad:?}");
    }
    assert!(of("Hi", "ho").is_err(), "another sentence");
    let one = words::functions("[en]\nhi = 'Hi'", &languages, &Values::new());
    assert!(one.is_err(), "a language without texts");
}

/// The website's line stands in single quotes, where a sentence with an apostrophe would end them.
#[test]
fn the_websites_line_keeps_its_quotes() {
    let address = "https://example.org/install.sh";
    let lines = with(|p| commands(p.root, p.config, &p.stage.app, "https://example.org/")).unwrap();
    assert!(lines.keys().eq(["ar", "en", "fr"]), "{lines:?}");
    for line in lines.values() {
        let inside = line.strip_prefix("sh -c '").unwrap();
        let (inside, after) = inside.split_once('\'').unwrap();
        assert_eq!(after, " keyxtend");
        assert_eq!(inside.matches(address).count(), 2);
        assert!(!inside.contains(['{', '}', '\\', '!']), "{inside}");
    }
    assert!(words::failed("[fr]\nline = \"L'adresse\"", "fr").is_err());
    assert!(words::failed("[fr]\nline = 'Rien'", "fr").is_ok());
    assert!(words::failed("[fr]\nhi = 'Rien'", "fr").is_err());
}

#[test]
fn a_value_or_an_address_that_cannot_stand_there_is_refused() {
    let (stage, facts) = (stage_config(), sample());
    let text = |config: &DistConfig, facts: &Facts| {
        let parts = Parts {
            root: &root(),
            stage: &stage,
            config,
            facts,
        };
        script::text(&parts, None)
    };
    assert!(text(&shipped(), &facts).is_ok());
    let mut plain = facts.clone();
    plain.repository = "http://example.org/k".into();
    assert!(text(&shipped(), &plain).is_err());
    let mut quoted = facts;
    quoted.product = "Key'Xtend".into();
    assert!(text(&shipped(), &quoted).is_err());
}
