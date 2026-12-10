//! The keyboard argument: gates aimed at the product take its name, gates that still drive the frozen spike face take
//! the face's, and `close` takes either; a gate's own names stay valid, and a gate with only those takes nothing else.
#![cfg(windows)]

use spike_core::config::FACE;

use crate::usage::usage;
use crate::{g8, g8clip, g8hook, g8lang, g8lit, g8predict, g19, g19chips, g22, g24, product};

/// Gates aimed at the product, which take its name.
pub(crate) const PRODUCT_GATES: [&str; 17] = [
    "g2", "g3", "g4", "g7", "g8", "g9", "g10", "g11", "g12", "g13", "g19", "g22", "g23", "g24",
    "g26", "g27", "close",
];
/// Gates that still drive the frozen spike face until their phase, which take its name.
pub(crate) const FACE_GATES: [&str; 1] = ["close"];

/// The keyboards `gate` takes: the product, the frozen face, both or none.
fn keyboards(gate: &str) -> Vec<&'static str> {
    let product = PRODUCT_GATES.contains(&gate).then_some(product::NAME);
    let face = FACE_GATES.contains(&gate).then_some(FACE);
    product.into_iter().chain(face).collect()
}

/// Names besides a keyboard that `gate` takes.
fn own_names(gate: &str) -> &'static [&'static str] {
    match gate {
        "g8" => &[
            g8::WEAK,
            g8lang::ARABIC,
            g8lang::LANG,
            g8lit::LIT,
            g8lit::OSK,
            g8hook::HOOK,
            g8hook::HOOK_WEAK,
            g8predict::PREDICT,
            g8clip::CLIP,
        ],
        "g19" => &[
            g19::CORE,
            g19chips::READ,
            g19chips::BESIDE,
            g19chips::TERMINALS,
            g19chips::HUNG,
            g19chips::LOOK,
        ],
        "g22" => &[g22::BENCH, g22::STAGED],
        "g24" => &[g24::TRAP],
        _ => &[],
    }
}

/// Refuses a name that is neither a keyboard `gate` takes nor one of its own names; a gate with neither takes any.
pub fn check(gate: &str, name: &str) -> Result<(), String> {
    let (keyboards, own) = (keyboards(gate), own_names(gate));
    let known = keyboards.contains(&name) || own.contains(&name);
    let open = keyboards.is_empty() && own.is_empty();
    if !open && !known {
        return Err(format!("unknown keyboard {name}\n{}", usage()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Faces the P1 spike had before the Qt stage; they are gone.
    const GONE: [&str; 2] = ["slint", "tauri"];

    #[test]
    fn product_gates_take_the_product_and_refuse_the_frozen_face() {
        for gate in PRODUCT_GATES {
            assert!(check(gate, product::NAME).is_ok(), "{gate}");
        }
        for gate in PRODUCT_GATES.iter().filter(|g| !FACE_GATES.contains(g)) {
            let e = check(gate, FACE).expect_err(gate);
            assert!(e.contains("unknown keyboard"), "{gate}: {e}");
        }
    }

    #[test]
    fn face_gates_take_the_frozen_face_and_refuse_the_product() {
        for gate in FACE_GATES {
            assert!(check(gate, FACE).is_ok(), "{gate} {FACE}");
        }
        for gate in FACE_GATES.iter().filter(|g| !PRODUCT_GATES.contains(g)) {
            assert!(check(gate, product::NAME).is_err(), "{gate}");
        }
    }

    #[test]
    fn close_takes_the_product_or_the_frozen_face() {
        assert!(check("close", product::NAME).is_ok());
        assert!(check("close", FACE).is_ok());
    }

    #[test]
    fn every_keyboard_gate_refuses_a_face_that_is_gone_and_shows_the_usage() {
        for gate in PRODUCT_GATES.iter().chain(&FACE_GATES) {
            for gone in GONE {
                let e = check(gate, gone).expect_err(gone);
                assert!(e.contains("unknown keyboard"), "{gate} {gone}: {e}");
                assert!(e.contains(&usage()), "{gate} {gone}: {e}");
            }
        }
    }

    #[test]
    fn g19_takes_only_its_own_names() {
        for name in g19::NAMES {
            assert!(check("g19", name).is_ok(), "g19 {name}");
        }
        for name in [FACE, "notepad"] {
            let e = check("g19", name).expect_err(name);
            assert!(e.contains("unknown keyboard"), "g19 {name}: {e}");
            assert!(e.contains(&usage()), "g19 {name}: {e}");
        }
    }

    #[test]
    fn a_gates_own_names_stay_valid_for_that_gate_only() {
        for name in [g22::BENCH, g22::STAGED] {
            assert!(check("g22", name).is_ok(), "g22 {name}");
            assert!(check("g2", name).is_err(), "g2 {name}");
        }
        assert!(check("g7", g19::CORE).is_err());
        assert!(check("g7", g19chips::READ).is_err());
        assert!(check("g7", g19chips::BESIDE).is_err());
        for name in [
            g8::WEAK,
            g8lang::ARABIC,
            g8lang::LANG,
            g8lit::LIT,
            g8lit::OSK,
            g8hook::HOOK,
            g8hook::HOOK_WEAK,
            g8predict::PREDICT,
            g8clip::CLIP,
        ] {
            assert!(check("g8", name).is_ok(), "g8 {name}");
            assert!(check("g9", name).is_err(), "{name} is G8's");
        }
    }

    #[test]
    fn g12_g23_and_g24_take_the_product_now_and_refuse_the_frozen_face() {
        for gate in ["g12", "g23", "g24"] {
            assert!(check(gate, product::NAME).is_ok(), "{gate}");
            assert!(check(gate, FACE).is_err(), "{gate}");
            assert!(check(gate, "notepad").is_err(), "{gate}");
        }
    }

    #[test]
    fn a_gate_without_a_keyboard_takes_any_name() {
        assert!(check("g1", "notepad").is_ok());
        assert!(check("g5", "admin").is_ok());
        assert!(check("g25", "notepad").is_ok());
    }
}
