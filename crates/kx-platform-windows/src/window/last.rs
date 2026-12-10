//! The last front window that is not ours (ADR-0064): which windows the focus may go back to, which stand for their
//! app in the open-apps list, and which one gets the focus back. Pure, so they are tested everywhere.

use super::{WS_EX_APPWINDOW, WS_EX_TOOLWINDOW};

/// What the adapter reads of a top-level window; a gone window reads as all false.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Each flag is one fact the system reports on its own: ours, desktop, shown, cloaked, titled, minimised, owned."
)]
pub(crate) struct Traits {
    /// A window of this process.
    pub(crate) ours: bool,
    /// The shell's desktop window (Program Manager), which holds the desktop icons; never an app.
    pub(crate) desktop: bool,
    /// Shown, as the system says.
    pub(crate) visible: bool,
    /// Hidden by the compositor though shown, as a closed Start menu or an app on another desktop.
    pub(crate) cloaked: bool,
    /// Has a title.
    pub(crate) titled: bool,
    /// Minimised.
    pub(crate) iconic: bool,
    /// Owned by another window, as a dialog.
    pub(crate) owned: bool,
    /// Its extended style.
    pub(crate) ex: u32,
}

impl Traits {
    /// Another app's window the user sees: not the desktop, shown, not cloaked, titled and no tool window (the taskbar
    /// is one).
    const fn seen(self) -> bool {
        let tool = self.ex & WS_EX_TOOLWINDOW != 0;
        let app = !self.ours && !self.desktop;
        app && self.visible && !self.cloaked && self.titled && !tool
    }

    /// A window the focus may go back to: seen and not minimised; a dialog counts, as the user may type in it.
    pub(crate) const fn typable(self) -> bool {
        self.seen() && !self.iconic
    }

    /// A window that stands for its app, as on the taskbar: seen, and not owned unless it asks for its own button.
    pub(crate) const fn listed(self) -> bool {
        let button = self.ex & WS_EX_APPWINDOW != 0;
        self.seen() && (!self.owned || button)
    }
}

/// The window the focus goes back to: `front` while the user can type in it, else `noted`, else the first such window
/// of `next`, front first, which is read only then. A gone window cannot be typed in, so it is never the answer.
pub(crate) fn pick<W: Copy>(
    front: Option<W>,
    noted: Option<W>,
    typable: impl Fn(W) -> bool,
    next: impl FnOnce() -> Vec<W>,
) -> Option<W> {
    let known = [front, noted].into_iter().flatten().find(|&w| typable(w));
    known.or_else(|| next().into_iter().find(|&w| typable(w)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::cell::Cell;

    /// Another app's main window, shown, titled and in reach.
    const APP: Traits = Traits {
        ours: false,
        desktop: false,
        visible: true,
        cloaked: false,
        titled: true,
        iconic: false,
        owned: false,
        ex: 0,
    };

    #[test]
    fn the_focus_goes_back_only_to_another_apps_shown_titled_window() {
        assert!(APP.typable());
        let not = [
            Traits { ours: true, ..APP },
            Traits {
                desktop: true,
                ..APP
            },
            Traits {
                visible: false,
                ..APP
            },
            Traits {
                cloaked: true,
                ..APP
            },
            Traits {
                titled: false,
                ..APP
            },
            Traits {
                iconic: true,
                ..APP
            },
            Traits {
                ex: WS_EX_TOOLWINDOW,
                ..APP
            },
        ];
        for t in not {
            assert!(!t.typable(), "{t:?}");
        }
        assert!(
            Traits { owned: true, ..APP }.typable(),
            "a dialog the user types in"
        );
    }

    #[test]
    fn an_app_is_listed_by_its_main_window_even_minimised() {
        assert!(APP.listed());
        assert!(
            Traits {
                iconic: true,
                ..APP
            }
            .listed(),
            "minimised"
        );
        assert!(!Traits { owned: true, ..APP }.listed(), "a dialog");
        let button = Traits {
            owned: true,
            ex: WS_EX_APPWINDOW,
            ..APP
        };
        assert!(button.listed(), "an owned window with its own button");
        for t in [
            Traits { ours: true, ..APP },
            Traits {
                desktop: true,
                ..APP
            },
            Traits {
                cloaked: true,
                ..APP
            },
            Traits {
                titled: false,
                ..APP
            },
            Traits {
                ex: WS_EX_TOOLWINDOW | WS_EX_APPWINDOW,
                ..APP
            },
        ] {
            assert!(!t.listed(), "{t:?}");
        }
    }

    #[test]
    fn a_gone_window_reads_as_nothing_the_focus_or_the_list_takes() {
        let gone = Traits::default();
        assert!(!gone.typable() && !gone.listed());
    }

    /// Windows 1 to 9, of which `typable` are another app's windows in reach.
    fn reach(typable: &[u8]) -> impl Fn(u8) -> bool + '_ {
        |w| typable.contains(&w)
    }

    #[test]
    fn the_window_in_front_wins_when_the_user_can_type_in_it() {
        let asked = Cell::new(false);
        let next = || {
            asked.set(true);
            vec![3]
        };
        assert_eq!(pick(Some(1), Some(2), reach(&[1, 2, 3]), next), Some(1));
        assert!(!asked.get(), "the window list is not read");
    }

    #[test]
    fn with_ours_or_the_taskbar_in_front_the_noted_window_gets_the_focus() {
        let (ours, taskbar, noted) = (1, 4, 2);
        for front in [Some(ours), Some(taskbar), None] {
            assert_eq!(
                pick(front, Some(noted), reach(&[2, 3]), || vec![3]),
                Some(noted)
            );
        }
    }

    #[test]
    fn a_gone_noted_window_gives_way_to_the_next_live_one_front_first() {
        let (ours, gone) = (1, 2);
        let next = || vec![ours, gone, 5, 3];
        assert_eq!(pick(Some(ours), Some(gone), reach(&[3, 5]), next), Some(5));
        assert_eq!(pick(None, None, reach(&[3]), || vec![1, 3]), Some(3));
    }

    #[test]
    fn with_only_ours_and_the_desktop_left_nothing_gets_the_focus() {
        let (settings, keyboard, desktop, gone) = (1, 2, 3, 4);
        let traits = |w| match w {
            1 | 2 => Traits { ours: true, ..APP },
            3 => Traits {
                desktop: true,
                ..APP
            },
            _ => Traits::default(),
        };
        let next = || vec![settings, keyboard, desktop, gone];
        let found = pick(Some(settings), Some(gone), |w| traits(w).typable(), next);
        assert_eq!(found, None, "the system picks; ours never get it");
    }

    #[test]
    fn with_no_window_in_reach_nothing_gets_the_focus() {
        assert_eq!(pick(Some(1), Some(2), reach(&[]), || vec![1, 2, 3]), None);
        assert_eq!(pick::<u8>(None, None, reach(&[1]), Vec::new), None);
    }

    proptest! {
        #[test]
        fn the_focus_never_goes_to_a_window_out_of_reach(
            front in proptest::option::of(0u8..10),
            noted in proptest::option::of(0u8..10),
            next in proptest::collection::vec(0u8..10, 0..12),
            typable in proptest::collection::vec(0u8..10, 0..6),
        ) {
            let all: Vec<u8> = front.into_iter().chain(noted).chain(next.iter().copied()).collect();
            let found = pick(front, noted, reach(&typable), || next.clone());
            prop_assert_eq!(found.is_some(), all.iter().any(|w| typable.contains(w)));
            prop_assert!(found.is_none_or(|w| typable.contains(&w)));
        }
    }
}
