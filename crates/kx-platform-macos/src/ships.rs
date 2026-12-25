//! The modules macOS offers, from the compiled-in `ships.toml` (P15).

use kx_platform::ships::{Ships, ShipsError};

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("ships.toml");

/// The modules this system offers.
///
/// # Errors
/// `ShipsError` when the table is refused; a test proves it reads.
pub fn ships() -> Result<Ships, ShipsError> {
    Ships::parse(TABLE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_platform::ships::MODULES;

    #[test]
    fn macos_offers_the_core_and_each_module_whose_ports_are_real() {
        let ships = ships().unwrap();
        let offered: Vec<&str> = MODULES
            .iter()
            .filter(|&&id| ships.offers(id))
            .map(|id| id.as_str())
            .collect();
        let want = [
            "layouts",
            "keyboard",
            "scroll",
            "power",
            "news",
            "clipboard",
            "predict",
            "vault",
        ];
        assert!(offered.iter().all(|id| want.contains(id)), "{offered:?}");
        assert_eq!(offered.len(), want.len());
    }
}
