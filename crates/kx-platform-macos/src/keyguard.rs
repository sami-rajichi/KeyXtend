//! The data keys' guard on macOS (P15, ADR-0087): the wrap key of `kx_platform_unix::keyguard`, kept as one item of the
//! user's login keychain. The table and its codes are tested everywhere, the keychain only on a Mac.

#[cfg(target_os = "macos")]
mod chain;
#[cfg(target_os = "macos")]
pub use chain::MacKeyGuard;

use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("keyguard.toml");

/// The shipped table; a test proves it parses, and one that does not leaves the guard unavailable.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// The item's names, what the key is bound to, the wait, the rest after a slow one, and the keychain's codes.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    service: String,
    account: String,
    aad: String,
    wait_ms: u64,
    rest_ms: u64,
    codes: Codes,
}

impl Table {
    /// The longest a caller waits for the keychain.
    fn wait(&self) -> Duration {
        Duration::from_millis(self.wait_ms)
    }

    /// How long a keychain that let a wait run out is left alone.
    fn rest(&self) -> Duration {
        Duration::from_millis(self.rest_ms)
    }
}

/// The keychain's codes by what they mean.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Codes {
    no_item: i32,
    no_service: i32,
    no_keychain: i32,
    locked: Vec<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_names_one_item_and_tells_each_code_apart() {
        let t = SHIPPED.as_ref().expect("the shipped keychain table reads");
        assert!(!t.service.is_empty() && !t.account.is_empty() && !t.aad.is_empty());
        assert!(!t.wait().is_zero() && t.wait() < Duration::from_secs(5));
        assert!(t.rest() > t.wait(), "start-up pays one wait");
        let c = &t.codes;
        let mut all = vec![c.no_item, c.no_service, c.no_keychain];
        all.extend(&c.locked);
        let count = all.len();
        all.sort_unstable();
        all.dedup();
        assert!(all.len() == count && all.iter().all(|&code| code != 0));
    }
}
