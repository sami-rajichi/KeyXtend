//! Each system's own fonts (ADR-0065's per-host pattern, P15): Native takes Windows', the free desktops' or macOS' UI
//! font and its metrics; the other themes bundle theirs, the same on every host.

#![allow(
    clippy::float_cmp,
    reason = "token values parse to exactly the numbers native.toml writes"
)]

use super::*;
use crate::Look;
use kx_module_api::HostOs;

/// Native's look on `host`.
fn native(host: HostOs) -> Look {
    let list = load().on(host).list;
    let found = list.into_iter().find(|t| t.look.id == "native");
    found.expect("Native ships").look
}

#[test]
fn native_takes_each_systems_own_ui_font_and_its_metrics() {
    let win = native(HostOs::Windows);
    assert_eq!(win.latin_fonts, ["Segoe UI Variable Text", "Segoe UI"]);
    assert_eq!(win.arabic_fonts, ["Segoe UI", "Noto Sans Arabic"]);
    assert_eq!(win.font_metrics, [1.079, 0.251, 0.7], "Windows as before");
    let linux = native(HostOs::Linux);
    let desktops = ["Ubuntu Sans", "Adwaita Sans", "Noto Sans", "Cantarell"];
    assert_eq!(linux.latin_fonts, desktops);
    let arabic = ["IBM Plex Sans Arabic", "Noto Sans Arabic"];
    assert_eq!(linux.arabic_fonts, arabic, "bundled, Plex first");
    assert_eq!(linux.font_metrics, [0.94, 0.26, 0.693], "Ubuntu Sans");
    let mac = native(HostOs::MacOs);
    assert_eq!(mac.latin_fonts, [".AppleSystemUIFont"]);
    assert_eq!(mac.arabic_fonts, arabic, "bundled, Plex first, as on Linux");
    assert_eq!(mac.font_metrics, [0.967, 0.211, 0.705], "SF Pro");
    assert_eq!(mac.mark_fonts, ["Noto Sans Arabic"], "a bundled mark font");
    assert_eq!(mac.mod_legend_px, 9.0, "SF Pro's key words print smaller");
    for host in [HostOs::Windows, HostOs::Linux] {
        let look = native(host);
        assert_eq!(look.mark_fonts, look.arabic_fonts, "{host:?}");
        assert_eq!(look.mod_legend_px, 11.0, "{host:?}: the look's own");
    }
    for host in HostOs::ALL {
        let look = native(host);
        assert!(look.hosts.is_empty(), "{host:?}: its own fonts only");
    }
}

#[test]
fn the_other_themes_draw_the_same_on_every_host() {
    let plain = load().list;
    for host in HostOs::ALL {
        for (on, at) in load().on(host).list.iter().zip(&plain) {
            if on.look.id != "native" {
                assert_eq!(on.look, at.look, "{host:?}");
            }
        }
    }
}

#[test]
fn a_host_that_is_no_system_and_odd_host_metrics_are_refused() {
    let odd = text().replacen("[theme.hosts.linux]", "[theme.hosts.beos]", 1);
    let e = parse(&odd).expect_err("no such system");
    assert!(e.contains("native") && e.contains("beos"), "{e}");
    let linux = "font_metrics = [0.94, 0.26, 0.693]";
    assert!(text().contains(linux), "the free desktops' metrics");
    let odd = text().replacen(linux, "font_metrics = [0.6, 0.26, 0.693]", 1);
    let e = parse(&odd).expect_err("a cap above the ascent");
    let named = ["native", "linux", "font_metrics"];
    assert!(named.iter().all(|n| e.contains(n)), "{e}");
    let mac = "mod_legend_px = 9.0";
    assert!(text().contains(mac), "macOS's key words");
    let e = parse(&text().replacen(mac, "mod_legend_px = 0.0", 1)).expect_err("no size");
    let named = ["native", "macos", "mod_legend_px"];
    assert!(named.iter().all(|n| e.contains(n)), "{e}");
}

#[test]
fn a_system_without_its_own_marks_takes_the_looks_named_marks() {
    let windows = "arabic_fonts = [\"Segoe UI\", \"Noto Sans Arabic\"]\n";
    assert!(text().contains(windows), "Native's own Arabic fonts");
    let named = format!("{windows}mark_fonts = [\"Kx Marks\"]\n");
    let (list, _) = parse(&text().replacen(windows, &named, 1)).expect("parses");
    let native = list.into_iter().find(|t| t.look.id == "native");
    let mut look = native.expect("Native ships").look;
    look.on(HostOs::Linux);
    assert_eq!(look.mark_fonts, ["Kx Marks"], "not Linux's Arabic fonts");
}
