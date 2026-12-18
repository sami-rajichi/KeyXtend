//! xkbcommon's side: a keymap compiled from its XKB names, or from the text a Wayland compositor sends, read once into
//! plain data, as `xkbcli how-to-type` reads keys (libxkbcommon's `xkb_keymap_key_get_syms_by_level` and
//! `xkb_state_key_get_level`).

use super::{Group, Key, Keymap, LEVEL3, LOCK, MIXES, Rmlvo, SHIFT, Sym, TABLE, Table};
use std::collections::BTreeMap;
use xkbcommon::xkb;

/// The highest X11 keycode.
const X11_LAST: u32 = 255;

/// The keymap `names` compile to, read into plain data; `None` when xkbcommon refuses the names or the table is broken.
pub(crate) fn compile(names: &Rmlvo) -> Option<Keymap> {
    let context = xkb::Context::new(xkb::CONTEXT_NO_ENVIRONMENT_NAMES);
    let map = xkb::Keymap::new_from_names(
        &context,
        names.rules.as_str(),
        names.model.as_str(),
        names.layout.as_str(),
        names.variant.as_str(),
        Some(names.options.clone()),
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    )?;
    read(&map)
}

/// The keymap a whole XKB keymap `text` describes, such as an EIS keyboard's, read into plain data; it reads no file,
/// so `None` when xkbcommon refuses the text or it needs an include.
pub(crate) fn from_text(text: String) -> Option<Keymap> {
    let context =
        xkb::Context::new(xkb::CONTEXT_NO_ENVIRONMENT_NAMES | xkb::CONTEXT_NO_DEFAULT_INCLUDES);
    let map = xkb::Keymap::new_from_string(
        &context,
        text,
        xkb::KEYMAP_FORMAT_TEXT_V1,
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    )?;
    read(&map)
}

/// `map` read into plain data; `None` when the table is broken.
fn read(map: &xkb::Keymap) -> Option<Keymap> {
    let table = TABLE.as_ref()?;
    let masks = masks(map, table);
    let mut keys = levels(map, table);
    reach(map, masks, &mut keys, table);
    let core = masks.map(|m| u16::try_from(m).unwrap_or(0));
    Some(Keymap { keys, masks: core })
}

/// The modifier masks of Shift, the third level and Caps Lock in `map`, by the table's names; 0 for one it lacks.
fn masks(map: &xkb::Keymap, table: &Table) -> [u32; 3] {
    let bit = |name: &str| {
        let index = map.mod_get_index(name);
        if index < u32::BITS { 1 << index } else { 0 }
    };
    [&table.mods.shift, &table.mods.level3, &table.mods.lock].map(|n| bit(n))
}

/// Every key's keysym per layout and level, with no level reached yet.
fn levels(map: &xkb::Keymap, table: &Table) -> BTreeMap<u8, Key> {
    let (first, last) = (
        map.min_keycode().raw(),
        map.max_keycode().raw().min(X11_LAST),
    );
    let mut keys = BTreeMap::new();
    for raw in first..=last {
        let (Ok(code), key) = (u8::try_from(raw), xkb::Keycode::new(raw)) else {
            continue;
        };
        let groups: Vec<Group> = (0..map.num_layouts_for_key(key))
            .map(|layout| {
                let levels = (0..map.num_levels_for_key(key, layout))
                    .map(|level| first_sym(map.key_get_syms_by_level(key, layout, level), table))
                    .collect();
                Group {
                    levels,
                    reach: [0; MIXES],
                }
            })
            .collect();
        if !groups.is_empty() {
            keys.insert(code, Key { groups });
        }
    }
    keys
}

/// Fills in the level each modifier mix reaches, for every key and layout, with the masks `masks` gives. With Caps Lock
/// it is the level of what the key types then, as Caps Lock lifts a letter whose key has no level for its capital.
fn reach(map: &xkb::Keymap, masks: [u32; 3], keys: &mut BTreeMap<u8, Key>, table: &Table) {
    let [shift, l3, lock] = masks;
    let mut state = xkb::State::new(map);
    let mixes = (0..map.num_layouts()).flat_map(|l| (0..MIXES).map(move |m| (l, m)));
    for (layout, mix) in mixes {
        let has = |m: u8| usize::from(m) & mix != 0;
        let held = if has(SHIFT) { shift } else { 0 } | if has(LEVEL3) { l3 } else { 0 };
        let locked = if has(LOCK) { lock } else { 0 };
        state.update_mask(held, 0, locked, 0, 0, layout);
        for (&code, key) in keys.iter_mut() {
            let group = usize::try_from(layout).map(|l| key.groups.get_mut(l));
            let Ok(Some(group)) = group else { continue };
            let code = xkb::Keycode::new(code.into());
            let level = u8::try_from(state.key_get_level(code, layout)).unwrap_or(u8::MAX);
            let typed = first_sym(&[state.key_get_one_sym(code)], table);
            group.reach[mix] = match typed.filter(|s| has(LOCK) && s.ch.is_some()) {
                Some(typed) => group.lifted(level, typed),
                None => level,
            };
        }
    }
}

/// The first of `syms` as plain data, with its character: a dead key's from the table, else xkbcommon's.
fn first_sym(syms: &[xkb::Keysym], table: &Table) -> Option<Sym> {
    let code = syms.first()?.raw();
    let shown = table.dead(code);
    let typed = || {
        let unit = xkb::keysym_to_utf32(xkb::Keysym::from(code));
        char::from_u32(unit).filter(|&c| c != '\0')
    };
    Some(Sym {
        code,
        ch: shown.or_else(typed),
        dead: shown.is_some(),
    })
}
