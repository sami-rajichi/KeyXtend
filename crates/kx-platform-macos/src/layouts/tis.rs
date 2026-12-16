//! The real input sources: Carbon's Text Input Sources, which answer only on the main thread, and `UCKeyTranslate` over
//! each layout's own table (`uchr`). An input method without a table is left out, as no label could be read from it.
#![allow(
    unsafe_code,
    reason = "Carbon's text input calls have no safe binding; each call says why it is sound."
)]

use super::{Layout, Seen, Sources};
use crate::keycodes::{Code, KEYCODES, Kind};
use crate::keymap::{Keymap, Mix, Typed};
use crate::mainloop;
use kx_module_api::ports::{LangFacts, LayoutId};
use objc2::MainThreadMarker;
use objc2_core_foundation::{
    CFArray, CFBoolean, CFData, CFDictionary, CFRetained, CFString, CFType,
};
use objc2_core_graphics::{CGEventFlags, CGEventSource, CGEventSourceStateID};
use objc2_foundation::{NSLocale, NSLocaleLanguageDirection, NSString};
use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Arc;

/// Carbon's status for a call that worked.
const NO_ERR: i32 = 0;
/// `UCKeyTranslate`'s action for a key going down, and its option to type a dead key's accent alone (`UnicodeUtilities.h`).
const KEY_DOWN: u16 = 0;
const NO_DEAD_KEYS: u32 = 1;
/// The most characters one key types; the header's own examples take 4.
const MOST: usize = 8;
/// The shape code of an ISO keyboard, `'ISO '` (`Keyboards.h`, `kKeyboardISO`).
const ISO: u32 = u32::from_be_bytes(*b"ISO ");

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C-unwind" {
    static kTISPropertyInputSourceID: &'static CFString;
    static kTISPropertyInputSourceType: &'static CFString;
    static kTISPropertyInputSourceIsSelectCapable: &'static CFString;
    static kTISPropertyInputSourceLanguages: &'static CFString;
    static kTISPropertyLocalizedName: &'static CFString;
    static kTISPropertyUnicodeKeyLayoutData: &'static CFString;
    static kTISTypeKeyboardLayout: &'static CFString;

    fn TISCreateInputSourceList(filter: *const CFDictionary, all: u8) -> *mut CFArray<CFType>;
    fn TISCopyCurrentKeyboardInputSource() -> *mut CFType;
    fn TISGetInputSourceProperty(source: &CFType, key: &CFString) -> *const CFType;
    fn TISSelectInputSource(source: &CFType) -> i32;
    fn LMGetKbdType() -> u8;
    fn KBGetLayoutType(keyboard: i16) -> u32;
    fn UCKeyTranslate(
        layout: *const c_void,
        code: u16,
        action: u16,
        modifiers: u32,
        keyboard: u32,
        options: u32,
        dead: *mut u32,
        most: usize,
        count: *mut usize,
        text: *mut u16,
    ) -> i32;
}

/// The input sources of this Mac.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Tis;

impl Sources for Tis {
    fn read(&self, last: &Seen) -> Option<Seen> {
        let last = last.clone();
        mainloop::ask(move |main| read(main, &last))
    }

    fn later(&self, work: Box<dyn FnOnce() + Send>) {
        mainloop::later(move |_| work());
    }

    fn pick(&self, id: LayoutId) -> Option<bool> {
        mainloop::ask(move |main| pick(main, id))
    }

    fn caps_on(&self) -> bool {
        let now = CGEventSource::flags_state(CGEventSourceStateID::CombinedSessionState);
        now.contains(CGEventFlags::MaskAlphaShift)
    }
}

/// Every enabled layout with its keys, the one in front and the keyboard's shape; a layout `last` read is not read again.
fn read(main: MainThreadMarker, last: &Seen) -> Seen {
    // SAFETY: both take and give plain numbers, on the main thread as `main` proves.
    let (kind, iso) = unsafe {
        let kind = LMGetKbdType();
        (u32::from(kind), KBGetLayoutType(i16::from(kind)) == ISO)
    };
    let known = |id| last.layout(id).filter(|_| last.iso == iso).cloned();
    let one = |source: &CFType| {
        let id = id(main, source)?;
        known(id).or_else(|| layout(main, source, id, (kind, iso)))
    };
    Seen {
        layouts: sources(main).iter().filter_map(|s| one(s)).collect(),
        front: front(main).and_then(|s| id(main, &s)),
        iso,
    }
}

/// Brings layout `id` to the front; false when it is gone or the system says no.
fn pick(main: MainThreadMarker, id_wanted: LayoutId) -> bool {
    let all = sources(main);
    let found = all.iter().find(|s| id(main, s) == Some(id_wanted));
    // SAFETY: the source came from the system's list and is kept alive by `all`; the call runs on the main thread.
    found.is_some_and(|s| unsafe { TISSelectInputSource(s) } == NO_ERR)
}

/// The enabled keyboard layouts the user can pick, in the system's order.
fn sources(main: MainThreadMarker) -> Vec<CFRetained<CFType>> {
    // SAFETY: a null filter lists every enabled source, and 0 leaves out those only installed.
    let list = unsafe { TISCreateInputSourceList(ptr::null(), 0) };
    let Some(list) = NonNull::new(list) else {
        return Vec::new();
    };
    // SAFETY: a "Create" call hands over one reference to an array of input sources, each a Core Foundation object.
    let list = unsafe { CFRetained::from_raw(list) };
    list.to_vec()
        .into_iter()
        .filter(|s| is_layout(main, s))
        .collect()
}

/// True for a keyboard layout the user can pick, not an input method or a palette.
fn is_layout(main: MainThreadMarker, source: &CFType) -> bool {
    // SAFETY: the keys are Carbon's own constants, set before any code runs.
    let (kind, capable, layout) = unsafe {
        (
            kTISPropertyInputSourceType,
            kTISPropertyInputSourceIsSelectCapable,
            kTISTypeKeyboardLayout,
        )
    };
    let picks = property::<CFBoolean>(main, source, capable).is_some_and(|b| b.value());
    picks && property::<CFString>(main, source, kind).is_some_and(|k| *k == *layout)
}

/// The input source in front: a layout, or an input method.
fn front(_: MainThreadMarker) -> Option<CFRetained<CFType>> {
    // SAFETY: a "Copy" call hands over one reference, or null.
    let source = NonNull::new(unsafe { TISCopyCurrentKeyboardInputSource() })?;
    // SAFETY: as above, the reference is ours.
    Some(unsafe { CFRetained::from_raw(source) })
}

/// `source`'s property `key`, when it has one of type `T`.
fn property<T: objc2_core_foundation::ConcreteType>(
    _: MainThreadMarker,
    source: &CFType,
    key: &CFString,
) -> Option<CFRetained<T>> {
    // SAFETY: the source and the key are alive, and the call runs on the main thread.
    let value = unsafe { TISGetInputSourceProperty(source, key) };
    let value = NonNull::new(value.cast_mut())?;
    // SAFETY: a "Get" call lends an object its source keeps, so it is retained here before it is used.
    let value = unsafe { CFRetained::retain(value) };
    value.downcast::<T>().ok()
}

/// The stable id of `source`, from its own name such as `com.apple.keylayout.French`.
fn id(main: MainThreadMarker, source: &CFType) -> Option<LayoutId> {
    // SAFETY: the key is Carbon's own constant.
    let key = unsafe { kTISPropertyInputSourceID };
    let name = property::<CFString>(main, source, key)?;
    Some(super::id_of(&name.to_string()))
}

/// `source` as a layout with every key read, on the keyboard of type and shape `(kind, iso)`.
fn layout(
    main: MainThreadMarker,
    source: &CFType,
    id: LayoutId,
    (kind, iso): (u32, bool),
) -> Option<Layout> {
    // SAFETY: the key is Carbon's own constant.
    let key = unsafe { kTISPropertyUnicodeKeyLayoutData };
    let table = property::<CFData>(main, source, key)?;
    let codes = KEYCODES.as_ref()?.codes(iso);
    Some(Layout {
        id,
        facts: facts(main, source),
        map: Arc::new(Keymap::new(&codes, |code, mix| {
            typed(&table, kind, code, mix)
        })),
    })
}

/// The language and names of `source`.
fn facts(main: MainThreadMarker, source: &CFType) -> LangFacts {
    // SAFETY: the keys are Carbon's own constants.
    let (languages, name) =
        unsafe { (kTISPropertyInputSourceLanguages, kTISPropertyLocalizedName) };
    let layout = property::<CFString>(main, source, name).map(|n| n.to_string());
    let layout = layout.unwrap_or_default();
    let tags = property::<CFArray>(main, source, languages);
    // SAFETY: the header says this property is an array of strings.
    let first = tags.map(|t| unsafe { CFRetained::cast_unchecked::<CFArray<CFString>>(t) });
    let first = first.and_then(|t| t.get(0)).map(|t| t.to_string());
    // The first language is the one the layout is made for; the rest are ones it can also type.
    let tag = first.unwrap_or_default();
    let iso = tag.split('-').next().unwrap_or_default().to_owned();
    let code = NSString::from_str(&iso);
    let native = NSLocale::localeWithLocaleIdentifier(&code).localizedStringForLanguageCode(&code);
    LangFacts {
        native: native.map(|n| n.to_string()).unwrap_or_default(),
        rtl: NSLocale::characterDirectionForLanguage(&code)
            == NSLocaleLanguageDirection::RightToLeft,
        iso,
        layout,
    }
}

/// What key `code` types in `mix` by the layout table `table`: its text, or its accent when it is a dead key.
fn typed(table: &CFData, kind: u32, code: Code, mix: Mix) -> Option<Typed> {
    let (text, dead) = translate(table, kind, code, mix, 0)?;
    if !text.is_empty() {
        return Some(Typed { text, dead: false });
    }
    if !dead {
        return None;
    }
    let (text, _) = translate(table, kind, code, mix, NO_DEAD_KEYS)?;
    Some(Typed { text, dead: true })
}

/// The modifier bits `UCKeyTranslate` takes for `mix`: the old event record's, one byte up (`Events.h`).
fn bits(mix: Mix) -> u32 {
    let bit = |k: &Kind| match k {
        Kind::Command => 0x01,
        Kind::Shift => 0x02,
        Kind::Option => 0x08,
        Kind::Control => 0x10,
    };
    let caps = if mix.caps() { 0x04 } else { 0 };
    mix.held().iter().map(bit).fold(caps, |all, b| all | b)
}

/// One `UCKeyTranslate` call: the text, and whether a dead key now waits; `None` when it failed.
fn translate(
    table: &CFData,
    kind: u32,
    code: Code,
    mix: Mix,
    options: u32,
) -> Option<(String, bool)> {
    let (mut dead, mut count, mut text) = (0_u32, 0_usize, [0_u16; MOST]);
    // SAFETY: `table` is the layout's own `uchr` data, kept alive by the caller, and each out pointer names a live local
    // of the size the call is told.
    let status = unsafe {
        UCKeyTranslate(
            table.byte_ptr().cast(),
            code,
            KEY_DOWN,
            bits(mix),
            kind,
            options,
            &raw mut dead,
            MOST,
            &raw mut count,
            text.as_mut_ptr(),
        )
    };
    let typed = String::from_utf16(text.get(..count)?).ok()?;
    (status == NO_ERR).then_some((typed, dead != 0))
}
