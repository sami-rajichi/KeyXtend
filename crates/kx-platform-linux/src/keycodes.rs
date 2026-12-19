//! The board's keys as Linux numbers them (P15): each PC scan code's evdev code and X11 keycode, from the compiled-in
//! `keycodes.toml`, so the typing and the layouts map keys through one table, never through code.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux typing and layouts map keys; tests cover the table everywhere."
    )
)]

use kx_module_api::ports::Scan;
use serde::Deserialize;
use std::sync::LazyLock;

/// The table's text.
const TEXT: &str = include_str!("keycodes.toml");

/// The shipped table; a test proves it reads, and one that does not leaves every key without a keycode.
pub(crate) static KEYCODES: LazyLock<Option<Keycodes>> = LazyLock::new(|| Keycodes::parse(TEXT));

/// The scan codes whose evdev code is the scan code itself.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Same {
    first: Scan,
    last: Scan,
}

/// One extended key and its evdev code.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Extended {
    scan: Scan,
    evdev: u16,
}

/// The whole table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Keycodes {
    x11_offset: u16,
    same: Same,
    extended: Vec<Extended>,
}

impl Keycodes {
    /// Reads a table; `None` when it does not parse or its range runs backwards.
    fn parse(text: &str) -> Option<Self> {
        let table: Self = toml::from_str(text).ok()?;
        (table.same.first <= table.same.last).then_some(table)
    }

    /// The kernel's evdev code of `scan`; `None` for a key the table lacks.
    pub(crate) fn evdev(&self, scan: Scan) -> Option<u16> {
        let same = (self.same.first..=self.same.last).contains(&scan);
        let ext = || {
            self.extended
                .iter()
                .find(|e| e.scan == scan)
                .map(|e| e.evdev)
        };
        if same { Some(scan.code()) } else { ext() }
    }

    /// The X11 keycode of `scan`, which xkbcommon uses too; `None` for a key the table lacks or past X11's range.
    pub(crate) fn x11(&self, scan: Scan) -> Option<u8> {
        let code = self.evdev(scan)?.checked_add(self.x11_offset)?;
        u8::try_from(code).ok()
    }

    /// The evdev code of X11 or xkbcommon keycode `code`, as EIS sends keys; `None` below the offset.
    pub(crate) fn evdev_of(&self, code: u8) -> Option<u32> {
        u16::from(code).checked_sub(self.x11_offset).map(u32::from)
    }

    /// The scan code of X11 keycode `code`; `None` for a key the table lacks.
    pub(crate) fn scan(&self, code: u8) -> Option<Scan> {
        let evdev = u16::from(code).checked_sub(self.x11_offset)?;
        let plain = Scan::new(evdev);
        let same = (self.same.first..=self.same.last).contains(&plain);
        let ext = || {
            self.extended
                .iter()
                .find(|e| e.evdev == evdev)
                .map(|e| e.scan)
        };
        if same { Some(plain) } else { ext() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_platform_fake::LayoutFile;
    use std::collections::BTreeSet;

    fn table() -> &'static Keycodes {
        KEYCODES.as_ref().unwrap()
    }

    #[test]
    fn keys_get_the_x11_keycodes_xkeyboard_config_names() {
        let want = [
            (0x01, 9),     // <ESC>
            (0x1E, 38),    // <AC01>
            (0x10, 24),    // <AD01>
            (0x56, 94),    // <LSGT>
            (0x58, 96),    // <FK12>
            (0xE038, 108), // <RALT>
            (0xE035, 106), // <KPDV>
            (0xE05B, 133), // <LWIN>
            (0xE05D, 135), // <COMP>
        ];
        for (scan, code) in want {
            assert_eq!(table().x11(Scan::new(scan)), Some(code), "{scan:#06X}");
        }
    }

    #[test]
    fn a_key_the_table_lacks_has_no_keycode() {
        for scan in [0x00, 0x59, 0xE0FF, 0xE11D] {
            assert_eq!(table().x11(Scan::new(scan)), None, "{scan:#06X}");
        }
        assert_eq!(table().scan(0), None);
        assert_eq!(table().scan(255), None);
    }

    #[test]
    fn every_keycode_reads_back_as_its_scan_and_no_two_keys_share_one() {
        let mut seen = BTreeSet::new();
        for code in (0x01..=0x58).chain(table().extended.iter().map(|e| e.scan.code())) {
            let scan = Scan::new(code);
            let x11 = table().x11(scan).unwrap();
            assert_eq!(table().scan(x11), Some(scan), "{code:#06X}");
            assert!(seen.insert(x11), "{code:#06X} shares {x11}");
        }
    }

    #[test]
    fn every_key_of_the_golden_tables_has_a_keycode() {
        for name in ["en-us", "fr-fr", "ar-tn"] {
            let file = LayoutFile::golden(name).unwrap();
            let lacking: Vec<Scan> = file
                .keys
                .keys()
                .chain(&file.controls)
                .copied()
                .filter(|&s| table().x11(s).is_none())
                .collect();
            assert!(lacking.is_empty(), "{name}: {lacking:?}");
        }
    }

    #[test]
    fn a_keycode_reads_back_as_the_evdev_code_eis_sends() {
        assert_eq!(table().evdev_of(38), Some(30), "<AC01> is KEY_A");
        assert_eq!(table().evdev_of(108), Some(100), "<RALT> is KEY_RIGHTALT");
        assert_eq!(table().evdev_of(8), Some(0));
        assert_eq!(table().evdev_of(7), None, "below the offset");
    }

    #[test]
    fn a_backwards_range_is_refused() {
        let text = "x11_offset = 8\nextended = []\n[same]\nfirst = 0x10\nlast = 0x02";
        assert!(Keycodes::parse(text).is_none());
    }
}
