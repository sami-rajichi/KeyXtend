//! The compiled-in table of the look (`news.toml`): the one address it reads, the one page its button opens, and the
//! most bytes it takes. No setting holds any of them.

use kx_module_api::ports::{HttpsUrl, Link, NewsAsk};
use serde::Deserialize;

/// Why the table was refused; a test proves the shipped one is taken.
const UNREAD: &str = "the news table does not parse";
const NOT_HTTPS: &str = "the news table holds an address that is not https";
const TWO_HOSTS: &str = "the news table's page is on another host than its file";
const BAD_SIZE: &str = "the news table's max_bytes is outside its range";

/// The table as the file writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    address: String,
    page: String,
    max_bytes: u32,
}

/// What a look reads and what its news opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// The file that names the newest version.
    pub address: HttpsUrl,
    /// The download page, on the same host.
    pub page: Link,
    /// The most bytes the file may hold.
    pub max_bytes: u32,
}

impl Table {
    /// The table this build ships.
    ///
    /// # Errors
    /// As `parse`.
    pub fn shipped() -> Result<Self, &'static str> {
        Self::parse(include_str!("../news.toml"))
    }

    /// Reads and checks a table.
    ///
    /// # Errors
    /// A fixed reason: it does not parse, an address is not https, the page is on another host, or the size is out of
    /// its range.
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        let raw: Raw = toml::from_str(text).map_err(|_| UNREAD)?;
        let checked = |text: &str| HttpsUrl::new(text).ok_or(NOT_HTTPS);
        let (address, page) = (checked(&raw.address)?, checked(&raw.page)?);
        if page.host() != address.host() {
            return Err(TWO_HOSTS);
        }
        if !NewsAsk::MAX_BYTES.contains(&raw.max_bytes) {
            return Err(BAD_SIZE);
        }
        Ok(Self {
            address,
            page: Link::new(raw.page).map_err(|_| NOT_HTTPS)?,
            max_bytes: raw.max_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of `address`, `page` and `max_bytes`.
    fn table(address: &str, page: &str, max_bytes: i64) -> Result<Table, &'static str> {
        Table::parse(&format!(
            "address = \"{address}\"\npage = \"{page}\"\nmax_bytes = {max_bytes}"
        ))
    }

    #[test]
    fn the_shipped_table_is_taken_and_names_the_projects_own_page() {
        let t = Table::shipped().unwrap();
        assert_eq!(t.address.host(), "sami-rajichi.github.io");
        assert!(t.address.expose().starts_with(t.page.expose()), "one page");
        assert!(t.max_bytes <= 4096, "one small file");
    }

    #[test]
    fn another_host_a_plain_address_a_bad_size_or_an_unknown_line_is_refused() {
        let (file, page) = ("https://news.example/newest.json", "https://news.example/");
        assert!(table(file, page, 1024).is_ok());
        let http = "http://news.example/";
        assert_eq!(table(http, page, 1024), Err(NOT_HTTPS));
        assert_eq!(table(file, http, 1024), Err(NOT_HTTPS));
        let others = [
            "https://example.org/",
            "https://news.example.org/",
            "https://example/",
        ];
        for other in others {
            assert_eq!(table(file, other, 1024), Err(TWO_HOSTS), "{other}");
        }
        let past = i64::from(*NewsAsk::MAX_BYTES.end()) + 1;
        assert_eq!(table(file, page, 0), Err(BAD_SIZE));
        assert_eq!(table(file, page, past), Err(BAD_SIZE));
        assert_eq!(Table::parse("address = 1"), Err(UNREAD));
        let more = format!("{}\nkey = 1", include_str!("../news.toml"));
        assert_eq!(Table::parse(&more), Err(UNREAD));
    }
}
