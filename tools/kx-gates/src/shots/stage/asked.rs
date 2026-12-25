//! A question to the test build that is put again until its answer is yes. A part that goes while its window is read
//! gives an error, so the next look starts from the window anew; what the last one gave is told when time runs out.

use std::cell::RefCell;

/// The question, with why its last answer could not be read.
#[derive(Debug, Default)]
pub struct Asked(RefCell<Option<String>>);

impl Asked {
    /// Takes the answer `got`: done when it is yes, else the question is put again.
    pub fn yes(&self, got: Result<bool, String>) -> Option<()> {
        let (yes, why) = match got {
            Ok(yes) => (yes, None),
            Err(why) => (false, Some(why)),
        };
        self.0.replace(why);
        yes.then_some(())
    }

    /// `what` went wrong, with why the last answer could not be read.
    pub fn missed(&self, what: &str) -> String {
        let why = self.0.take().map(|why| format!(": {why}"));
        [what, &why.unwrap_or_default()].concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GONE: &str = "UI Automation: 0x80040201";

    #[test]
    fn a_part_that_went_while_it_was_read_is_asked_for_again() {
        let asked = Asked::default();
        let mut answers = [Err(GONE.to_string()), Ok(false), Ok(true)].into_iter();
        let looks: Vec<_> = answers.by_ref().map(|got| asked.yes(got)).collect();
        assert_eq!(looks, [None, None, Some(())]);
    }

    #[test]
    fn what_could_not_be_read_last_is_told_and_nothing_older() {
        let asked = Asked::default();
        asked.yes(Err(GONE.into()));
        assert_eq!(asked.missed("no English"), format!("no English: {GONE}"));
        asked.yes(Err(GONE.into()));
        asked.yes(Ok(false));
        assert_eq!(asked.missed("no English"), "no English");
    }
}
