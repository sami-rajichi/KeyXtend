//! The app's own sounds that the page plays, each written into it once as a text that only its script reads.

use std::fmt::Write as _;
use std::path::Path;

use kx_theme::assets::{SoundFile, sound_files};
use kx_theme::sounds::Sounds;

use super::base64;
use super::config::SiteConfig;
use super::faults::Faults;

/// The project's folder that holds the sounds' own.
const ASSETS: &str = "assets";
/// What starts a sound's id; its event and its place among the event's takes follow.
const ID: &str = "sound-";

/// The recordings of each event that the table names, in the order the app plays them.
pub(super) fn read(root: &Path, config: &SiteConfig, faults: &mut Faults) -> String {
    let mut out = String::new();
    for name in &config.sounds {
        match takes(root, name) {
            Ok((rate, files)) => write(&mut out, name, rate, &files),
            Err(why) => faults.add(name, why),
        }
    }
    out
}

/// The samples a second and the files of the event `name`.
fn takes(root: &Path, name: &str) -> Result<(u32, Vec<SoundFile>), String> {
    let mut sounds = Sounds::shipped().map_err(|e| e.to_string())?;
    sounds.cues.retain(|(event, _)| event.name() == name);
    if sounds.cues.is_empty() {
        return Err("is no sound of the app".to_owned());
    }
    Ok((
        sounds.format.rate,
        sound_files(&root.join(ASSETS), &sounds)?,
    ))
}

/// Writes the takes `files` of the event `name`, each as its samples, 16 bits and the low half first.
fn write(out: &mut String, name: &str, rate: u32, files: &[SoundFile]) {
    for (n, file) in files.iter().enumerate() {
        let samples = base64::encode(&file.samples);
        // Writing to a string cannot fail.
        let _ = writeln!(
            out,
            "<script type=\"text/plain\" id=\"{ID}{name}-{}\" data-rate=\"{rate}\">{samples}</script>",
            n + 1
        );
    }
}
