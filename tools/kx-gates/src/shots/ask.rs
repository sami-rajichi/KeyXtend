//! The command line of `kx-gates shots`: what to take, in which languages and looks, and where the uncut ones go.

use std::path::PathBuf;

use super::COMMAND;

/// Takes only the shot, still or scene of this name; it may come more than once, as may the next two.
const ONLY: &str = "--only";
/// Takes only this language.
const LANG: &str = "--lang";
/// Takes only this look.
const LOOK: &str = "--look";
/// Keeps the uncut pictures and the films in this folder.
const KEEP: &str = "--keep";
/// Cuts the pictures anew from the uncut ones in that folder, and takes nothing.
pub const AGAIN: &str = "--again";
/// Says what a run would take and how long, and takes nothing.
pub const PLAN: &str = "--plan";
/// Lists the windows one can see now by class and program, and takes nothing.
pub const WINDOWS: &str = "--windows";

/// What the command line asks for; an empty list takes all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ask {
    /// Shots, stills or scenes by name.
    pub only: Vec<String>,
    /// Languages.
    pub langs: Vec<String>,
    /// Looks.
    pub looks: Vec<String>,
    /// The folder for the uncut ones.
    pub keep: Option<PathBuf>,
    /// Only say what a run would do.
    pub plan: bool,
    /// Only list the windows that show now.
    pub windows: bool,
    /// Only cut the kept pictures anew.
    pub again: bool,
}

/// The words of the command line, for the help.
pub fn line() -> String {
    format!(
        "{COMMAND} [{ONLY} <name>]… [{LANG} <code>]… [{LOOK} <look>]… [{KEEP} <folder> [{AGAIN}]] [{PLAN} | {WINDOWS}]"
    )
}

/// Reads the words after the command.
pub fn parse(rest: &[String]) -> Result<Ask, String> {
    let mut ask = Ask::default();
    let mut words = rest.iter();
    while let Some(flag) = words.next() {
        if let Some(only) = match flag.as_str() {
            PLAN => Some(&mut ask.plan),
            WINDOWS => Some(&mut ask.windows),
            AGAIN => Some(&mut ask.again),
            _ => None,
        } {
            *only = true;
            continue;
        }
        let known = [ONLY, LANG, LOOK, KEEP].contains(&flag.as_str());
        let value = words.next().filter(|_| known);
        let value = value.ok_or_else(|| format!("{flag:?} is no part of: kx-gates {}", line()))?;
        match flag.as_str() {
            ONLY => ask.only.push(value.clone()),
            LANG => ask.langs.push(value.clone()),
            LOOK => ask.looks.push(value.clone()),
            _ => ask.keep = Some(PathBuf::from(value)),
        }
    }
    if ask.again && ask.keep.is_none() {
        return Err(format!(
            "{AGAIN} needs the folder of the uncut pictures: {}",
            line()
        ));
    }
    Ok(ask)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Ask, String> {
        parse(
            &line
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn nothing_more_takes_everything() {
        assert_eq!(read(""), Ok(Ask::default()));
    }

    #[test]
    fn each_word_narrows_it_and_may_come_again() {
        let got = read("--only a --lang en --only b --look day --keep out --plan").expect("reads");
        assert_eq!(
            (got.only, got.langs),
            (vec!["a".into(), "b".into()], vec!["en".into()])
        );
        assert_eq!(
            (got.looks, got.keep),
            (vec!["day".into()], Some(PathBuf::from("out")))
        );
        assert!(got.plan && !got.windows);
        assert!(read("--windows").expect("reads").windows);
        assert!(read("--keep out --again").expect("reads").again);
    }

    #[test]
    fn a_word_it_does_not_know_or_without_its_value_gives_the_help_line() {
        for bad in ["day", "--all x", "--only", "--lang en --keep", "--again"] {
            let why = read(bad).expect_err(bad);
            assert!(why.contains("[--only <name>]"), "{bad}: {why}");
        }
    }
}
