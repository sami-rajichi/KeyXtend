//! Each command's name and command-line flag, one table for every system: the app reads the flags, and an adapter may
//! send the names between copies.

use super::Command;

/// Each command and its name; its flag is `FLAG` then the name, as in `--quit`.
const NAMES: [(Command, &str); 2] = [(Command::Show, "show"), (Command::Quit, "quit")];
/// What starts a command's flag on the command line.
const FLAG: &str = "--";

impl Command {
    /// Every command, in the table's order.
    pub const ALL: [Self; 2] = [Self::Show, Self::Quit];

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

    proptest::proptest! {
        #[test]
        fn any_text_reads_without_panic(text in r"\PC{0,12}") {
            let _ = (Command::parse(&text), Command::from_flag(&text));
        }
    }
}
