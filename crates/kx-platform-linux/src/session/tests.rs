use super::*;

/// An environment that holds `vars` alone.
fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| {
        vars.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| OsString::from(v))
    }
}

/// The session `vars` give.
fn session(vars: &[(&str, &str)]) -> Result<Session, SessionError> {
    Session::from_env(env(vars))
}

/// The answer for a session of `server` on `desktop`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "It stands for an answer, to compare with one."
)]
fn on(server: Server, desktop: Desktop) -> Result<Session, SessionError> {
    Ok(Session { server, desktop })
}

#[test]
fn the_table_reads() {
    assert!(SHIPPED.is_some(), "session.toml");
}

#[test]
fn the_session_type_names_the_server_when_a_display_is_set() {
    let x11 = [("XDG_SESSION_TYPE", "x11"), ("DISPLAY", ":0")];
    assert_eq!(session(&x11), on(Server::X11, Desktop::Other));
    let wayland = [
        ("XDG_SESSION_TYPE", "wayland"),
        ("WAYLAND_DISPLAY", "wayland-0"),
        ("DISPLAY", ":0"),
    ];
    assert_eq!(session(&wayland), on(Server::Wayland, Desktop::Other));
    let typed_x11 = [
        ("XDG_SESSION_TYPE", "x11"),
        ("WAYLAND_DISPLAY", "wayland-0"),
        ("DISPLAY", ":1"),
    ];
    assert_eq!(
        session(&typed_x11),
        on(Server::X11, Desktop::Other),
        "the type wins"
    );
}

#[test]
fn only_x11_tells_that_the_pointer_left() {
    for (server, tells) in [(Server::X11, true), (Server::Wayland, false)] {
        let desktop = Desktop::Other;
        assert_eq!(Session { server, desktop }.tells_leave(), tells);
    }
}

#[test]
fn with_no_session_type_a_display_means_x11() {
    for kind in [None, Some(""), Some("tty"), Some("unspecified")] {
        let mut vars = vec![("DISPLAY", ":0")];
        vars.extend(kind.map(|k| ("XDG_SESSION_TYPE", k)));
        assert_eq!(session(&vars), on(Server::X11, Desktop::Other), "{kind:?}");
    }
}

#[test]
fn with_no_session_type_a_wayland_socket_means_wayland() {
    let vars = [("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":0")];
    assert_eq!(session(&vars), on(Server::Wayland, Desktop::Other));
}

#[test]
fn no_type_and_no_display_ends_the_app_plainly() {
    for vars in [&[][..], &[("DISPLAY", "")], &[("XDG_SESSION_TYPE", "x11")]] {
        assert_eq!(session(vars), Err(SessionError::NoDisplay), "{vars:?}");
    }
    let said = SessionError::NoDisplay.to_string();
    assert!(said.contains("DISPLAY"), "{said}");
}

#[test]
fn wayland_without_xwayland_ends_the_app_plainly() {
    let typed = [
        ("XDG_SESSION_TYPE", "wayland"),
        ("WAYLAND_DISPLAY", "wayland-0"),
    ];
    let untyped = [("WAYLAND_DISPLAY", "wayland-0")];
    for vars in [&typed[..], &untyped] {
        assert_eq!(session(vars), Err(SessionError::NoXWayland), "{vars:?}");
    }
    assert!(SessionError::NoXWayland.to_string().contains("Xwayland"));
}

#[test]
fn the_first_known_desktop_name_wins() {
    let cases = [
        ("GNOME", Desktop::Gnome),
        ("ubuntu:GNOME", Desktop::Gnome),
        ("GNOME-Classic:GNOME", Desktop::Gnome),
        ("KDE", Desktop::Kde),
        ("KDE:GNOME", Desktop::Kde),
        ("XFCE", Desktop::Other),
        ("", Desktop::Other),
        ("gnome", Desktop::Other),
    ];
    for (names, want) in cases {
        let vars = [
            ("XDG_SESSION_TYPE", "x11"),
            ("DISPLAY", ":0"),
            ("XDG_CURRENT_DESKTOP", names),
        ];
        assert_eq!(session(&vars), on(Server::X11, want), "{names:?}");
    }
}
