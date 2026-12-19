//! The absent box and selection watches, word packs, clipboard, writer, web link and folder reveal.

use super::{deaf, folder};
use crate::absent::{
    NOT_BUILT, NoClipboard, NoClipboardWriter, NoFieldWatch, NoFolderReveal, NoPacks, NoSelection,
    NoWebLink,
};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    ClipConfig, ClipError, ClipPart, ClipWait, Clipboard, ClipboardWriter, FieldConfig, FieldError,
    FieldWatch, FileFact, FolderError, FolderPath, FolderReveal, Link, LinkError, SelConfig,
    SelError, SelectionWatch, WebLink, WordPacks,
};

/// A wait that waits for nothing.
const NO_WAIT: ClipWait = ClipWait {
    open_ms: 0,
    poll_ms: 0,
};

#[test]
fn no_box_or_selection_is_watched() {
    let field = FieldConfig {
        read_ms: 0,
        read_chars: 0,
    };
    let sel = SelConfig {
        settle_ms: 0,
        read_ms: 0,
        looks_per_s: 0,
    };
    let watched = NoFieldWatch.watch(field, deaf());
    assert_eq!(watched.err(), Some(FieldError::Unavailable));
    let selected = NoSelection.watch(sel, Box::new(|| {}));
    assert_eq!(selected.err(), Some(SelError::Unavailable));
}

#[test]
fn no_word_pack_shipped() {
    assert!(NoPacks.open("en").unwrap().is_none());
    assert_eq!(NoPacks.pack_of("en"), None);
}

#[test]
fn the_clipboard_is_neither_watched_nor_read_and_its_files_are_out_of_reach() {
    let cfg = ClipConfig {
        max_bytes: 0,
        wait: NO_WAIT,
    };
    assert_eq!(
        NoClipboard.watch(cfg, deaf()).err(),
        Some(ClipError::Refused)
    );
    let paths = Redacted::new(vec![folder(), folder()]);
    assert_eq!(NoClipboard.files(&paths), [FileFact::Away; 2]);
    assert_eq!(NoClipboard.text(NO_WAIT, 1).err(), Some(ClipError::Refused));
    assert_eq!(
        NoClipboard.unmarked_text(NO_WAIT, 1).err(),
        Some(ClipError::Refused)
    );
}

#[test]
fn the_clipboard_is_never_written() {
    let parts = [ClipPart::Text(Redacted::new("x".into()))];
    let writer = NoClipboardWriter;
    assert_eq!(writer.write(&parts, NO_WAIT), Err(ClipError::Refused));
    assert_eq!(writer.write_lent(&parts, NO_WAIT), Err(ClipError::Refused));
    assert_eq!(writer.write_kept(&parts, NO_WAIT), Err(ClipError::Refused));
}

#[test]
fn no_link_opens_and_no_folder_shows() {
    let link = Link::new("https://example.com".to_owned()).unwrap();
    assert_eq!(NoWebLink.open(&link), Err(LinkError::Unavailable));
    let here = FolderPath::new(folder()).unwrap();
    assert_eq!(
        NoFolderReveal.show(&here),
        Err(FolderError::Refused(NOT_BUILT))
    );
}
