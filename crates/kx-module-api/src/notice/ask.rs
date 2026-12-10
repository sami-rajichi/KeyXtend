//! A notice's question: its two buttons or the asker's list its answers come from, and the user's answer.

use super::Notice;
use crate::Event;
use crate::page::ChoiceSource;

/// The translation keys of an asking notice's two buttons, or the asker's list its answers come from.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NoticeAsk {
    /// The main button's text, which answers Yes.
    pub yes: &'static str,
    /// The other button's text, which answers No, as closing the notice does.
    pub no: &'static str,
    /// The source of the asker's own list whose values stand in for Yes; a pick answers Yes with its value. `None` asks
    /// Yes or No.
    pub picks: Option<ChoiceSource>,
}

impl NoticeAsk {
    /// The plain Yes and No buttons.
    pub const YES_NO: Self = Self {
        yes: "button.yes",
        no: "button.no",
        picks: None,
    };

    /// A memory check's Check and Later.
    pub const CHECK_LATER: Self = Self {
        yes: "button.check",
        no: "button.later",
        picks: None,
    };

    /// An offer's Yes and Later.
    pub const YES_LATER: Self = Self {
        yes: Self::YES_NO.yes,
        no: Self::CHECK_LATER.no,
        picks: None,
    };

    /// The user's languages from the asker's own, then Later.
    pub const LANGS_LATER: Self = Self {
        picks: Some(ChoiceSource::Langs),
        ..Self::YES_LATER
    };
}

/// The user answered an asking notice; its raiser knows it by the whole notice, args included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeAnswered {
    /// The notice answered.
    pub notice: Notice,
    /// The user chose Yes, or a pick.
    pub yes: bool,
    /// The value picked from the asker's own list; `None` for Yes or No.
    pub pick: Option<String>,
}

impl NoticeAnswered {
    /// `notice` answered Yes or No.
    #[must_use]
    pub const fn said(notice: Notice, yes: bool) -> Self {
        Self {
            notice,
            yes,
            pick: None,
        }
    }

    /// `notice` answered by picking `value` from the asker's list.
    #[must_use]
    pub fn picked(notice: Notice, value: &str) -> Self {
        Self {
            notice,
            yes: true,
            pick: Some(value.to_owned()),
        }
    }
}

impl Event for NoticeAnswered {
    const NAME: &'static str = "notice-answered";
}
