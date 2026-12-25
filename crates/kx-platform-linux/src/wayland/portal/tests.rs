//! The questions against a stand-in portal on the test's own bus (see `testbus`).

use super::*;
use crate::testbus::{member, reply, serve};
use crate::wayland::TABLE;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use zbus::Variant;

/// The portal's name, and what the stand-in answers every call but our name's with.
const PORTAL: &str = "org.freedesktop.portal.Desktop";
const NO: &str = "org.freedesktop.portal.Error.Failed";

/// The portal files the person's yes under the name it knows then.
#[test]
#[ignore = "needs its own session bus; run as testbus says"]
fn our_name_goes_before_the_first_question() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let calls = seen.clone();
    let _portal = serve(PORTAL, move |conn, call| {
        let body = call.body();
        let name = body.deserialize::<(String, HashMap<String, Variant<'_>>)>();
        let name = name.map(|(name, _)| name).ok();
        let told = name.is_some();
        calls.lock().unwrap().push((member(call), name));
        if told {
            return reply(conn, call, &());
        }
        zbus::block_on(conn.reply_error(&call.header(), NO, &"no")).unwrap();
    });
    let t = &TABLE.as_ref().unwrap().portal;
    assert!(zbus::block_on(ask(t, None)).is_err());
    let seen = seen.lock().unwrap();
    let told = ("Register".to_owned(), Some("keyxtend".to_owned()));
    assert_eq!(seen.first(), Some(&told), "{seen:?}");
    assert!(seen.len() > 1, "{seen:?}");
}
