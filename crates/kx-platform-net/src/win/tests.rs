//! The adapter's error table, and requests to a local server on the loopback that speaks plain HTTP behind an HTTPS
//! address, with no proxy: each is refused, and the first byte sent is TLS's, never a plain GET or a POST's key.

use super::handle::Handle;
use super::{WinHttp, codes, post};
use crate::tests::local::{HANDSHAKE, KEY, address, post as sound, refusal};
use crate::{Field, Hop, Http, NetError, Target, Verb, wait_ms};
use kx_ipc::STALL_S;
use windows::Win32::Networking::WinHttp::{
    ERROR_WINHTTP_CANNOT_CONNECT, ERROR_WINHTTP_INTERNAL_ERROR,
    ERROR_WINHTTP_INVALID_SERVER_RESPONSE, ERROR_WINHTTP_NAME_NOT_RESOLVED,
    ERROR_WINHTTP_SECURE_FAILURE, ERROR_WINHTTP_SECURE_INVALID_CA, ERROR_WINHTTP_TIMEOUT,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY,
    WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH, WINHTTP_OPTION_AUTOLOGON_POLICY,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER, WinHttpQueryOption,
};

#[test]
fn the_error_table_tells_stalls_connections_and_answers_apart() {
    assert_eq!(codes::kind(ERROR_WINHTTP_TIMEOUT), NetError::Stall);
    for code in [
        ERROR_WINHTTP_NAME_NOT_RESOLVED,
        ERROR_WINHTTP_CANNOT_CONNECT,
        ERROR_WINHTTP_SECURE_FAILURE,
        ERROR_WINHTTP_SECURE_INVALID_CA,
    ] {
        assert_eq!(codes::kind(code), NetError::Net, "{code}");
    }
    assert_eq!(
        codes::kind(ERROR_WINHTTP_INVALID_SERVER_RESPONSE),
        NetError::Server
    );
    assert_eq!(
        codes::kind(ERROR_WINHTTP_INTERNAL_ERROR),
        NetError::Internal
    );
}

#[test]
fn the_product_client_uses_the_system_proxy() {
    assert_eq!(WinHttp::new().access, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY);
    assert_eq!(
        WinHttp::default().access,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
    );
}

/// A client that reaches servers straight, as the loopback's tests need.
const DIRECT: WinHttp = WinHttp {
    access: WINHTTP_ACCESS_TYPE_NO_PROXY,
};

#[test]
fn a_plain_http_server_behind_an_https_address_is_refused() {
    let (got, first) = refusal(|target| {
        let hop = Hop {
            target,
            from: 0,
            stall_s: *STALL_S.start(),
        };
        DIRECT.send(&hop).err()
    });
    assert_eq!(got, Some(NetError::Net));
    assert_eq!(first, Some(HANDSHAKE), "the request starts with TLS");
}

#[test]
fn a_post_to_a_plain_http_server_never_sends_its_key_in_clear() {
    let (got, first) = refusal(|target| DIRECT.call(&sound(target, &KEY)).err());
    assert_eq!(got, Some(NetError::Net));
    assert_eq!(first, Some(HANDSHAKE), "the request starts with TLS");
}

#[test]
fn the_header_block_takes_its_room_once() {
    let target = address(1);
    let form = Field {
        name: "Content-Type",
        value: b"multipart/form-data; boundary=b",
    };
    let block = post::block(&sound(&target, &[KEY[0], form])).unwrap();
    let want = "Authorization: Bearer kx-test-key-not-real\r\nContent-Type: multipart/form-data; boundary=b\r\n";
    assert_eq!(String::from_utf16(&block).unwrap(), want);
    assert_eq!(
        block.capacity(),
        block.len(),
        "no growth left a copy of the key"
    );
}

#[test]
fn deliver_refuses_a_head_that_would_break_before_it_connects() {
    let fields = [Field {
        name: "X-Key",
        value: b"a\r\nX-Evil: 1",
    }];
    let got = DIRECT.deliver(&sound(&address(1), &fields));
    assert_eq!(got.err(), Some(NetError::Header));
}

#[test]
fn a_request_hands_redirects_back_and_never_offers_windows_sign_in() {
    let target = Target::parse("https://api.example/v1").unwrap();
    let wait = wait_ms(*STALL_S.start());
    let session = DIRECT.session(i32::try_from(wait).unwrap()).unwrap();
    let connect = super::connect(&session, &target).unwrap();
    let req = super::request(&connect, &target, Verb::Post, wait).unwrap();
    let redirects = read(&req, WINHTTP_OPTION_REDIRECT_POLICY);
    assert_eq!(redirects, Some(WINHTTP_OPTION_REDIRECT_POLICY_NEVER));
    let sign_in = read(&req, WINHTTP_OPTION_AUTOLOGON_POLICY);
    assert_eq!(sign_in, Some(WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH));
}

/// The number `option` holds on `h`, read back from `WinHTTP`.
#[allow(unsafe_code, reason = "Reads a WinHTTP option back.")]
fn read(h: &Handle, option: u32) -> Option<u32> {
    let mut bytes = [0u8; size_of::<u32>()];
    let mut len = u32::try_from(bytes.len()).ok()?;
    let buf = Some(bytes.as_mut_ptr().cast());
    // SAFETY: `h` is open, `bytes` has `len` writable bytes for the DWORD, and `len` takes the count.
    unsafe { WinHttpQueryOption(h.raw(), option, buf, &raw mut len) }.ok()?;
    Some(u32::from_le_bytes(bytes))
}
