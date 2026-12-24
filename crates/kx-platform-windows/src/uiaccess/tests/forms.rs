//! Manifests that are not ours byte for byte. Windows reads some of them another way than their text looks, as
//! `tests/uiaccess.rs` shows, so each is refused.

use super::*;

/// Our manifest with `from`, which it holds once, as `to`.
fn changed(from: &str, to: &str) -> String {
    assert_eq!(OURS.matches(from).count(), 1, "{from}");
    OURS.replace(from, to)
}

/// `text` in UTF-16, as Windows reads a file that starts with this mark.
fn wide(text: &str) -> Vec<u8> {
    let units = std::iter::once(0xFEFF).chain(text.encode_utf16());
    units.flat_map(u16::to_le_bytes).collect()
}

/// Checks that the program with `manifest` is refused, whatever it asks.
#[track_caller]
fn foreign(manifest: impl AsRef<[u8]>) {
    let program = with_manifest(&manifest);
    assert_eq!(asks(&program), Err(Refusal::Foreign));
    assert_eq!(refused(program), Some(Refusal::Foreign));
}

/// All our manifest asks Windows for: no rights, the new common controls, sharp text on every screen, long paths, UTF-8
/// narrow text, printer drivers of their own, and each Windows since 7 as it is.
const ASKED: &[&str] = &[
    r#"<asmv3:requestedExecutionLevel level="asInvoker" uiAccess="false">"#,
    r#"name="Microsoft.Windows.Common-Controls" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" type="win32" version="6.0.0.0">"#,
    r#"<dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm<"#,
    r#"<dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">permonitorv2,permonitor<"#,
    r#"<printerDriverIsolation xmlns="http://schemas.microsoft.com/SMI/2011/WindowsSettings">true<"#,
    r#"<longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true<"#,
    r#"<activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8<"#,
    r#" Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}">"#,
    r#" Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}">"#,
    r#" Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}">"#,
    r#" Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}">"#,
    r#" Id="10.0.18362.1">"#,
];

#[test]
fn ours_asks_windows_for_this_and_nothing_more() {
    for asked in ASKED {
        assert_eq!(OURS.matches(asked).count(), 1, "{asked}");
    }
    assert_eq!(OURS.matches("uiAccess").count(), 1);
    assert_eq!(OURS.matches(" Id=").count(), 5);
    assert_eq!(OURS.matches("/WindowsSettings\">").count(), 5);
    assert_eq!(OURS.matches("<dependentAssembly>").count(), 1);
}

#[test]
fn a_utf16_manifest_that_hides_our_text_in_a_comment_is_refused() {
    let hidden = [wide("<!--"), OURS.as_bytes().to_vec()].concat();
    let own = wide(&ours_on());
    foreign([&hidden[..], &wide("-->")[2..], &own[2..]].concat());
}

#[test]
fn our_text_where_windows_does_not_read_it_is_refused() {
    let element = r#"<asmv3:requestedExecutionLevel level="asInvoker" uiAccess="false">"#;
    let root = r#" manifestVersion="1.0">"#;
    let (before, rest) = OURS.split_once("<asmv3:trustInfo>").unwrap();
    let (_, after) = rest.split_once("</asmv3:trustInfo>").unwrap();
    for hidden in [
        format!("<?x {element} ?>"),
        format!("<!-- {element} -->"),
        format!("<y x='{element}'/>"),
    ] {
        let before = before.replace(root, &format!("{root}{hidden}"));
        foreign([&before, after].concat());
    }
    let other = r#"xmlns:asmv3="urn:another""#;
    foreign(changed(
        r#"xmlns:asmv3="urn:schemas-microsoft-com:asm.v3""#,
        other,
    ));
}

#[test]
fn another_level_or_a_second_declaration_is_refused() {
    foreign(changed("asInvoker", "requireAdministrator"));
    foreign(changed("asInvoker", "highestAvailable"));
    let end = "</assembly>";
    foreign(changed(end, &format!("<?x?>{end}")));
    foreign(changed(end, &format!("<!DOCTYPE a>{end}")));
}

#[test]
fn another_way_to_write_the_same_answer_is_refused() {
    for other in [
        "",
        "uiAccess='false'",
        r#"uiAccess = "false""#,
        r#"uiAccess="FALSE""#,
        r#"uiAccess="true""#,
        r#"UIAccess="false""#,
        r#"uiAccess="false" uiAccess="false""#,
    ] {
        foreign(changed(OFF, other));
    }
    foreign(OURS.trim_start_matches('\u{FEFF}'));
    foreign(format!("{OURS} "));
    foreign(format!("{OURS}\0"));
    foreign(&OURS[..OURS.len() - 1]);
}
