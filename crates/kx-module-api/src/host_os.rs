//! The system we run on (ADR-0065): it picks the key-label, text and system-key icon variants, and a test may pass
//! any host on any system.

/// The system key's board id and neutral key name: the Windows logo key, macOS's command key, the free desktops' Super
/// key. Its names and icon follow the host.
pub const SYSTEM_KEY: &str = "win";

/// What joins a text's name and a host's name in that host's own text, as `win-macos` (ADR-0065).
pub const HOST_JOIN: &str = "-";

/// Starts a named key's icon, an `icons.toml` key such as `keys.esc`.
pub const KEY_ICON_PREFIX: &str = "keys.";
/// Starts the system key's icon, an `icons.toml` key by host name such as `system_key.macos`.
pub const SYSTEM_ICON_PREFIX: &str = "system_key.";

listed! {
    /// A host system; every function that varies by host takes one, so tests cover all three anywhere.
    pub enum HostOs ("Every host, in this order.") {
        /// Windows.
        Windows,
        /// macOS.
        MacOs,
        /// Linux and the other free desktops.
        Linux,
    }
}

impl HostOs {
    /// The stable lower-case name, as the build target names the system.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::MacOs => "macos",
            Self::Linux => "linux",
        }
    }

    /// The host for a build target's system name; any other system reads as Linux, as the free desktops do.
    #[must_use]
    pub fn from_target(os: &str) -> Self {
        let named = Self::ALL.into_iter().find(|host| host.name() == os);
        named.unwrap_or(Self::Linux)
    }

    /// The host this build targets.
    #[must_use]
    pub fn current() -> Self {
        Self::from_target(std::env::consts::OS)
    }

    /// Text name `name` as this host's own, as `win-macos`; `look_up` reads it before the plain name (ADR-0065).
    #[must_use]
    pub fn own(self, name: &str) -> String {
        format!("{name}{HOST_JOIN}{}", self.name())
    }

    /// The host whose own text name `name` is, and its plain name; `None` for a plain name.
    #[must_use]
    pub fn owner(name: &str) -> Option<(Self, &str)> {
        Self::ALL.into_iter().find_map(|host| {
            let base = name.strip_suffix(host.name())?.strip_suffix(HOST_JOIN)?;
            Some((host, base))
        })
    }

    /// Text `name` as `find` reads it, this host's own first, then the plain one: every lookup's order (ADR-0065).
    #[must_use]
    pub fn look_up<T>(self, name: &str, mut find: impl FnMut(&str) -> Option<T>) -> Option<T> {
        find(&self.own(name)).or_else(|| find(name))
    }

    /// Key `id`'s icon on this host, by its `icons.toml` key: the system key's is this host's, any other key's its own.
    #[must_use]
    pub fn key_icon(self, id: &str) -> String {
        if id == SYSTEM_KEY {
            format!("{SYSTEM_ICON_PREFIX}{}", self.name())
        } else {
            format!("{KEY_ICON_PREFIX}{id}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_host_has_its_stable_name() {
        let names = HostOs::ALL.map(HostOs::name);
        assert_eq!(names, ["windows", "macos", "linux"]);
    }

    #[test]
    fn each_target_name_maps_to_its_host() {
        for host in HostOs::ALL {
            assert_eq!(HostOs::from_target(host.name()), host, "{host:?}");
        }
    }

    #[test]
    fn another_system_reads_as_linux() {
        for os in ["freebsd", "openbsd", "netbsd", ""] {
            assert_eq!(HostOs::from_target(os), HostOs::Linux, "{os:?}");
        }
    }

    #[test]
    fn a_hosts_own_text_name_ends_in_its_name() {
        let owns = HostOs::ALL.map(|h| h.own(SYSTEM_KEY));
        assert_eq!(owns, ["win-windows", "win-macos", "win-linux"]);
    }

    #[test]
    fn a_lookup_reads_the_hosts_own_name_then_the_plain_one() {
        let texts = [("alt-macos", "Option"), ("alt", "Alt")];
        let find = |name: &str| texts.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
        assert_eq!(HostOs::MacOs.look_up("alt", find), Some("Option"));
        assert_eq!(HostOs::Linux.look_up("alt", find), Some("Alt"));
        assert_eq!(HostOs::Linux.look_up("ctrl", find), None);
    }

    #[test]
    fn a_hosts_own_name_gives_back_its_host_and_plain_name() {
        for host in HostOs::ALL {
            let own = host.own(SYSTEM_KEY);
            assert_eq!(HostOs::owner(&own), Some((host, SYSTEM_KEY)), "{own}");
        }
        assert_eq!(HostOs::owner(SYSTEM_KEY), None);
        assert_eq!(HostOs::owner("win-freebsd"), None);
    }

    #[test]
    fn the_system_keys_icon_is_its_hosts_and_any_other_keys_its_own() {
        let icons = HostOs::ALL.map(|h| h.key_icon(SYSTEM_KEY));
        let want = ["system_key.windows", "system_key.macos", "system_key.linux"];
        assert_eq!(icons, want);
        assert!(
            HostOs::ALL
                .iter()
                .all(|h| h.key_icon("ctrl") == "keys.ctrl")
        );
    }

    #[test]
    fn the_system_key_is_a_neutral_key_name() {
        let name = crate::ports::KeyName::new(SYSTEM_KEY);
        assert_eq!(
            name.as_ref().map(crate::ports::KeyName::as_str),
            Some(SYSTEM_KEY)
        );
    }

    #[test]
    fn current_is_the_build_targets_host() {
        assert_eq!(HostOs::current(), HostOs::from_target(std::env::consts::OS));
        assert_eq!(
            HostOs::current().name() == std::env::consts::OS,
            cfg!(any(windows, target_os = "macos", target_os = "linux"))
        );
    }
}
