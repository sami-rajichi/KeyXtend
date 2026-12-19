use super::*;
use std::io::{Error, ErrorKind};

/// A lost server, as `RustConnection` reports it.
fn lost() -> ConnectionError {
    ConnectionError::IoError(Error::from(ErrorKind::UnexpectedEof))
}

#[test]
fn only_an_io_error_breaks_the_connection() {
    assert!(breaks(&ReplyError::ConnectionError(lost())));
    for kept in [
        ConnectionError::UnsupportedExtension,
        ConnectionError::MaximumRequestLengthExceeded,
        ConnectionError::UnknownError,
    ] {
        assert!(!breaks(&ReplyError::ConnectionError(kept)));
    }
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_broken_connection_is_made_again() {
    let link = Link::default();
    let first = link.get().expect("an X server");
    assert!(
        Arc::ptr_eq(&first, &link.get().unwrap()),
        "kept while it works"
    );
    let _ = first.refused(ConnectionError::UnsupportedExtension);
    assert!(!first.broken(), "an extension it lacks breaks nothing");
    let _ = first.refused(lost());
    assert!(first.broken());
    let second = link.get().unwrap();
    assert!(!Arc::ptr_eq(&first, &second), "a new one");
    assert!(!second.broken());
}
