//! Each command's name and command-line flag, one table for every system: the app reads the flags, and an adapter may
//! send the names between copies.

use super::Command;

/// Each command and its name; its flag is `FLAG` then the name, as in `--quit`.
const NAMES: [(Command, &str); 3] = [
    (Command::Show, "show"),
    (Command::Quit, "quit"),
    (Command::Settings, "settings"),
];
/// What starts a command's flag on the command line.
const FLAG: &str = "--";
/// The flag only the system's own sign-in entry gives (ADR-0110). It shows the keyboard as `--show` does, unless the
/// person turned the start off; it is no command, so no copy ever sends it to another.
pub const SIGN_IN_FLAG: &str = "--sign-in";

impl Command {
    /// Every command, in the table's order.
    pub const ALL: [Self; 3] = [Self::Show, Self::Quit, Self::Settings];

    /// The command named `name`, such as `show`; anything else is refused.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        NAMES.iter().find(|c| c.1 == name).map(|c| c.0)
    }

    /// The command's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        NAMES.iter().find(|c| c.0 == self).map_or("", |c| c.1)
    }

    /// The command-line flag that asks a copy for the command, such as `--quit`.
    #[must_use]
    pub fn flag(self) -> String {
        format!("{FLAG}{}", self.name())
    }

    /// The command flag `arg` names, such as Quit for `--quit`; anything else is refused.
    #[must_use]
    pub fn from_flag(arg: &str) -> Option<Self> {
        arg.strip_prefix(FLAG).and_then(Self::parse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_command_reads_back_from_its_name() {
        for command in Command::ALL {
            assert_eq!(Command::parse(command.name()), Some(command));
        }
        assert_eq!(Command::parse("show"), Some(Command::Show));
        assert_eq!(Command::parse("quit"), Some(Command::Quit));
        assert_eq!(Command::parse("settings"), Some(Command::Settings));
        for text in ["", "Show", "stop", " quit"] {
            assert_eq!(Command::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn each_command_reads_back_from_its_flag() {
        for command in Command::ALL {
            assert_eq!(Command::from_flag(&command.flag()), Some(command));
        }
        assert_eq!(Command::Quit.flag(), "--quit");
        for text in ["quit", "-quit", "--", "--stop", "---quit"] {
            assert_eq!(Command::from_flag(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_sign_in_flag_is_a_flag_but_no_command() {
        let name = SIGN_IN_FLAG.strip_prefix(FLAG).expect("a flag");
        assert!(!name.is_empty() && !name.contains(char::is_whitespace));
        assert_eq!(Command::from_flag(SIGN_IN_FLAG), None);
        assert_eq!(Command::parse(name), None);
    }

    proptest::proptest! {
        #[test]
        fn any_text_reads_without_panic(text in r"\PC{0,12}") {
            let _ = (Command::parse(&text), Command::from_flag(&text));
        }
    }
}
