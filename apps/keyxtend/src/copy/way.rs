//! A later copy's command on its way to the running one: handed over once, its answer looked for on each try, and the
//! copy that never gave it, or that stuck after Quit, ended once.

use super::Reach;
use kx_platform::ui::{Command, Handed, Instance, Reply, UiError};
use std::time::Duration;

/// The command, and the tries and pauses since the running copy was handed it or stopped hearing.
pub(super) struct Way<'a> {
    instance: &'a dyn Instance,
    command: Command,
    reach: Reach,
    /// The command as the running copy has it; none before a copy took it in, or once that copy stopped hearing.
    handed: Option<Box<dyn Handed>>,
    /// How many copies were handed it.
    hands: u32,
    tried: u32,
    waited: Duration,
    /// The OS refused an end already.
    refused: bool,
    /// It ended a copy.
    pub(super) ended: bool,
}

impl<'a> Way<'a> {
    /// `command` on its way through `instance`, not handed over yet.
    pub(super) fn new(instance: &'a dyn Instance, command: Command, reach: Reach) -> Self {
        Self {
            instance,
            command,
            reach,
            handed: None,
            hands: 0,
            tried: 0,
            waited: Duration::ZERO,
            refused: false,
            ended: false,
        }
    }

    /// Hands the command over, or looks for the answer to the one handed over before, which may still be carried out;
    /// once that copy stopped hearing, the next one gets it. `Ok(true)` once it was taken, `Ok(false)` while no answer
    /// came.
    ///
    /// # Errors
    /// `NoWindow` when the running copy does not hear, yet or any more, `Refused` when the OS says no.
    pub(super) fn look(&mut self) -> Result<bool, UiError> {
        let mut reply = self.reply();
        if self.handed.is_some() && reply == Reply::Gone {
            self.handed = None;
            self.afresh();
        }
        if self.handed.is_none() && self.hands < self.reach.tries {
            self.handed = Some(self.instance.hand(self.command)?);
            self.hands += 1;
            self.afresh();
            reply = self.reply();
        }
        match reply {
            Reply::Taken => Ok(true),
            Reply::Waiting => Ok(false),
            Reply::Gone => Err(UiError::NoWindow),
        }
    }

    /// True, counting one more try, when it tries again after `last`, the last look's failure, if any.
    pub(super) fn again(&mut self, last: Option<UiError>) -> bool {
        self.tried = self.tried.saturating_add(1);
        let again = self.reach.again(self.tried, self.waited, last);
        if again {
            self.waited = self.waited.saturating_add(self.reach.wait);
        }
        again
    }

    /// Past the whole wait, ends the copy that gave no answer, or one stuck after Quit, then tries as at first. It
    /// looks once more right before, so a copy that answered or stopped hearing by then is not ended; a refused end is
    /// tried once more, a little later.
    ///
    /// # Errors
    /// The `last` look's failure when no copy may be ended, or one was already.
    pub(super) fn end(&mut self, last: Option<UiError>) -> Result<(), UiError> {
        let why = last.unwrap_or(UiError::NoWindow);
        if self.ended || why != UiError::NoWindow {
            return Err(why);
        }
        if self.handed.is_some() && self.reply() != Reply::Waiting {
            return Ok(());
        }
        let wait = self.reach.kill_wait;
        let end = match &self.handed {
            Some(handed) => handed.end(wait),
            None => self.instance.end_stuck(wait),
        };
        if end.is_ok() {
            self.ended = true;
            self.afresh();
        } else if self.handed.is_none() || self.reply() == Reply::Waiting {
            if self.refused {
                return Err(why);
            }
            // Another start may be ending that copy now, so it gets the time an ended copy has to go.
            self.refused = true;
            self.waited = self.reach.ending.saturating_sub(wait);
        }
        Ok(())
    }

    /// What the running copy did with the command so far.
    fn reply(&mut self) -> Reply {
        self.handed.as_mut().map_or(Reply::Gone, |h| h.reply())
    }

    /// Counts the tries and the wait from here.
    fn afresh(&mut self) {
        (self.tried, self.waited) = (0, Duration::ZERO);
    }
}
