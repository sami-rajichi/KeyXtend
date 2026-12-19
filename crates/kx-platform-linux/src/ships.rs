//! The modules Linux offers, from the compiled-in `ships.toml` (P15).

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
    fn linux_offers_the_core_and_what_was_checked_there() {
        let ships = ships().unwrap();
        let offered: Vec<&str> = MODULES
            .iter()
            .filter(|&&id| ships.offers(id))
            .map(|id| id.as_str())
            .collect();
        assert_eq!(
            offered,
            [
                "layouts",
                "keyboard",
                "mouse",
                "scroll",
                "power",
                "predict",
                "clipboard",
                "vault",
                "selection",
                "voice",
                "snip"
            ]
        );
    }
}
