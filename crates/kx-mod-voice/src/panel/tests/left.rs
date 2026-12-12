//! A row that left the table leaves its downloaded file behind: the folder scan finds it and no row claims its
//! fingerprint, so the Models page lists it as an other file with Delete file, never Download.

use kx_module_api::ports::{Fingerprint, ModelFacts};

use super::super::rig::model_file;
use super::*;
use crate::models::table;

/// The file of a row that left, as that row last shipped it: its name, bytes and SHA-256.
const LEFT: (&str, u64, &str) = (
    "cohere-transcribe-03-2026-Q8_0.gguf",
    2_410_655_232,
    "931916663432fd895423a4291a8400221802b288967ca2d435fc5e3141c9e71e",
);

#[test]
fn a_left_rows_downloaded_file_lists_as_an_other_file_with_delete_not_download() {
    let (name, bytes, sha) = LEFT;
    let left = table().unwrap().left();
    assert!(left.iter().any(|f| f == name), "the table lists it as left");
    let print = Fingerprint::from_hex(sha).unwrap();
    let mut rig = Rig::foldered();
    let file = Path::new(&dir()).join(name);
    let read = rig.scan(vec![model_file(name, bytes)]);
    assert_eq!(
        read,
        [Do::Print {
            file: file.clone(),
            bytes
        }]
    );
    let out = rig.print(name, bytes, print);
    let asked = matches!(&out[..], [Do::Facts(p, _), ..] if *p == print);
    assert!(asked, "no row claims it, so its facts are read: {out:?}");
    let runner = first(&rig.front.iso).runner.clone();
    let langs = vec![rig.front.iso.clone()];
    rig.panel
        .facts_read(print, Ok(ModelFacts { runner, langs }));
    rig.click(&VoiceClick::Rows(ALL_ROWS));
    rig.click(&VoiceClick::Open(VoiceTab::Models));
    rig.click(&VoiceClick::Chip(THIS_PC));
    let at = place(&mut rig, name);
    let shown = models(&rig.view().unwrap()).rows[usize::from(at)].state;
    assert_eq!(shown, ModelState::Other);
    rig.click(&VoiceClick::Row(at));
    let acts = rig.view().unwrap().acts;
    assert!(
        acts.contains(&PanelButton::Delete) && !acts.contains(&PanelButton::Download),
        "{acts:?}"
    );
    let out = rig.click(&VoiceClick::Button(PanelButton::Delete));
    assert_eq!(out, [Do::Remove(file), Do::Scan]);
}
