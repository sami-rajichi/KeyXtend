//! The modules Windows offers, from the compiled-in `ships.toml` (P15).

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

    #[test]
    fn windows_offers_every_module() {
        assert_eq!(ships(), Ok(Ships::every()));
    }
}
