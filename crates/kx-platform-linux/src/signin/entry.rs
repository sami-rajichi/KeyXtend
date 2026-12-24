//! A desktop entry's text: the keys that start it or turn it off, and its command, quoted and read back by the desktop
//! entry specification's rules.

use super::Keys;
use kx_platform::ui::SIGN_IN_FLAG;
use std::iter::Peekable;
use std::str::Chars;

/// An entry's command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Command {
    /// The program, as written.
    pub program: String,
    /// `SIGN_IN_FLAG` is among its arguments, so the start obeys the person's setting.
    pub flagged: bool,
}

/// What an entry says, as far as a start at sign-in goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Entry {
    /// Its command; none without one.
    pub command: Option<Command>,
    /// It is deleted or switched off outright.
    stopped: bool,
    /// The only desktops it starts on, when it names some.
    only: Option<Vec<String>>,
    /// The desktops it does not start on.
    not: Vec<String>,
}

impl Entry {
    /// The entry `text` holds in the group `keys` name.
    pub fn read(text: &str, keys: &Keys) -> Self {
        let mut entry = Self::default();
        let lines = text.lines().map(str::trim);
        let inside = lines
            .skip_while(|l| *l != keys.group)
            .skip(1)
            .take_while(|l| !l.starts_with('['));
        for (key, value) in inside.filter_map(|l| l.split_once('=')) {
            let (key, value) = (key.trim_end(), value.trim_start());
            let list = || {
                let names = value.split(keys.split.as_str());
                let names = names.filter(|n| !n.is_empty());
                names.map(str::to_owned).collect::<Vec<_>>()
            };
            if key == keys.exec {
                entry.command = Command::read(value);
            } else if key == keys.hidden {
                entry.stopped |= value == "true";
            } else if key == keys.enabled {
                entry.stopped |= value == "false";
            } else if key == keys.only {
                entry.only = Some(list());
            } else if key == keys.not {
                entry.not = list();
            }
        }
        entry
    }

    /// True when it does not start on a session naming `desktops`.
    pub fn off(&self, desktops: &[String]) -> bool {
        let here = |names: &Vec<String>| names.iter().any(|n| desktops.contains(n));
        self.stopped || here(&self.not) || self.only.as_ref().is_some_and(|o| !here(o))
    }
}

impl Command {
    /// The command `value`, unescaped as a value, its program unquoted as an argument; `None` for an empty one.
    fn read(value: &str) -> Option<Self> {
        let text = value_text(value);
        let mut rest = text.trim_start().chars().peekable();
        let program = if rest.next_if_eq(&'"').is_some() {
            quoted(&mut rest)
        } else {
            let plain = |c: &char| !c.is_whitespace();
            std::iter::from_fn(|| rest.next_if(plain)).collect()
        };
        let rest: String = rest.collect();
        Some(Self {
            program: program.replace("%%", "%"),
            flagged: rest.split_whitespace().any(|a| a == SIGN_IN_FLAG),
        })
        .filter(|c| !c.program.is_empty())
    }
}

/// A value with its escapes read: `\s`, `\n`, `\t`, `\r` and `\\`; any other stays as written.
fn value_text(value: &str) -> String {
    let (mut out, mut rest) = (String::new(), value.chars());
    while let Some(c) = rest.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match rest.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            other => out.extend(std::iter::once('\\').chain(other)),
        }
    }
    out
}

/// The argument `rest` holds up to its closing quote, each character after a backslash as it stands.
fn quoted(rest: &mut Peekable<Chars<'_>>) -> String {
    let mut out = String::new();
    while let Some(c) = rest.next() {
        match c {
            '"' => break,
            '\\' => out.extend(rest.next()),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::table;
    use super::super::written::command;
    use super::*;

    /// The entry holding `lines` in its own group, between another group's.
    fn entry(lines: &str) -> Entry {
        let text = format!(
            "# ours\n[Desktop Entry]\nType=Application\n{lines}\n[Desktop Action x]\nExec=other\n"
        );
        Entry::read(&text, &table().keys)
    }

    /// The command that starts `program`, with our flag when `flagged`.
    fn starts(program: &str, flagged: bool) -> Command {
        let program = program.to_owned();
        Command { program, flagged }
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn the_command_reads_back_whatever_its_path_holds() {
        for path in [
            "/usr/bin/keyxtend",
            "/home/a b/KeyXtend/keyxtend",
            r#"/odd/"q"/$HOME/`x`/100%/back\slash"#,
            r"C:\Program Files\KeyXtend\keyxtend.exe",
        ] {
            let line = format!("Exec={}", command(path));
            assert!(line.ends_with("\" --sign-in"), "{line}");
            assert_eq!(entry(&line).command, Some(starts(path, true)), "{line}");
        }
    }

    #[test]
    fn a_plain_command_gives_its_first_word() {
        assert_eq!(
            entry("Exec=keyxtend").command,
            Some(starts("keyxtend", false))
        );
        assert_eq!(
            entry("Exec = /opt/k %U").command,
            Some(starts("/opt/k", false))
        );
        assert_eq!(entry("Exec= ").command, None);
        assert_eq!(entry("Name=x").command, None, "another group's is not ours");
    }

    #[test]
    fn our_flag_counts_only_as_an_argument_of_its_own() {
        for (line, flagged) in [
            ("k --sign-in", true),
            ("\"/a b/k\" --sign-in %U", true),
            ("k --show", false),
            ("k --sign-in-not", false),
            ("\"/a --sign-in/k\"", false),
        ] {
            let read = entry(&format!("Exec={line}")).command.expect("a command");
            assert_eq!(read.flagged, flagged, "{line}");
        }
    }

    #[test]
    fn each_way_a_desktop_turns_an_entry_off_is_read() {
        let gnome = names(&["ubuntu", "GNOME"]);
        for off in [
            "Hidden=true",
            "X-GNOME-Autostart-enabled=false",
            "OnlyShowIn=KDE;XFCE;",
            "NotShowIn=GNOME;",
        ] {
            assert!(entry(off).off(&gnome), "{off}");
        }
        for on in [
            "",
            "Hidden=false",
            "X-GNOME-Autostart-enabled=true",
            "OnlyShowIn=GNOME;KDE;",
            "NotShowIn=KDE",
        ] {
            assert!(!entry(on).off(&gnome), "{on}");
        }
    }

    proptest::proptest! {
        #[test]
        fn any_path_reads_back_and_any_text_reads_without_panic(path in "/[^\n\r]{1,40}", text in r"\PC{0,60}") {
            let line = format!("Exec={}", command(&path));
            proptest::prop_assert_eq!(entry(&line).command, Some(starts(&path, true)));
            let _ = entry(&format!("Exec={text}"));
        }
    }
}
