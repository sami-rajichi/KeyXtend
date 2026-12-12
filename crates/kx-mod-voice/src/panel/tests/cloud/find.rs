//! The find line on a key page (ADR-0072): a click, Paste or Save naming it changes nothing, a Paste on it
//! asks the clipboard nothing, and the page's own lines keep the letters.

use kx_module_api::Redacted;
use kx_module_api::ports::{ClipText, CloudLine, PanelKey, TAG_LEN, VoiceClick};

use super::lines_sheet;
use super::typing::{key, on_custom_page};
use crate::compare::tests::secret;

/// The address the Custom row keeps in these tests.
const KEPT: &str = "https://a.example.com/v1";

#[test]
fn a_click_paste_or_save_on_the_find_line_changes_nothing_on_a_key_page() {
    let mut rig = on_custom_page(&format!(r#", address = "{KEPT}""#));
    let before = rig.view();
    let clicks = [
        VoiceClick::Caret {
            line: CloudLine::Find,
            at: Redacted::new(0),
        },
        VoiceClick::Paste(CloudLine::Find),
        VoiceClick::Save(CloudLine::Find),
    ];
    for click in clicks {
        assert!(rig.click(&click).is_empty(), "{click:?}");
        assert_eq!(rig.view(), before, "{click:?}");
    }
    key(&mut rig, &PanelKey::Text(Redacted::new("x".into())));
    let typed = lines_sheet(&mut rig).address.unwrap();
    assert_eq!(*typed.expose(), format!("{KEPT}x"), "the address line");
}

#[test]
fn a_paste_on_the_find_line_asks_nothing_so_no_answer_changes_the_page() {
    let mut rig = on_custom_page("");
    key(&mut rig, &PanelKey::Down);
    let id = "m".repeat(*TAG_LEN.end() * 2);
    key(&mut rig, &PanelKey::Text(Redacted::new(id)));
    key(&mut rig, &PanelKey::Enter);
    let before = lines_sheet(&mut rig);
    assert!(before.model_refused && before.address_fault.is_none());
    let paste = VoiceClick::Paste(CloudLine::Find);
    assert!(rig.click(&paste).is_empty(), "no Take");
    let round = rig.panel.cloud.round;
    let clips = [
        ClipText::Text(secret("x")),
        ClipText::TooLong,
        ClipText::Empty,
        ClipText::Busy,
    ];
    for clip in clips {
        assert!(rig.with(|p, f| p.pasted(round, clip, f)).is_empty());
        assert_eq!(lines_sheet(&mut rig), before);
    }
}
