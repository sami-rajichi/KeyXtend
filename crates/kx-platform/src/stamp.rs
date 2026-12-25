//! The version a program carries as plain text in its own file, so the tools that pack it can tell what they pack.
//! Windows tells it in the program's version facts; other systems have no such place.

/// The stamp of the package this is written in: its version between a fixed opening and a closing mark.
#[macro_export]
macro_rules! version_stamp {
    (@open) => {
        "KeyXtend program version "
    };
    (@close) => {
        ";"
    };
    () => {
        concat!(
            $crate::version_stamp!(@open),
            env!("CARGO_PKG_VERSION"),
            $crate::version_stamp!(@close)
        )
    };
}

/// The most characters of a version looked at.
const MOST: usize = 64;

/// The version the program `bytes` is stamped with; an opening with no whole version after it does not count.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<String> {
    let open = version_stamp!(@open).as_bytes();
    let close = version_stamp!(@close).as_bytes();
    let plain = |b: &u8| b.is_ascii_alphanumeric() || b".-+".contains(b);
    let after = bytes
        .windows(open.len())
        .enumerate()
        .filter(|(_, w)| *w == open)
        .filter_map(|(at, _)| bytes.get(at + open.len()..));
    let versions = after.filter_map(|rest| {
        let len = rest.iter().take(MOST).take_while(|b| plain(b)).count();
        let whole = len > 0 && rest.get(len..)?.starts_with(close);
        whole.then(|| String::from_utf8_lossy(&rest[..len]).into_owned())
    });
    versions.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_reads_back_from_among_other_bytes() {
        let program = [&[0xff; 9][..], version_stamp!().as_bytes(), b"1.2.3"].concat();
        assert_eq!(read(&program).as_deref(), Some(env!("CARGO_PKG_VERSION")));
        let test = b"xKeyXtend program version 0.9.11-test;0.0.1";
        assert_eq!(read(test).as_deref(), Some("0.9.11-test"));
    }

    #[test]
    fn an_opening_alone_or_with_no_whole_version_is_no_stamp() {
        for none in [
            "",
            "1.0.0;",
            "KeyXtend program version ",
            "KeyXtend program version ;",
            "KeyXtend program version 1.0.0",
            "KeyXtend program version 1.0 0;",
        ] {
            assert_eq!(read(none.as_bytes()), None, "{none:?}");
        }
        let long = format!("{}{};", version_stamp!(@open), "1".repeat(MOST + 1));
        assert_eq!(read(long.as_bytes()), None);
        let second = "KeyXtend program version KeyXtend program version 1.0.0;";
        assert_eq!(read(second.as_bytes()).as_deref(), Some("1.0.0"));
    }
}
