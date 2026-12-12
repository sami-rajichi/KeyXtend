//! Each row's answers read as its own pages say: its text, a bad key, no credit, a spending cap or a 403 behind a
//! paywall as the account's step or else the key, a country refused by its row's code, a refused language, too many
//! requests, a service down and a management key's test. The fixtures under `replies/<service>/` copy each page's body
//! with made-up ids and no key; a body the pages do not show is marked as assumed, for the live check.

use super::super::table::{Extra, Got, read_by, tested_by};
use super::*;
use kx_ipc::NetFault::{Account, Admin, Credit, Key, Language, Network, Region};

/// The text each case of `CASES` reads, in its order.
pub(super) const TEXTS: [&[u8]; 4] = [TEXT, ROUTER_TEXT, ROUTER_TEXT, TEXT];

/// A made-up country refusal under `REGION`'s code, as an upload form's error reads.
const COUNTRY: &[u8] =
    br#"{"error":{"code":"region_not_served","message":"Not offered in your region.","type":"request_forbidden"}}"#;
/// `OpenRouter`'s text with its usage, and its errors with a number for a code [R2][R7].
const ROUTER_TEXT: &[u8] = include_bytes!("../replies/openrouter/text.json");
const ROUTER_KEY: &[u8] = include_bytes!("../replies/openrouter/key.json");
const ROUTER_CREDIT: &[u8] = include_bytes!("../replies/openrouter/credit.json");
const ROUTER_BUDGET: &[u8] = include_bytes!("../replies/openrouter/budget.json");
const ROUTER_RATE: &[u8] = include_bytes!("../replies/openrouter/rate.json");
const ROUTER_LIMITS: &[u8] = include_bytes!("../replies/openrouter/limits.json");
/// `OpenRouter`'s key replies naming a management key by each field alone, and an API key; the field names are its key
/// reference's (read 2026-11-23), the values made up.
pub(in crate::net::tests) const ROUTER_MANAGEMENT: &[u8] =
    include_bytes!("../replies/openrouter/management.json");
const ROUTER_PROVISIONING: &[u8] = include_bytes!("../replies/openrouter/provisioning.json");
const ROUTER_INFERENCE: &[u8] = include_bytes!("../replies/openrouter/inference.json");

/// One answer: its status, headers and body, and what it reads as.
type Answer<'a> = (u16, Extra<'a>, &'a [u8], Got);

/// The text the rows' fixtures say.
fn said() -> Got {
    Got::Text(SAID.to_owned())
}

/// Checks that `row` reads each answer as its own.
fn reads(row: Row, answers: &[Answer<'_>]) {
    let call = row.call();
    for (status, extra, body, want) in answers {
        let got = match read_by(&call, *status, extra, body) {
            Got::Text(t) => Got::Text(t.trim().to_owned()),
            other => other,
        };
        let shown = String::from_utf8_lossy(body);
        assert_eq!(&got, want, "{} {status} {shown}", row.name);
    }
}

#[test]
fn groq_and_a_custom_address_read_a_403_as_the_key() {
    for row in [GROQ, CUSTOM] {
        reads(
            row,
            &[
                (OK, &[], TEXT, Got::Text("Bonjour tout le monde.".into())),
                (401, &[], KEY_BAD, Got::Fault(Key)),
                (403, &[], KEY_BAD, Got::Fault(Key)),
                (400, &[], LANGUAGE, Got::Fault(Language)),
                (BUSY, &[], CREDIT, Got::Fault(Credit)),
            ],
        );
    }
}

#[test]
fn openrouters_402_is_credit_and_its_capped_key_the_accounts_step() {
    for row in [ROUTER, ROUTER_OPEN] {
        reads(
            row,
            &[
                (OK, &[], ROUTER_TEXT, said()),
                (401, &[], ROUTER_KEY, Got::Fault(Key)),
                (402, &[], ROUTER_CREDIT, Got::Fault(Credit)),
                (403, &[], ROUTER_BUDGET, Got::Fault(Account)),
                (
                    BUSY,
                    &[("retry-after", "4")],
                    ROUTER_RATE,
                    Got::Wait(Some(4)),
                ),
                (524, &[], ROUTER_RATE, Got::Fault(Network)),
                (529, &[], ROUTER_RATE, Got::Fault(Network)),
            ],
        );
    }
    let call = ROUTER.call();
    let tested = tested_by(&call, OK, &[], ROUTER_LIMITS);
    assert_eq!(
        tested,
        Got::Text(String::new()),
        "its key test reads the key's limits"
    );
}

#[test]
fn openrouters_key_test_fails_a_management_key_by_either_field_and_passes_an_api_key() {
    let tested = |row: Row, body| tested_by(&row.call(), OK, &[], body);
    let works = || Got::Text(String::new());
    for body in [ROUTER_MANAGEMENT, ROUTER_PROVISIONING] {
        let shown = String::from_utf8_lossy(body);
        assert_eq!(tested(ROUTER, body), Got::Fault(Admin), "{shown}");
        assert_eq!(tested(ROUTER_OPEN, body), Got::Fault(Admin), "{shown}");
    }
    for body in [ROUTER_INFERENCE, ROUTER_LIMITS] {
        let shown = String::from_utf8_lossy(body);
        assert_eq!(tested(ROUTER, body), works(), "{shown}");
    }
    let bare = Row {
        admin: &[],
        ..ROUTER
    };
    let bare = tested(bare, ROUTER_MANAGEMENT);
    assert_eq!(bare, works(), "a row without them tests as before");
}

#[test]
fn the_same_403_is_the_key_without_a_paywall_and_the_accounts_step_behind_one() {
    for body in [KEY_BAD, ROUTER_BUDGET, b""] {
        assert_eq!(read_by(&walled(false), 403, &[], body), Got::Fault(Key));
        assert_eq!(read_by(&walled(true), 403, &[], body), Got::Fault(Account));
    }
}

#[test]
fn a_region_refusal_reads_by_the_rows_exact_code_and_the_same_403_without_it_as_before() {
    let read = |row: Row, body| read_by(&row.call(), 403, &[], body);
    assert_eq!(read(REGIONAL, COUNTRY), Got::Fault(Region));
    assert_eq!(read(REGIONAL, KEY_BAD), Got::Fault(Key));
    assert_eq!(read(GROQ, COUNTRY), Got::Fault(Key), "no code named");
    assert_eq!(read(ROUTER, COUNTRY), Got::Fault(Account));
    let near = Row {
        region: Some("region_not"),
        ..REGIONAL
    };
    assert_eq!(read(near, COUNTRY), Got::Fault(Key), "the exact code");
    let tested = tested_by(&REGIONAL.call(), 403, &[], COUNTRY);
    assert_eq!(tested, Got::Fault(Region), "a key test too");
}
