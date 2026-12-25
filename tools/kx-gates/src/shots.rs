//! `kx-gates shots`: takes the book's pictures of the running keyboard, and films for later, on the test build.
#![cfg(windows)]

mod area;
mod ask;
mod clear;
mod colours;
mod compose;
mod cut;
mod desk;
mod eye;
mod film;
mod ground;
mod harvest;
mod keep;
mod letters;
mod marks;
mod measure;
mod moment;
mod note;
mod packs;
mod paint;
mod place;
mod plan;
mod play;
mod pngs;
mod pointer;
mod pose;
mod rehearse;
mod rig;
mod ring;
mod run;
mod session;
mod shelf;
mod shown;
mod stage;
pub mod table;
mod window;

pub use run::run;

/// The command's name.
pub const COMMAND: &str = "shots";
/// The build profile it runs from, in the root `Cargo.toml`.
const PROFILE: &str = "shots";

/// The help's words for the command, and its note.
pub fn help() -> (String, String) {
    let note = format!(
        "{COMMAND} takes the book's pictures of the running keyboard into the website's folder, on the test build with \
         a data folder of its own; {} says only what it would take and how long, {} which windows show now, {} cuts the kept pictures anew without the \
         screen. Run it \
         with `cargo run --profile {PROFILE} -p kx-gates -- {COMMAND}`: optimised, and without uiAccess, which the \
         test build must not inherit.",
        ask::PLAN,
        ask::WINDOWS,
        ask::AGAIN
    );
    (ask::line(), note)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_build_profile_is_optimised_and_gives_the_build_script_no_release() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");
        let root = std::fs::read_to_string(root).expect("the manifest");
        let root: toml::Table = root.parse().expect("TOML");
        let own = &root["profile"][PROFILE];
        // Cargo names a profile that inherits `dev` "debug" to a build script, and ours gives only "release" uiAccess.
        assert_eq!(own["inherits"].as_str(), Some("dev"));
        assert_eq!(own["opt-level"].as_integer(), Some(3));
        assert!(help().1.contains("--profile shots"), "{}", help().1);
    }
}
