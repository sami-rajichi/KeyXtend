//! A new scale and who follows it (P14). Qt reads `Xft.dpi` only as it starts; after that it follows the DPI a settings
//! manager (XSETTINGS) lists, as GNOME's does. KDE's lists none, so its new scale waits for the next start.

use kx_module_api::ports::BASE_DPI;

/// The desktop's DPI over one run: what Qt took as it started, and what it is now.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scale {
    began: Option<u32>,
    now: Option<u32>,
}

impl Scale {
    /// A run that began at `dpi`.
    pub(crate) const fn new(dpi: Option<u32>) -> Self {
        Self {
            began: dpi,
            now: dpi,
        }
    }

    /// Takes the DPI `now`; true when it is a new one.
    pub(crate) fn moved(&mut self, now: Option<u32>) -> bool {
        std::mem::replace(&mut self.now, now) != now
    }

    /// True while the DPI now is another than Qt took; a desktop that names none has X's own.
    pub(crate) fn waits(self) -> bool {
        self.now.unwrap_or(BASE_DPI) != self.began.unwrap_or(BASE_DPI)
    }
}

/// True when a settings manager's list `settings` names `name`.
pub(crate) fn lists(settings: &[u8], name: &str) -> bool {
    let name = name.as_bytes();
    !name.is_empty() && settings.windows(name.len()).any(|w| w == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_waits_only_while_it_is_another_than_the_run_began_with() {
        let mut scale = Scale::new(Some(120));
        assert!(!scale.waits());
        assert!(!scale.moved(Some(120)), "the same resources written again");
        assert!(scale.moved(Some(144)) && scale.waits());
        assert!(scale.moved(Some(168)) && scale.waits());
        assert!(scale.moved(Some(120)) && !scale.waits(), "back again");
    }

    #[test]
    fn a_desktop_that_names_no_dpi_has_the_base_one() {
        let mut scale = Scale::new(None);
        assert!(scale.moved(Some(BASE_DPI)) && !scale.waits());
        assert!(scale.moved(Some(BASE_DPI * 2)) && scale.waits());
        assert!(scale.moved(None) && !scale.waits());
    }

    #[test]
    fn a_name_is_found_anywhere_in_the_list_and_only_whole() {
        assert!(lists(b"\0\x01Xft/DPI\0\0\x02", "Xft/DPI"));
        assert!(!lists(b"\0\x01Xft/DP", "Xft/DPI"));
        assert!(!lists(b"", "Xft/DPI"));
        assert!(!lists(b"Xft/DPI", ""));
    }
}
