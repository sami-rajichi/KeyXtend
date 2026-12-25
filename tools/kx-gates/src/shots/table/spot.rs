//! What the scenes name: the parts of the test build, what lies on the desk and what the pointer brings along.

use serde::Deserialize;

use super::{At, By, Free};
use crate::shots::shown::Host;

mod part;

pub use part::{Grown, Half, Nth, Share};

/// Something on the screen that a step goes to, a box holds or a mark names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Spot {
    /// A key of the test build by its id on the board, or a button of its keyboard by its UI Automation id.
    Id(String),
    /// The box around several of them.
    All(Vec<String>),
    /// The first of several that shows.
    Either(Vec<String>),
    /// A part of one of them.
    Share(Share),
    /// Something with so much room around it.
    Grown(Grown),
    /// The place beside something that no thing itself takes.
    By(By),
    /// The room that a row's words leave free.
    Free(Free),
    /// Another part of the test build by its UI Automation id, such as a row of Settings.
    Part(String),
    /// The box around several such parts.
    Parts(Vec<String>),
    /// A button in such a part.
    Button(Nth),
    /// The box around every button in such a part.
    Buttons(String),
    /// The room between its first button and its last, where a number stands.
    Between(String),
    /// The small key at the end of such a row that opens or does something: a click anywhere on the row is one on it.
    Act(String),
    /// A choice of the page of Settings that shows, a card or a word, from 0: line by line, each from the left.
    Choice(usize),
    /// What one ticks on the page that shows, a tile or a small key, from 0: line by line, each from the left.
    Tile(usize),
    /// The box around the first so many of them.
    Tiles(usize),
    /// The button beside the pager of the page of Settings that shows, which has no id of its own.
    Foot(Side),
    /// The box around the answers of the banner over the keyboard, without the one that turns it down or closes it.
    Answers,
    /// The one that does.
    Later,
    /// A row of the menu of the tray's icon, from 0.
    Item(usize),
    /// What only the measured view that shows knows the place of, by the name it has there.
    Drawn(String),
    /// The left or the right half of something.
    Half(Half),
    /// The test build's window titled by this text's key.
    Window(String),
    /// The keyboard's window.
    Keyboard,
    /// The mode badge at the pointer.
    Badge,
    /// The ring's box around the press.
    Ring,
    /// The burst as large as it is at the moment.
    Burst,
    /// The pointer's tip.
    Pointer,
    /// Where the pointer waits.
    Park,
    /// A thing on the desk; a mark holds its name too.
    Thing(String),
    /// The shade around a chosen thing.
    Shade(String),
    /// Where the thing that is carried lay before.
    Old,
    /// The line of text.
    Line,
    /// The line from its second word to its last letter.
    Span,
    /// What is marked in the line.
    Chosen,
    /// A thin box at the start of what is marked.
    First,
    /// A thin box at its end.
    Last,
    /// The caret after a box's text.
    Caret,
    /// The heading's line of a page of text, as wide as its text.
    Heading,
    /// The open menu.
    Menu,
    /// A row of it, from 0.
    Row(usize),
}

/// Where something lies beside another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    /// At its left.
    Left,
    /// At its right.
    Right,
}

impl Spot {
    /// It without the room around it, the whole of a half, or the thing it lies beside.
    pub fn bare(&self) -> &Self {
        match self {
            Self::Grown(grown) => grown.of.bare(),
            Self::Half(half) => half.of.bare(),
            Self::By(by) => by.of.bare(),
            _ => self,
        }
    }

    /// The thing that it lies beside; none for a thing itself.
    pub fn beside(&self) -> Option<&Self> {
        match self {
            Self::By(by) => Some(&by.of),
            _ => None,
        }
    }

    /// The test build draws it and UI Automation or its windows say where.
    pub fn of_app(&self) -> bool {
        self.of_panel() || self.of_keys() || matches!(self.bare(), Self::Keyboard | Self::Badge)
    }

    /// It is a key or a button of the keyboard, some of them, or a part of one.
    pub fn of_keys(&self) -> bool {
        !self.ids().is_empty()
    }

    /// The ids of the keys and buttons of the keyboard that it names.
    pub fn ids(&self) -> &[String] {
        match self {
            Self::Id(id) => std::slice::from_ref(id),
            Self::Share(share) => std::slice::from_ref(&share.of),
            Self::All(ids) | Self::Either(ids) => ids,
            Self::Grown(grown) => grown.of.ids(),
            Self::Half(half) => half.of.ids(),
            Self::By(by) => by.of.ids(),
            _ => &[],
        }
    }

    /// It belongs to another window of the test build than its keyboard.
    pub fn of_panel(&self) -> bool {
        let of = self.bare();
        let nth = matches!(
            of,
            Self::Window(_)
                | Self::Choice(_)
                | Self::Tile(_)
                | Self::Tiles(_)
                | Self::Foot(_)
                | Self::Answers
                | Self::Later
                | Self::Item(_)
                | Self::Drawn(_)
        );
        nth || !of.parts().is_empty()
    }

    /// The UI Automation ids of the parts it is or lies in.
    pub fn parts(&self) -> &[String] {
        match self {
            Self::Part(id) | Self::Buttons(id) | Self::Between(id) | Self::Act(id) => {
                std::slice::from_ref(id)
            }
            Self::Button(nth) => std::slice::from_ref(&nth.of),
            Self::Free(free) => std::slice::from_ref(&free.of),
            Self::Parts(ids) => ids,
            Self::Grown(grown) => grown.of.parts(),
            Self::Half(half) => half.of.parts(),
            Self::By(by) => by.of.parts(),
            _ => &[],
        }
    }

    /// Some of the line of text.
    pub fn text(&self) -> bool {
        matches!(
            self.bare(),
            Self::Line | Self::Span | Self::Chosen | Self::First | Self::Last | Self::Caret
        )
    }

    /// The window of the bubble that stands for a minimised keyboard.
    pub fn bubble(&self) -> bool {
        matches!(self, Self::Window(title) if Host::Bubble.title() == Some(title))
    }

    /// A word stands in it in every scene.
    pub fn worded(&self) -> bool {
        let worded = matches!(
            self.bare(),
            Self::Keyboard | Self::Menu | Self::Row(_) | Self::Heading
        );
        worded || (self.of_panel() && !self.bubble()) || self.text()
    }

    /// It lies on the desk, which Arabic mirrors; the pointer counts, as what is beside it on the desk does.
    pub fn on_desk(&self) -> bool {
        !self.of_app()
    }

    /// `point` of it as Arabic counts it: a text runs from its right.
    pub fn turned(&self, point: At) -> At {
        if self.text() {
            [1.0 - point[0], point[1]]
        } else {
            point
        }
    }
}

#[cfg(test)]
mod tests;
