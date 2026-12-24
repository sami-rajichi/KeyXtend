//! The shell around the pages: its part between `{{ @each }}` and `{{ @end }}` is written once per language, and
//! `{{ @pages }}` there writes every page.

use super::super::holes::{self, Hole};
use super::super::html::{Piece, Token};
use super::super::names::{BODY, HEAD};
use super::{Template, Writer};

/// The shell's own word that `token` is, if any.
fn block(token: &Token) -> Option<Hole> {
    let Piece::Words(words) = &token.piece else {
        return None;
    };
    holes::alone(words).filter(|h| matches!(h, Hole::Each | Hole::End | Hole::Pages))
}

impl Writer<'_> {
    /// Writes the whole page: `shell`, and in it `pages` in each language.
    pub(in crate::site) fn shell(&mut self, shell: &Template, pages: &[Template]) {
        if shell.tokens.is_empty() {
            return;
        }
        self.check_shell(shell);
        let (mut at, mut start, mut done) = (0, None, false);
        while let Some(token) = shell.tokens.get(at) {
            at += 1;
            match (block(token), start) {
                (Some(Hole::Each), None) => start = Some(at),
                (Some(Hole::End), Some(first)) => {
                    self.lang += 1;
                    if self.lang < self.from.texts.len() {
                        at = first;
                    } else {
                        (self.lang, start) = (0, None);
                    }
                }
                (Some(Hole::Pages), Some(_)) => {
                    done = true;
                    for page in pages {
                        page.tokens.iter().for_each(|t| self.token(page, t));
                    }
                }
                _ => self.token(shell, token),
            }
        }
        if start.is_some() || !done {
            let why = "needs {{ @pages }} between {{ @each }} and {{ @end }}";
            self.faults.add(&shell.name, why);
        }
    }

    /// Refuses a shell without its declaration, its one head or its one body, where the builder puts its own parts.
    fn check_shell(&mut self, shell: &Template) {
        if !matches!(shell.tokens.first(), Some(t) if t.piece == Piece::Doctype) {
            self.faults
                .add(&shell.name, "must start with <!DOCTYPE html>");
        }
        for name in [HEAD, BODY] {
            let is = |t: &&Token| matches!(&t.piece, Piece::Open { name: n, .. } if n == name);
            if shell.tokens.iter().filter(is).count() != 1 {
                self.faults.add(&shell.name, format!("needs one <{name}>"));
            }
        }
    }
}
